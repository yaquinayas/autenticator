use actix_web::{HttpResponse, delete, get, patch, post, put, web};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::ApiError,
    middleware::auth::AuthUser,
    models::{
        rbac::{
            DeleteOutcome, NameRequest, Page, PageQuery, PermissionSummary, RelationOutcome,
            RoleDetail,
        },
        user::{CreateUserRequest, UserSummary},
    },
    repository::{audit, rbac, session, user},
    utils::hash::hash_password,
};

#[get("/audit-events")]
pub async fn list_audit_events(
    auth: AuthUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("audit.read")?;
    Ok(HttpResponse::Ok().json(audit::list(pool.get_ref()).await?))
}

#[get("/sessions")]
pub async fn list_sessions(
    auth: AuthUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("sessions.read")?;
    Ok(HttpResponse::Ok().json(session::list_active(pool.get_ref()).await?))
}

#[delete("/sessions/{session_id}")]
pub async fn revoke_session(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("sessions.revoke")?;
    if !session::revoke(pool.get_ref(), path.into_inner()).await? {
        return Err(ApiError::not_found("session_not_found", "Active session"));
    }
    Ok(HttpResponse::NoContent().finish())
}

struct PageParams {
    page: u32,
    page_size: u32,
    search: String,
    sort: String,
    order: &'static str,
    offset: i64,
}

fn page_params(
    query: PageQuery,
    allowed_sorts: &[&str],
    default_sort: &str,
) -> Result<PageParams, ApiError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    if page == 0 {
        return Err(ApiError::validation(
            "page must be greater than or equal to 1",
        ));
    }
    if !(1..=100).contains(&page_size) {
        return Err(ApiError::validation("page_size must be between 1 and 100"));
    }
    let sort = query.sort.unwrap_or_else(|| default_sort.to_string());
    if !allowed_sorts.contains(&sort.as_str()) {
        return Err(ApiError::validation(
            "sort is not supported for this resource",
        ));
    }
    let order = match query.order.as_deref().unwrap_or("asc") {
        "asc" => "ASC",
        "desc" => "DESC",
        _ => return Err(ApiError::validation("order must be asc or desc")),
    };
    let offset = i64::from(page - 1) * i64::from(page_size);
    Ok(PageParams {
        page,
        page_size,
        search: query.search.unwrap_or_default().trim().to_string(),
        sort,
        order,
        offset,
    })
}

fn normalize_email(email: &str) -> Result<String, ApiError> {
    let email = email.trim().to_lowercase();
    let valid = email.len() <= 255
        && email
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
    if !valid {
        return Err(ApiError::validation("email is invalid"));
    }
    Ok(email)
}

fn normalize_name(name: &str, permission: bool) -> Result<String, ApiError> {
    let name = name.trim().to_lowercase();
    let valid_characters = name.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || "._-".contains(character)
    });
    if name.is_empty() || !valid_characters || (permission && !name.contains('.')) {
        let resource = if permission { "permission" } else { "role" };
        return Err(ApiError::validation(format!("{resource} name is invalid")));
    }
    Ok(name)
}

fn relation_response(
    outcome: RelationOutcome,
    left_code: &'static str,
    left_resource: &str,
    right_code: &'static str,
    right_resource: &str,
) -> Result<HttpResponse, ApiError> {
    match outcome {
        RelationOutcome::Changed | RelationOutcome::Unchanged => {
            Ok(HttpResponse::NoContent().finish())
        }
        RelationOutcome::LeftNotFound => Err(ApiError::not_found(left_code, left_resource)),
        RelationOutcome::RightNotFound => Err(ApiError::not_found(right_code, right_resource)),
    }
}

#[get("/users")]
pub async fn list_users(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    query: web::Query<PageQuery>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.read")?;
    let params = page_params(query.into_inner(), &["email", "created_at"], "created_at")?;
    let total = user::count(pool.get_ref(), &params.search).await?;
    let items = user::list(
        pool.get_ref(),
        &params.search,
        i64::from(params.page_size),
        params.offset,
        &params.sort,
        params.order,
    )
    .await?;
    Ok(HttpResponse::Ok().json(Page::new(items, params.page, params.page_size, total)))
}

#[get("/users/{user_id}")]
pub async fn get_user(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.read")?;
    let item = user::find(pool.get_ref(), path.into_inner())
        .await?
        .ok_or_else(|| ApiError::not_found("user_not_found", "User"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[post("/users")]
pub async fn create_user(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    payload: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.create")?;
    let request = payload.into_inner();
    let email = normalize_email(&request.email)?;
    if request.password.is_empty() {
        return Err(ApiError::validation("password must not be empty"));
    }
    let password_hash = hash_password(&request.password)
        .map_err(|_| ApiError::internal("Password could not be processed"))?;
    let created = user::create(pool.get_ref(), &email, &password_hash)
        .await
        .map_err(|error| {
            ApiError::database_with_conflict(
                error,
                "user_exists",
                "User with this email already exists",
            )
        })?;
    Ok(HttpResponse::Created().json(UserSummary {
        id: created.id,
        email: created.email,
        created_at: created.created_at,
        roles: Vec::new(),
    }))
}

#[delete("/users/{user_id}")]
pub async fn delete_user(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.delete")?;
    if !user::delete(pool.get_ref(), path.into_inner()).await? {
        return Err(ApiError::not_found("user_not_found", "User"));
    }
    Ok(HttpResponse::NoContent().finish())
}

#[put("/users/{user_id}/roles/{role_id}")]
pub async fn assign_user_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.roles.manage")?;
    let (user_id, role_id) = path.into_inner();
    relation_response(
        rbac::assign_role_to_user(pool.get_ref(), user_id, role_id).await?,
        "user_not_found",
        "User",
        "role_not_found",
        "Role",
    )
}

#[delete("/users/{user_id}/roles/{role_id}")]
pub async fn remove_user_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("users.roles.manage")?;
    let (user_id, role_id) = path.into_inner();
    relation_response(
        rbac::remove_role_from_user(pool.get_ref(), user_id, role_id).await?,
        "user_not_found",
        "User",
        "role_not_found",
        "Role",
    )
}

#[get("/roles")]
pub async fn list_roles(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    query: web::Query<PageQuery>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.read")?;
    let params = page_params(query.into_inner(), &["name"], "name")?;
    let total = rbac::count_roles(pool.get_ref(), &params.search).await?;
    let items = rbac::list_roles(
        pool.get_ref(),
        &params.search,
        i64::from(params.page_size),
        params.offset,
        params.order,
    )
    .await?;
    Ok(HttpResponse::Ok().json(Page::new(items, params.page, params.page_size, total)))
}

#[get("/roles/{role_id}")]
pub async fn get_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.read")?;
    let item = rbac::find_role(pool.get_ref(), path.into_inner())
        .await?
        .ok_or_else(|| ApiError::not_found("role_not_found", "Role"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[post("/roles")]
pub async fn create_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    payload: web::Json<NameRequest>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.create")?;
    let name = normalize_name(&payload.name, false)?;
    let role = rbac::create_role(pool.get_ref(), &name)
        .await
        .map_err(|error| {
            ApiError::database_with_conflict(error, "role_exists", "Role already exists")
        })?;
    Ok(HttpResponse::Created().json(RoleDetail {
        id: role.id,
        name: role.name,
        permissions: Vec::new(),
        user_count: 0,
    }))
}

#[patch("/roles/{role_id}")]
pub async fn update_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    payload: web::Json<NameRequest>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.update")?;
    let role_id = path.into_inner();
    let name = normalize_name(&payload.name, false)?;
    rbac::update_role(pool.get_ref(), role_id, &name)
        .await
        .map_err(|error| {
            ApiError::database_with_conflict(error, "role_exists", "Role already exists")
        })?
        .ok_or_else(|| ApiError::not_found("role_not_found", "Role"))?;
    let role = rbac::find_role(pool.get_ref(), role_id)
        .await?
        .ok_or_else(|| ApiError::not_found("role_not_found", "Role"))?;
    Ok(HttpResponse::Ok().json(role))
}

#[delete("/roles/{role_id}")]
pub async fn delete_role(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.delete")?;
    match rbac::delete_role(pool.get_ref(), path.into_inner()).await? {
        DeleteOutcome::Deleted => Ok(HttpResponse::NoContent().finish()),
        DeleteOutcome::NotFound => Err(ApiError::not_found("role_not_found", "Role")),
        DeleteOutcome::HasRelations => Err(ApiError::conflict(
            "role_has_relations",
            "Role has assigned users or permissions",
        )),
    }
}

#[put("/roles/{role_id}/permissions/{permission_id}")]
pub async fn assign_role_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.permissions.manage")?;
    let (role_id, permission_id) = path.into_inner();
    relation_response(
        rbac::assign_permission_to_role(pool.get_ref(), role_id, permission_id).await?,
        "role_not_found",
        "Role",
        "permission_not_found",
        "Permission",
    )
}

#[delete("/roles/{role_id}/permissions/{permission_id}")]
pub async fn remove_role_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("roles.permissions.manage")?;
    let (role_id, permission_id) = path.into_inner();
    relation_response(
        rbac::remove_permission_from_role(pool.get_ref(), role_id, permission_id).await?,
        "role_not_found",
        "Role",
        "permission_not_found",
        "Permission",
    )
}

#[get("/permissions")]
pub async fn list_permissions(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    query: web::Query<PageQuery>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("permissions.read")?;
    let params = page_params(query.into_inner(), &["name"], "name")?;
    let total = rbac::count_permissions(pool.get_ref(), &params.search).await?;
    let items = rbac::list_permissions(
        pool.get_ref(),
        &params.search,
        i64::from(params.page_size),
        params.offset,
        params.order,
    )
    .await?;
    Ok(HttpResponse::Ok().json(Page::new(items, params.page, params.page_size, total)))
}

#[get("/permissions/{permission_id}")]
pub async fn get_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("permissions.read")?;
    let item = rbac::find_permission(pool.get_ref(), path.into_inner())
        .await?
        .ok_or_else(|| ApiError::not_found("permission_not_found", "Permission"))?;
    Ok(HttpResponse::Ok().json(item))
}

#[post("/permissions")]
pub async fn create_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    payload: web::Json<NameRequest>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("permissions.create")?;
    let name = normalize_name(&payload.name, true)?;
    let permission = rbac::create_permission(pool.get_ref(), &name)
        .await
        .map_err(|error| {
            ApiError::database_with_conflict(
                error,
                "permission_exists",
                "Permission already exists",
            )
        })?;
    Ok(HttpResponse::Created().json(PermissionSummary {
        id: permission.id,
        name: permission.name,
        role_count: 0,
    }))
}

#[patch("/permissions/{permission_id}")]
pub async fn update_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    payload: web::Json<NameRequest>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("permissions.update")?;
    let permission_id = path.into_inner();
    let name = normalize_name(&payload.name, true)?;
    rbac::update_permission(pool.get_ref(), permission_id, &name)
        .await
        .map_err(|error| {
            ApiError::database_with_conflict(
                error,
                "permission_exists",
                "Permission already exists",
            )
        })?
        .ok_or_else(|| ApiError::not_found("permission_not_found", "Permission"))?;
    let permission = rbac::find_permission(pool.get_ref(), permission_id)
        .await?
        .ok_or_else(|| ApiError::not_found("permission_not_found", "Permission"))?;
    Ok(HttpResponse::Ok().json(permission))
}

#[delete("/permissions/{permission_id}")]
pub async fn delete_permission(
    auth: AuthUser,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    auth.require_permission("permissions.delete")?;
    match rbac::delete_permission(pool.get_ref(), path.into_inner()).await? {
        DeleteOutcome::Deleted => Ok(HttpResponse::NoContent().finish()),
        DeleteOutcome::NotFound => Err(ApiError::not_found("permission_not_found", "Permission")),
        DeleteOutcome::HasRelations => Err(ApiError::conflict(
            "permission_has_relations",
            "Permission has assigned roles",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_query() -> PageQuery {
        PageQuery {
            page: None,
            page_size: None,
            search: None,
            sort: None,
            order: None,
        }
    }

    #[test]
    fn page_params_apply_defaults() {
        let params = page_params(empty_query(), &["created_at"], "created_at").unwrap();
        assert_eq!(params.page, 1);
        assert_eq!(params.page_size, 20);
        assert_eq!(params.offset, 0);
        assert_eq!(params.sort, "created_at");
        assert_eq!(params.order, "ASC");
    }

    #[test]
    fn page_params_reject_invalid_values() {
        let mut query = empty_query();
        query.page = Some(0);
        assert!(page_params(query, &["created_at"], "created_at").is_err());

        let mut query = empty_query();
        query.page_size = Some(101);
        assert!(page_params(query, &["created_at"], "created_at").is_err());

        let mut query = empty_query();
        query.sort = Some("password_hash".to_string());
        assert!(page_params(query, &["created_at"], "created_at").is_err());

        let mut query = empty_query();
        query.order = Some("invalid".to_string());
        assert!(page_params(query, &["created_at"], "created_at").is_err());
    }

    #[test]
    fn email_is_trimmed_lowercased_and_validated() {
        assert_eq!(
            normalize_email(" Admin@Example.COM ").unwrap(),
            "admin@example.com"
        );
        assert!(normalize_email("invalid-email").is_err());
        assert!(normalize_email("@example.com").is_err());
    }

    #[test]
    fn names_are_normalized_and_permission_names_require_a_dot() {
        assert_eq!(normalize_name(" Editor ", false).unwrap(), "editor");
        assert_eq!(normalize_name(" Users.Read ", true).unwrap(), "users.read");
        assert!(normalize_name("users read", true).is_err());
        assert!(normalize_name("users", true).is_err());
    }
}
