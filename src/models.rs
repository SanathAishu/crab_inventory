use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Service status
    pub status: String,
    /// Timestamp of the health check
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct DetailedHealthResponse {
    /// Overall service status
    pub status: String,
    /// API version
    pub version: String,
    /// Timestamp of the health check
    pub timestamp: String,
    /// Database connection status
    pub database: DatabaseStatus,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct DatabaseStatus {
    /// Database connection status
    pub connected: bool,
    /// Database type
    pub db_type: String,
    /// Additional status message
    pub message: String,
}

/// Generic error response structure
/// Reserved for future standardized error responses across all endpoints
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub details: Option<String>,
}
