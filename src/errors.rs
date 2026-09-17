use actix_web::{HttpResponse, ResponseError, http::StatusCode, web};
use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{message}")]
    Unauthorized { code: &'static str, message: String },
    #[error("{message}")]
    Forbidden { code: &'static str, message: String },
    #[error("{message}")]
    NotFound { code: &'static str, message: String },
    #[error("{message}")]
    Validation { code: &'static str, message: String },
    #[error("{message}")]
    BadRequest { code: &'static str, message: String },
    #[error("{message}")]
    Conflict { code: &'static str, message: String },
    #[error("{message}")]
    Internal { code: &'static str, message: String },
}

#[derive(Serialize)]
struct ErrorResponse<'a> {
    code: &'a str,
    message: &'a str,
    details: Option<Value>,
}

impl ApiError {
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized {
            code: "unauthorized",
            message: message.into(),
        }
    }

    pub fn forbidden(permission: &str) -> Self {
        Self::Forbidden {
            code: "permission_required",
            message: format!("Permission required: {permission}"),
        }
    }

    pub fn not_found(code: &'static str, resource: &str) -> Self {
        Self::NotFound {
            code,
            message: format!("{resource} not found"),
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            code: "validation_error",
            message: message.into(),
        }
    }

    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::BadRequest {
            code,
            message: message.into(),
        }
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            code: "internal_error",
            message: message.into(),
        }
    }

    pub fn database_with_conflict(
        error: sqlx::Error,
        code: &'static str,
        message: &'static str,
    ) -> Self {
        if error
            .as_database_error()
            .and_then(|database_error| database_error.code())
            .as_deref()
            == Some("23505")
        {
            Self::conflict(code, message)
        } else {
            Self::database(error)
        }
    }

    pub fn database(error: sqlx::Error) -> Self {
        tracing::error!(error = %error, "Database operation failed");
        Self::Internal {
            code: "internal_error",
            message: "Internal server error".to_string(),
        }
    }

    fn parts(&self) -> (&'static str, &str) {
        match self {
            Self::Unauthorized { code, message }
            | Self::Forbidden { code, message }
            | Self::NotFound { code, message }
            | Self::Validation { code, message }
            | Self::BadRequest { code, message }
            | Self::Conflict { code, message }
            | Self::Internal { code, message } => (code, message),
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            Self::Forbidden { .. } => StatusCode::FORBIDDEN,
            Self::NotFound { .. } => StatusCode::NOT_FOUND,
            Self::Validation { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Self::BadRequest { .. } => StatusCode::BAD_REQUEST,
            Self::Conflict { .. } => StatusCode::CONFLICT,
            Self::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let (code, message) = self.parts();
        HttpResponse::build(self.status_code()).json(ErrorResponse {
            code,
            message,
            details: None,
        })
    }
}

pub fn json_config() -> web::JsonConfig {
    web::JsonConfig::default()
        .error_handler(|_, _| ApiError::bad_request("invalid_json", "Invalid JSON payload").into())
}

pub fn query_config() -> web::QueryConfig {
    web::QueryConfig::default().error_handler(|_, _| {
        ApiError::bad_request("invalid_query", "Invalid query parameters").into()
    })
}

pub fn path_config() -> web::PathConfig {
    web::PathConfig::default().error_handler(|_, _| {
        ApiError::bad_request("invalid_path", "Invalid path parameters").into()
    })
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::database(error)
    }
}
