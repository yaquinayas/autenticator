use uuid::Uuid;

pub async fn get_permission_for_user(pool: &sqlx::PgPool, user_id: &Uuid)-> Result<Vec<String>, sqlx::Error>{
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT rp.permission_id::text
        FROM role_permissions rp
        JOIN user_roles ur ON ur.role_id = rp.role_id
        WHERE ur.user_id = $1
        "#,
        
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}