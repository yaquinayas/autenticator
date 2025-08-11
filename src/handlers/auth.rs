
use actix_web::error::ErrorInternalServerError;
use actix_web::{post, get, web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;
use serde_json::json;

use crate::models::user::User;
use crate::models::auth::{LoginRequest, AuthResponse, RegisterRequest};
use crate::utils::{jwt::create_jwt, hash::verify_password, hash::hash_password};
use crate::config::AppConfig;
use crate::middleware::auth::AuthUser;

#[get("/me")]
pub async fn me(user: AuthUser) -> impl Responder {
    HttpResponse::Ok().json(user)
}

#[post("/register")]
pub async fn register(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    payload:web::Json<RegisterRequest>,
)->Result<impl Responder, actix_web::Error>{
    
    let req = payload.into_inner();
    tracing::info!(email = %req.email, "Intento de registro");

    let existing: Option<(i32,)>=sqlx::query_scalar("SELECT 1 FROM users WHERE email = $1")
        .bind(&req.email)
        .fetch_optional(pool.get_ref())
        .await
        .map_err(|e|{
            tracing::error!(error = %e, "Error consultando usuario existente");
            ErrorInternalServerError("Database query failed")
        })?;
        if existing.is_some() {
            return Ok(HttpResponse::BadRequest().json(json!({
                "code":"user_exists",
                "message":"User with this email already exists"
            })));
        } 
        let pw_hash = match hash_password(&req.password){
            Ok(hash) => hash,
            Err(_) => return Ok(HttpResponse::InternalServerError().finish()),
        };
        let id = Uuid::new_v4();
        let res = sqlx::query("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(&req.email)
            .bind(&pw_hash)
            .execute(pool.get_ref())
            .await;

        match res {
            Ok(_) =>  Ok(HttpResponse::Ok().json({AuthResponse
                {token: create_jwt(
                    &cfg.jwt_secret, 
                    &id.to_string(), 
                    &req.email, 
                    cfg.jwt_expiration_seconds).unwrap()}})),
        Err(e)=> {
                eprintln!("Database error: {}", e);
                Ok(HttpResponse::InternalServerError().finish())
            }
        }
            

}

#[post("/login")]
pub async fn login(
    pool:web::Data<PgPool>,
    cfg:web::Data<AppConfig>,
    payload:web::Json<LoginRequest>,
) -> Result <impl Responder,actix_web::Error>{
    let req = payload.into_inner();
    let row: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, created_at FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        eprintln!("Database error: {}", e);
        ErrorInternalServerError("Database query failed")
    })?;

    let user = match row{
        Some(u)=> u,
        None => return Ok(HttpResponse::Unauthorized().body("Invalid email or password")),
    };
    if !verify_password(&req.password, &user.password_hash) {
        return Ok(HttpResponse::Unauthorized().body("Invalid email or password"));
    }
    match create_jwt(&cfg.jwt_secret, &user.id.to_string(), &user.email, cfg.jwt_expiration_seconds) {
        Ok(token) => {
            return Ok(HttpResponse::Ok().json(AuthResponse { token }));
        }
        Err(e) => Ok(HttpResponse::InternalServerError().finish()),
        
    }
       
}

