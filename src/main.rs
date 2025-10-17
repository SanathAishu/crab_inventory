use axum::{
    routing::{get, post, put, delete},
    Router,
};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod handlers;
mod category_handlers;
mod models;
mod errors;
mod db;
mod entities;
mod repositories;
mod services;
mod dtos;

use handlers::health;
use models::AppState;
use repositories::implementations::category::PostgresCategoryRepository;
use services::category_service::CategoryService;

#[derive(OpenApi)]
#[openapi(
    paths(
        // Health endpoints
        health::health_check,
        health::health_detailed,
        // Category endpoints
        category_handlers::get_category,
        category_handlers::list_categories,
        category_handlers::create_category,
        category_handlers::update_category,
        category_handlers::delete_category,
    ),
    components(
        schemas(
            // Health models
            models::HealthResponse,
            models::DetailedHealthResponse,
            models::DatabaseStatus,
            // Category DTOs
            dtos::category::CategoryResponse,
            dtos::category::CreateCategoryRequest,
            dtos::category::UpdateCategoryRequest,
            dtos::category::ListCategoriesQuery,
            dtos::category::PaginatedResponse<dtos::category::CategoryResponse>,
            dtos::category::PaginationMetadata,
        )
    ),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "categories", description = "Category management endpoints")
    ),
    info(
        title = "Inventory Management API",
        version = "0.1.0",
        description = "REST API for inventory management system with PostgreSQL backend. Features include category management with full CRUD operations, pagination, filtering, and sorting capabilities.",
        contact(
            name = "API Support",
            email = "support@inventory-api.com"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    )
)]
pub struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    // Initialize database connection
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://inventory_user:inventory_password@localhost:5432/inventory_db".to_string());

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    tracing::info!("✅ Database connection established");

    // Initialize repository layer (Dependency Injection)
    let category_repository = Arc::new(PostgresCategoryRepository::new(pool.clone()));
    
    // Initialize service layer (Composition)
    let category_service = Arc::new(CategoryService::new(category_repository));
    
    // Keep AppState for health endpoints
    let health_state = Arc::new(AppState { db_pool: pool });

    // Build API routes
    let api_routes = Router::new()
        // Category endpoints
        .route("/categories", get(category_handlers::list_categories))
        .route("/categories", post(category_handlers::create_category))
        .route("/categories/:id", get(category_handlers::get_category))
        .route("/categories/:id", put(category_handlers::update_category))
        .route("/categories/:id", delete(category_handlers::delete_category))
        .with_state(category_service);

    // Build complete app
    let app = Router::new()
        // Health endpoints
        .route("/health", get(health::health_check))
        .route("/health/detailed", get(health::health_detailed))
        .with_state(health_state)
        // API routes under /api prefix
        .nest("/api", api_routes)
        // Swagger UI
        .merge(SwaggerUi::new("/docs").url("/api-doc/openapi.json", ApiDoc::openapi()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    
    tracing::info!("🚀 Server running on http://0.0.0.0:3000");
    tracing::info!("📚 OpenAPI docs available at http://0.0.0.0:3000/docs");
    tracing::info!("🔗 API endpoints:");
    tracing::info!("   GET    /api/categories - List categories with pagination");
    tracing::info!("   POST   /api/categories - Create category");
    tracing::info!("   GET    /api/categories/:id - Get category by ID");
    tracing::info!("   PUT    /api/categories/:id - Update category");
    tracing::info!("   DELETE /api/categories/:id - Delete category");

    axum::serve(listener, app).await?;

    Ok(())
}

