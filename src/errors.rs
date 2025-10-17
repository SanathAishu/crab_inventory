pub mod domain_errors;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

// Re-export domain errors
pub use domain_errors::{ServiceError, RepositoryResult, ServiceResult};

/// Top-level API errors
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Not found")]
    NotFound,

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    /// Reserved for future use (authentication errors, rate limiting, etc.)
    #[allow(dead_code)]
    #[error("Internal server error")]
    InternalError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::DatabaseError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Resource not found".to_string()),
            ApiError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string()),
        };

        let body = Json(json!({
            "error": error_message,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}

/// Type alias for API results
/// Reserved for future use in consistent API responses
#[allow(dead_code)]
pub type ApiResult<T> = Result<T, ApiError>;

// Convert ServiceError to ApiError for HTTP responses
impl From<ServiceError> for ApiError {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::ValidationError(msg) => ApiError::InvalidRequest(msg),
            ServiceError::NotFound(_msg) => ApiError::NotFound,
            ServiceError::DuplicateEntry(msg) => {
                ApiError::InvalidRequest(format!("Duplicate entry: {msg}"))
            }
            ServiceError::BusinessRuleViolation(msg) => ApiError::InvalidRequest(msg),
            ServiceError::Repository(msg) => ApiError::DatabaseError(msg),
        }
    }
}
