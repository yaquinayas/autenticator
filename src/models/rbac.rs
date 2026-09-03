use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct RoleDetail {
    pub id: Uuid,
    pub name: String,
    pub permissions: Vec<Permission>,
    pub user_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RoleSummary {
    pub id: Uuid,
    pub name: String,
    pub user_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PermissionSummary {
    pub id: Uuid,
    pub name: String,
    pub role_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct NameRequest {
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub enum DeleteOutcome {
    Deleted,
    NotFound,
    HasRelations,
}

#[derive(Debug, PartialEq)]
pub enum RelationOutcome {
    Changed,
    Unchanged,
    LeftNotFound,
    RightNotFound,
}

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
    pub total_pages: u32,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: u32, page_size: u32, total: i64) -> Self {
        let page_size = i64::from(page_size);
        let total_pages = if total == 0 {
            0
        } else {
            ((total + page_size - 1) / page_size) as u32
        };
        Self {
            items,
            page,
            page_size: page_size as u32,
            total,
            total_pages,
        }
    }
}
