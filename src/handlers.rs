pub mod health {
    use axum::{
        extract::State,
        http::StatusCode,
        response::IntoResponse,
        Json,
    };
    use chrono::Utc;
    use std::sync::Arc;

    use crate::models::{AppState, DetailedHealthResponse, DatabaseStatus, HealthResponse};

    /// Simple health check endpoint
    /// 
    /// Returns basic health status of the API
    #[utoipa::path(
        get,
        path = "/health",
        responses(
            (status = 200, description = "Service is healthy", body = HealthResponse)
        ),
        tag = "health"
    )]
    pub async fn health_check() -> impl IntoResponse {
        let response = HealthResponse {
            status: "ok".to_string(),
            timestamp: Utc::now().to_rfc3339(),
        };
        (StatusCode::OK, Json(response))
    }

    /// Detailed health check endpoint
    /// 
    /// Returns detailed health status including database connectivity
    #[utoipa::path(
        get,
        path = "/health/detailed",
        responses(
            (status = 200, description = "Detailed health information", body = DetailedHealthResponse)
        ),
        tag = "health"
    )]
    pub async fn health_detailed(
        State(state): State<Arc<AppState>>,
    ) -> impl IntoResponse {
        // Test database connection
        let db_status = match sqlx::query("SELECT 1").fetch_one(&state.db_pool).await {
            Ok(_) => DatabaseStatus {
                connected: true,
                db_type: "PostgreSQL".to_string(),
                message: "Connected".to_string(),
            },
            Err(e) => DatabaseStatus {
                connected: false,
                db_type: "PostgreSQL".to_string(),
                message: format!("Failed to connect: {e}"),
            },
        };

        let response = DetailedHealthResponse {
            status: if db_status.connected { "ok" } else { "degraded" }.to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            timestamp: Utc::now().to_rfc3339(),
            database: db_status,
        };

        (StatusCode::OK, Json(response))
    }
}
