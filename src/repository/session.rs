use uuid::Uuid;

use crate::models::session::SessionSummary;

pub async fn list_active(pool: &sqlx::PgPool) -> Result<Vec<SessionSummary>, sqlx::Error> {
    sqlx::query_as::<_, SessionSummary>(
        "SELECT rt.id, rt.user_id, u.email, rt.created_at, rt.expires_at FROM refresh_tokens rt JOIN users u ON u.id = rt.user_id WHERE rt.is_revoked = false AND rt.expires_at > now() ORDER BY rt.created_at DESC, rt.id",
    )
    .fetch_all(pool)
    .await
}

pub async fn revoke(pool: &sqlx::PgPool, session_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE refresh_tokens SET is_revoked = true WHERE id = $1 AND is_revoked = false AND expires_at > now()",
    )
    .bind(session_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
