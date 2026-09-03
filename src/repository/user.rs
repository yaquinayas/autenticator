use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{
    rbac::{Permission, Role},
    user::{UserDetail, UserPublic, UserSummary},
};

pub async fn count(pool: &PgPool, search: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE email ILIKE '%' || $1 || '%'")
        .bind(search)
        .fetch_one(pool)
        .await
}

pub async fn list(
    pool: &PgPool,
    search: &str,
    limit: i64,
    offset: i64,
    sort: &str,
    order: &str,
) -> Result<Vec<UserSummary>, sqlx::Error> {
    let sql = format!(
        "SELECT id, email, created_at FROM users WHERE email ILIKE '%' || $1 || '%' ORDER BY {sort} {order}, id {order} LIMIT $2 OFFSET $3"
    );
    let users = sqlx::query_as::<_, UserPublic>(&sql)
        .bind(search)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let mut result = Vec::with_capacity(users.len());
    for user in users {
        let roles = roles_for_user(pool, user.id).await?;
        result.push(UserSummary {
            id: user.id,
            email: user.email,
            created_at: user.created_at,
            roles,
        });
    }
    Ok(result)
}

pub async fn find(pool: &PgPool, user_id: Uuid) -> Result<Option<UserDetail>, sqlx::Error> {
    let user =
        sqlx::query_as::<_, UserPublic>("SELECT id, email, created_at FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;

    let Some(user) = user else { return Ok(None) };
    Ok(Some(UserDetail {
        id: user.id,
        email: user.email,
        created_at: user.created_at,
        roles: roles_for_user(pool, user.id).await?,
        effective_permissions: permissions_for_user(pool, user.id).await?,
    }))
}

pub async fn create(
    pool: &PgPool,
    email: &str,
    password_hash: &str,
) -> Result<UserPublic, sqlx::Error> {
    sqlx::query_as::<_, UserPublic>(
        "INSERT INTO users (id, email, password_hash) VALUES ($1, $2, $3) RETURNING id, email, created_at",
    )
    .bind(Uuid::new_v4())
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn delete(pool: &PgPool, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

async fn roles_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Role>, sqlx::Error> {
    sqlx::query_as::<_, Role>(
        "SELECT r.id, r.name FROM roles r JOIN user_roles ur ON ur.role_id = r.id WHERE ur.user_id = $1 ORDER BY r.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

async fn permissions_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Permission>, sqlx::Error> {
    sqlx::query_as::<_, Permission>(
        "SELECT DISTINCT p.id, p.name FROM permissions p JOIN role_permissions rp ON rp.permission_id = p.id JOIN user_roles ur ON ur.role_id = rp.role_id WHERE ur.user_id = $1 ORDER BY p.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
