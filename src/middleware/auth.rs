use actix_web::{FromRequest, HttpRequest, dev::Payload};
use futures::future::{Ready, ready};
use serde::{Deserialize, Serialize};

use crate::errors::ApiError;
use crate::utils::jwt::verify_jwt_rs256;

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub email: String,
    pub perms: Vec<String>,
}

impl AuthUser {
    pub fn require_permission(&self, permission: &str) -> Result<(), crate::errors::ApiError> {
        if self.perms.iter().any(|current| current == permission) {
            Ok(())
        } else {
            Err(crate::errors::ApiError::forbidden(permission))
        }
    }
}

impl FromRequest for AuthUser {
    type Error = ApiError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let auth_header = match req.headers().get("Authorization") {
            Some(h) => h.to_str().unwrap_or(""),
            None => return ready(Err(ApiError::unauthorized("Missing Authorization header"))),
        };

        let token = match auth_header.strip_prefix("Bearer ") {
            Some(t) => t,
            None => {
                return ready(Err(ApiError::unauthorized(
                    "Invalid Authorization header format",
                )));
            }
        };
        match verify_jwt_rs256(token) {
            Ok(claims) => ready(Ok(AuthUser {
                user_id: claims.claims.sub,
                perms: claims.claims.perms,
                email: claims.claims.email,
            })),
            Err(_) => ready(Err(ApiError::unauthorized("Invalid or expired token"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_permission_accepts_an_assigned_permission() {
        let user = AuthUser {
            user_id: "user-id".to_string(),
            email: "admin@example.com".to_string(),
            perms: vec!["users.read".to_string()],
        };
        assert!(user.require_permission("users.read").is_ok());
    }

    #[test]
    fn require_permission_rejects_a_missing_permission() {
        let user = AuthUser {
            user_id: "user-id".to_string(),
            email: "user@example.com".to_string(),
            perms: Vec::new(),
        };
        assert!(user.require_permission("users.read").is_err());
    }
}
