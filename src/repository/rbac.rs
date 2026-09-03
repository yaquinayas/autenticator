use uuid::Uuid;

use crate::models::rbac::{
    DeleteOutcome, Permission, PermissionSummary, RelationOutcome, Role, RoleDetail, RoleSummary,
};

pub async fn get_permission_for_user(
    pool: &sqlx::PgPool,
    user_id: &Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        SELECT DISTINCT p.name
        FROM role_permissions rp
        JOIN user_roles ur ON ur.role_id = rp.role_id
        JOIN permissions p ON p.id = rp.permission_id
        WHERE ur.user_id = $1
        ORDER BY p.name
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn count_roles(pool: &sqlx::PgPool, search: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM roles WHERE name ILIKE '%' || $1 || '%'")
        .bind(search)
        .fetch_one(pool)
        .await
}

pub async fn list_roles(
    pool: &sqlx::PgPool,
    search: &str,
    limit: i64,
    offset: i64,
    order: &str,
) -> Result<Vec<RoleSummary>, sqlx::Error> {
    let sql = format!(
        "SELECT r.id, r.name, COUNT(ur.user_id)::bigint AS user_count FROM roles r LEFT JOIN user_roles ur ON ur.role_id = r.id WHERE r.name ILIKE '%' || $1 || '%' GROUP BY r.id, r.name ORDER BY r.name {order}, r.id {order} LIMIT $2 OFFSET $3"
    );
    sqlx::query_as::<_, RoleSummary>(&sql)
        .bind(search)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
}

pub async fn find_role(
    pool: &sqlx::PgPool,
    role_id: Uuid,
) -> Result<Option<RoleDetail>, sqlx::Error> {
    let role = sqlx::query_as::<_, RoleSummary>(
        "SELECT r.id, r.name, COUNT(ur.user_id)::bigint AS user_count FROM roles r LEFT JOIN user_roles ur ON ur.role_id = r.id WHERE r.id = $1 GROUP BY r.id, r.name",
    )
    .bind(role_id)
    .fetch_optional(pool)
    .await?;
    let Some(role) = role else { return Ok(None) };
    let permissions = sqlx::query_as::<_, Permission>(
        "SELECT p.id, p.name FROM permissions p JOIN role_permissions rp ON rp.permission_id = p.id WHERE rp.role_id = $1 ORDER BY p.name",
    )
    .bind(role_id)
    .fetch_all(pool)
    .await?;
    Ok(Some(RoleDetail {
        id: role.id,
        name: role.name,
        permissions,
        user_count: role.user_count,
    }))
}

pub async fn count_permissions(pool: &sqlx::PgPool, search: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM permissions WHERE name ILIKE '%' || $1 || '%'")
        .bind(search)
        .fetch_one(pool)
        .await
}

pub async fn list_permissions(
    pool: &sqlx::PgPool,
    search: &str,
    limit: i64,
    offset: i64,
    order: &str,
) -> Result<Vec<PermissionSummary>, sqlx::Error> {
    let sql = format!(
        "SELECT p.id, p.name, COUNT(rp.role_id)::bigint AS role_count FROM permissions p LEFT JOIN role_permissions rp ON rp.permission_id = p.id WHERE p.name ILIKE '%' || $1 || '%' GROUP BY p.id, p.name ORDER BY p.name {order}, p.id {order} LIMIT $2 OFFSET $3"
    );
    sqlx::query_as::<_, PermissionSummary>(&sql)
        .bind(search)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
}

pub async fn find_permission(
    pool: &sqlx::PgPool,
    permission_id: Uuid,
) -> Result<Option<PermissionSummary>, sqlx::Error> {
    sqlx::query_as::<_, PermissionSummary>(
        "SELECT p.id, p.name, COUNT(rp.role_id)::bigint AS role_count FROM permissions p LEFT JOIN role_permissions rp ON rp.permission_id = p.id WHERE p.id = $1 GROUP BY p.id, p.name",
    )
    .bind(permission_id)
    .fetch_optional(pool)
    .await
}

pub async fn create_role(pool: &sqlx::PgPool, name: &str) -> Result<Role, sqlx::Error> {
    sqlx::query_as::<_, Role>("INSERT INTO roles (name) VALUES ($1) RETURNING id, name")
        .bind(name)
        .fetch_one(pool)
        .await
}

pub async fn update_role(
    pool: &sqlx::PgPool,
    role_id: Uuid,
    name: &str,
) -> Result<Option<Role>, sqlx::Error> {
    sqlx::query_as::<_, Role>("UPDATE roles SET name = $2 WHERE id = $1 RETURNING id, name")
        .bind(role_id)
        .bind(name)
        .fetch_optional(pool)
        .await
}

pub async fn delete_role(pool: &sqlx::PgPool, role_id: Uuid) -> Result<DeleteOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM roles WHERE id = $1)")
        .bind(role_id)
        .fetch_one(&mut *tx)
        .await?;
    if !exists {
        tx.rollback().await?;
        return Ok(DeleteOutcome::NotFound);
    }
    let has_relations: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM user_roles WHERE role_id = $1) OR EXISTS(SELECT 1 FROM role_permissions WHERE role_id = $1)",
    )
    .bind(role_id)
    .fetch_one(&mut *tx)
    .await?;
    if has_relations {
        tx.rollback().await?;
        return Ok(DeleteOutcome::HasRelations);
    }
    sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(role_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(DeleteOutcome::Deleted)
}

pub async fn create_permission(pool: &sqlx::PgPool, name: &str) -> Result<Permission, sqlx::Error> {
    sqlx::query_as::<_, Permission>("INSERT INTO permissions (name) VALUES ($1) RETURNING id, name")
        .bind(name)
        .fetch_one(pool)
        .await
}

pub async fn update_permission(
    pool: &sqlx::PgPool,
    permission_id: Uuid,
    name: &str,
) -> Result<Option<Permission>, sqlx::Error> {
    sqlx::query_as::<_, Permission>(
        "UPDATE permissions SET name = $2 WHERE id = $1 RETURNING id, name",
    )
    .bind(permission_id)
    .bind(name)
    .fetch_optional(pool)
    .await
}

pub async fn delete_permission(
    pool: &sqlx::PgPool,
    permission_id: Uuid,
) -> Result<DeleteOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM permissions WHERE id = $1)")
        .bind(permission_id)
        .fetch_one(&mut *tx)
        .await?;
    if !exists {
        tx.rollback().await?;
        return Ok(DeleteOutcome::NotFound);
    }
    let has_relations: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM role_permissions WHERE permission_id = $1)",
    )
    .bind(permission_id)
    .fetch_one(&mut *tx)
    .await?;
    if has_relations {
        tx.rollback().await?;
        return Ok(DeleteOutcome::HasRelations);
    }
    sqlx::query("DELETE FROM permissions WHERE id = $1")
        .bind(permission_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(DeleteOutcome::Deleted)
}

pub async fn assign_role_to_user(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    role_id: Uuid,
) -> Result<RelationOutcome, sqlx::Error> {
    change_user_role(pool, user_id, role_id, true).await
}

pub async fn remove_role_from_user(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    role_id: Uuid,
) -> Result<RelationOutcome, sqlx::Error> {
    change_user_role(pool, user_id, role_id, false).await
}

async fn change_user_role(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    role_id: Uuid,
    assign: bool,
) -> Result<RelationOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let user_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    if !user_exists {
        tx.rollback().await?;
        return Ok(RelationOutcome::LeftNotFound);
    }
    let role_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM roles WHERE id = $1)")
        .bind(role_id)
        .fetch_one(&mut *tx)
        .await?;
    if !role_exists {
        tx.rollback().await?;
        return Ok(RelationOutcome::RightNotFound);
    }
    let rows_affected = if assign {
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT (user_id, role_id) DO NOTHING",
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&mut *tx)
        .await?
        .rows_affected()
    } else {
        sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
            .bind(user_id)
            .bind(role_id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
    };
    tx.commit().await?;
    Ok(if rows_affected == 0 {
        RelationOutcome::Unchanged
    } else {
        RelationOutcome::Changed
    })
}

pub async fn assign_permission_to_role(
    pool: &sqlx::PgPool,
    role_id: Uuid,
    permission_id: Uuid,
) -> Result<RelationOutcome, sqlx::Error> {
    change_role_permission(pool, role_id, permission_id, true).await
}

pub async fn remove_permission_from_role(
    pool: &sqlx::PgPool,
    role_id: Uuid,
    permission_id: Uuid,
) -> Result<RelationOutcome, sqlx::Error> {
    change_role_permission(pool, role_id, permission_id, false).await
}

async fn change_role_permission(
    pool: &sqlx::PgPool,
    role_id: Uuid,
    permission_id: Uuid,
    assign: bool,
) -> Result<RelationOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let role_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM roles WHERE id = $1)")
        .bind(role_id)
        .fetch_one(&mut *tx)
        .await?;
    if !role_exists {
        tx.rollback().await?;
        return Ok(RelationOutcome::LeftNotFound);
    }
    let permission_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM permissions WHERE id = $1)")
            .bind(permission_id)
            .fetch_one(&mut *tx)
            .await?;
    if !permission_exists {
        tx.rollback().await?;
        return Ok(RelationOutcome::RightNotFound);
    }
    let rows_affected = if assign {
        sqlx::query(
            "INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2) ON CONFLICT (role_id, permission_id) DO NOTHING",
        )
        .bind(role_id)
        .bind(permission_id)
        .execute(&mut *tx)
        .await?
        .rows_affected()
    } else {
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
    };
    tx.commit().await?;
    Ok(if rows_affected == 0 {
        RelationOutcome::Unchanged
    } else {
        RelationOutcome::Changed
    })
}
