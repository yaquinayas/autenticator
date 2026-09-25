use actix_web::error::ErrorInternalServerError;
use actix_web::{HttpResponse, Responder, get, post, web};
use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::middleware::auth::AuthUser;
use crate::models::auth::{AuthResponse, LoginRequest, RefreshRequest, RegisterRequest};
use crate::models::user::User;
use crate::repository::audit;
use crate::repository::rbac;
use crate::utils::{
    hash::hash_password, hash::verify_password, jwt::create_token_pair, jwt::current_jwks,
    jwt::verify_refresh_jwt,
};

#[get("/me")]
pub async fn me(user: AuthUser) -> impl Responder {
    HttpResponse::Ok().json(user)
}

#[post("/register")]
pub async fn register(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    payload: web::Json<RegisterRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let req = payload.into_inner();
    tracing::info!(email = %req.email, "Intento de registro");

    let existing: Option<(i32,)> = sqlx::query_scalar("SELECT 1 FROM users WHERE email = $1")
        .bind(&req.email)
        .fetch_optional(pool.get_ref())
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Error consultando usuario existente");
            ErrorInternalServerError("Database query failed")
        })?;
    if existing.is_some() {
        return Ok(HttpResponse::BadRequest().json(json!({
            "code":"user_exists",
            "message":"User with this email already exists"
        })));
    }
    let pw_hash = match hash_password(&req.password) {
        Ok(hash) => hash,
        Err(_) => return Ok(HttpResponse::InternalServerError().finish()),
    };
    let id = Uuid::new_v4();
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Error starting transaction");
        ErrorInternalServerError("Database transaction failed")
    })?;

    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(&req.email)
        .bind(&pw_hash)
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Error inserting user");
            ErrorInternalServerError("Database insert failed")
        })?;
    let role_id: (Uuid,) = sqlx::query_as("SELECT id FROM roles WHERE name = 'user'")
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Error fetching default role");
            ErrorInternalServerError("Fetching default role failed")
        })?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(id)
        .bind(role_id.0)
        .execute(&mut *tx)
        .await
        .map_err(|_| ErrorInternalServerError("Assigning default role failed"))?;
    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Error committing transaction");
        ErrorInternalServerError("Database commit failed")
    })?;

    let perms = rbac::get_permission_for_user(pool.get_ref(), &id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "rbac fetch");
            actix_web::error::ErrorInternalServerError("RBAC fetch")
        })?;

    let tokens = create_token_pair(&cfg, &id.to_string(), &req.email, &perms)
        .map_err(ErrorInternalServerError)?;
    persist_refresh_token(pool.get_ref(), id, &tokens.refresh_token).await?;
    audit::record(pool.get_ref(), id, "register")
        .await
        .map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(auth_response(&cfg, tokens)))
}

#[post("/login")]
pub async fn login(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    payload: web::Json<LoginRequest>,
) -> Result<impl Responder, actix_web::Error> {
    tracing::info!("Login attempt");
    let req = payload.into_inner();
    let row: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, created_at, failed_attempts, locked_until FROM users WHERE email = $1",
    )
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        eprintln!("Database error: {e}");
        ErrorInternalServerError("Database query failed")
    })?;

    let user = match row {
        Some(u) => u,
        None => return Ok(HttpResponse::Unauthorized().body("Invalid email or password")),
    };
    if user.locked_until.is_some_and(|until| until > Utc::now()) {
        audit::record(pool.get_ref(), user.id, "login_locked")
            .await
            .map_err(ErrorInternalServerError)?;
        return Ok(HttpResponse::Unauthorized().body("Invalid email or password"));
    }
    if !verify_password(&req.password, &user.password_hash) {
        let next_attempts = user.failed_attempts.saturating_add(1);
        let locked_until = should_lock(next_attempts, cfg.login_max_failed_attempts)
            .then(|| Utc::now() + Duration::seconds(cfg.login_lock_seconds));
        sqlx::query("UPDATE users SET failed_attempts = $2, locked_until = $3 WHERE id = $1")
            .bind(user.id)
            .bind(next_attempts)
            .bind(locked_until)
            .execute(pool.get_ref())
            .await
            .map_err(ErrorInternalServerError)?;
        audit::record(pool.get_ref(), user.id, "login_failed")
            .await
            .map_err(ErrorInternalServerError)?;
        return Ok(HttpResponse::Unauthorized().body("Invalid email or password"));
    }

    sqlx::query("UPDATE users SET failed_attempts = 0, locked_until = NULL WHERE id = $1")
        .bind(user.id)
        .execute(pool.get_ref())
        .await
        .map_err(ErrorInternalServerError)?;

    let perms = rbac::get_permission_for_user(pool.get_ref(), &user.id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "rbac fetch");
            actix_web::error::ErrorInternalServerError("RBAC fetch")
        })?;

    let tokens = create_token_pair(&cfg, &user.id.to_string(), &user.email, &perms)
        .map_err(ErrorInternalServerError)?;
    persist_refresh_token(pool.get_ref(), user.id, &tokens.refresh_token).await?;
    audit::record(pool.get_ref(), user.id, "login")
        .await
        .map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(auth_response(&cfg, tokens)))
}

fn should_lock(failed_attempts: i32, maximum: i32) -> bool {
    maximum > 0 && failed_attempts >= maximum
}

#[post("/refresh")]
pub async fn refresh(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    payload: web::Json<RefreshRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let req = payload.into_inner();

    let claims = verify_refresh_jwt(&req.refresh_token)
        .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid or expired refresh token"))?
        .claims;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid refresh token"))?;
    let mut tx = pool.begin().await.map_err(ErrorInternalServerError)?;
    let stored_token = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM refresh_tokens WHERE user_id = $1 AND token_hash = encode(digest($2, 'sha256'), 'hex') AND is_revoked = false AND expires_at > now() FOR UPDATE",
    )
    .bind(user_id)
    .bind(&req.refresh_token)
    .fetch_optional(&mut *tx)
    .await
    .map_err(ErrorInternalServerError)?
    .ok_or_else(|| actix_web::error::ErrorUnauthorized("Invalid or revoked refresh token"))?;

    let email = sqlx::query_scalar::<_, String>("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ErrorInternalServerError)?
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Invalid refresh token"))?;
    let perms = sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT p.name FROM role_permissions rp JOIN user_roles ur ON ur.role_id = rp.role_id JOIN permissions p ON p.id = rp.permission_id WHERE ur.user_id = $1 ORDER BY p.name",
    )
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "rbac fetch");
            ErrorInternalServerError("RBAC fetch")
        })?;
    let tokens =
        create_token_pair(&cfg, &claims.sub, &email, &perms).map_err(ErrorInternalServerError)?;
    sqlx::query("UPDATE refresh_tokens SET is_revoked = true WHERE id = $1")
        .bind(stored_token)
        .execute(&mut *tx)
        .await
        .map_err(ErrorInternalServerError)?;
    persist_refresh_token(&mut *tx, user_id, &tokens.refresh_token).await?;
    audit::record(&mut *tx, user_id, "refresh")
        .await
        .map_err(ErrorInternalServerError)?;
    tx.commit().await.map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(auth_response(&cfg, tokens)))
}

#[post("/logout")]
pub async fn logout(
    pool: web::Data<PgPool>,
    payload: web::Json<RefreshRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let req = payload.into_inner();
    let claims = verify_refresh_jwt(&req.refresh_token)
        .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid or expired refresh token"))?
        .claims;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid refresh token"))?;

    let mut tx = pool.begin().await.map_err(ErrorInternalServerError)?;
    sqlx::query(
        "UPDATE refresh_tokens SET is_revoked = true WHERE user_id = $1 AND token_hash = encode(digest($2, 'sha256'), 'hex') AND is_revoked = false",
    )
    .bind(user_id)
    .bind(&req.refresh_token)
    .execute(&mut *tx)
    .await
    .map_err(ErrorInternalServerError)?;
    audit::record(&mut *tx, user_id, "logout")
        .await
        .map_err(ErrorInternalServerError)?;
    tx.commit().await.map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::NoContent().finish())
}

fn auth_response(cfg: &AppConfig, tokens: crate::utils::jwt::TokenPair) -> AuthResponse {
    AuthResponse {
        token: tokens.access_token.clone(),
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: cfg.jwt_expiration_seconds,
    }
}

async fn persist_refresh_token<'e, E>(
    executor: E,
    user_id: Uuid,
    refresh_token: &str,
) -> Result<(), actix_web::Error>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    let claims = verify_refresh_jwt(refresh_token)
        .map_err(|_| ErrorInternalServerError("Generated refresh token is invalid"))?
        .claims;

    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, encode(digest($2, 'sha256'), 'hex'), to_timestamp($3))",
    )
    .bind(user_id)
    .bind(refresh_token)
    .bind(claims.exp as i64)
    .execute(executor)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Error persisting refresh token");
        ErrorInternalServerError("Persisting refresh token failed")
    })?;

    Ok(())
}

#[get("/.well-known/jwks.json")]
pub async fn jwks() -> impl Responder {
    HttpResponse::Ok().json(current_jwks())
}

#[cfg(test)]
mod tests {
    use super::should_lock;

    #[test]
    fn account_locks_at_configured_attempt() {
        assert!(!should_lock(4, 5));
        assert!(should_lock(5, 5));
        assert!(should_lock(6, 5));
        assert!(!should_lock(1, 0));
    }
}
