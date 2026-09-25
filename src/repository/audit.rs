use uuid::Uuid;

use crate::models::audit::AuthAuditEvent;

pub async fn record<'e, E>(executor: E, user_id: Uuid, action: &str) -> Result<(), sqlx::Error>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    sqlx::query("INSERT INTO auth_audit_events (user_id, action) VALUES ($1, $2)")
        .bind(user_id)
        .bind(action)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn list(pool: &sqlx::PgPool) -> Result<Vec<AuthAuditEvent>, sqlx::Error> {
    sqlx::query_as::<_, AuthAuditEvent>(
        "SELECT id, user_id, action, created_at FROM auth_audit_events ORDER BY created_at DESC, id DESC LIMIT 100",
    )
    .fetch_all(pool)
    .await
}
