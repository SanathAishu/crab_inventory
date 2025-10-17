use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::dtos::category::{
    CreateCategoryRequest, UpdateCategoryRequest, CategoryResponse,
    ListCategoriesQuery, PaginatedResponse,
};
use crate::errors::ApiError;
use crate::services::category_service::CategoryService;

/// Get a single category by ID
///
/// # Responses
/// - 200: Category found and returned
/// - 404: Category not found
/// - 500: Internal server error
#[utoipa::path(
    get,
    path = "/api/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID", example = "550e8400-e29b-41d4-a716-446655440000")
    ),
    responses(
        (status = 200, description = "Category found", body = CategoryResponse,
         example = json!({"id": "550e8400-e29b-41d4-a716-446655440000", "name": "Electronics", "description": "Electronic devices and accessories", "created_at": "2024-01-15T10:30:00Z", "updated_at": "2024-01-20T14:45:00Z"})),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn get_category(
    State(service): State<Arc<CategoryService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<CategoryResponse>, ApiError> {
    let category = service
        .get_category(id)
        .await?
        .ok_or(ApiError::NotFound)?;
    
    let response = CategoryResponse::from(category);
    Ok(Json(response))
}

/// List all categories with pagination and filtering
///
/// # Query Parameters
/// - `page`: Page number (default: 1)
/// - `page_size`: Items per page (default: 20, max: 100)
/// - `name_contains`: Filter by name (case-insensitive)
/// - `sort_by`: Sort field (name, created_at, updated_at)
/// - `sort_order`: Sort direction (asc, desc)
///
/// # Responses
/// - 200: List of categories with pagination metadata
/// - 400: Invalid query parameters
/// - 500: Internal server error
#[utoipa::path(
    get,
    path = "/api/categories",
    params(
        ListCategoriesQuery
    ),
    responses(
        (status = 200, description = "List of categories", body = PaginatedResponse<CategoryResponse>,
         example = json!({"data": [{"id": "550e8400-e29b-41d4-a716-446655440000", "name": "Electronics", "description": "Electronic devices and accessories", "created_at": "2024-01-15T10:30:00Z", "updated_at": "2024-01-20T14:45:00Z"}], "pagination": {"page": 1, "page_size": 20, "total_items": 1, "total_pages": 1, "has_next": false, "has_previous": false}})),
        (status = 400, description = "Invalid query parameters"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn list_categories(
    State(service): State<Arc<CategoryService>>,
    Query(mut query): Query<ListCategoriesQuery>,
) -> Result<Json<PaginatedResponse<CategoryResponse>>, ApiError> {
    // Validate and normalize query parameters
    query.validate()
        .map_err(ApiError::InvalidRequest)?;
    
    // Get categories from service
    let categories = service.list_categories(&query).await?;
    
    // Get total count for pagination
    let total = service
        .count_categories(query.name_contains.as_deref())
        .await?;
    
    // Convert entities to response DTOs
    let responses = CategoryResponse::from_entities(&categories);
    
    // Build paginated response
    let response = PaginatedResponse::new(
        responses,
        query.page,
        query.page_size,
        total,
    );
    
    Ok(Json(response))
}

/// Create a new category
///
/// # Request Body
/// - `name`: Category name (required, 1-100 characters)
/// - `description`: Category description (optional)
///
/// # Responses
/// - 201: Category created successfully
/// - 400: Invalid request body or validation error
/// - 409: Category with same name already exists
/// - 500: Internal server error
#[utoipa::path(
    post,
    path = "/api/categories",
    request_body(content = CreateCategoryRequest, example = json!({"name": "Electronics", "description": "Electronic devices and accessories"})),
    responses(
        (status = 201, description = "Category created", body = CategoryResponse,
         example = json!({"id": "550e8400-e29b-41d4-a716-446655440000", "name": "Electronics", "description": "Electronic devices and accessories", "created_at": "2024-01-15T10:30:00Z", "updated_at": "2024-01-15T10:30:00Z"})),
        (status = 400, description = "Invalid request or validation error"),
        (status = 409, description = "Category already exists"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn create_category(
    State(service): State<Arc<CategoryService>>,
    Json(request): Json<CreateCategoryRequest>,
) -> Result<impl IntoResponse, ApiError> {
    // Validate request
    request.validate()
        .map_err(ApiError::InvalidRequest)?;
    
    // Create category via service (using &str for zero-allocation)
    let category = service
        .create_category(&request.name, request.description.as_deref())
        .await?;
    
    // Convert to response DTO
    let response = CategoryResponse::from(category);
    
    // Return 201 Created with response body
    Ok((StatusCode::CREATED, Json(response)))
}

/// Update an existing category
///
/// # Path Parameters
/// - `id`: Category ID
///
/// # Request Body
/// - `name`: Updated category name (required, 1-100 characters)
/// - `description`: Updated category description (optional, can be null to remove)
///
/// # Responses
/// - 200: Category updated successfully
/// - 400: Invalid request body or validation error
/// - 404: Category not found
/// - 409: Category with same name already exists
/// - 500: Internal server error
#[utoipa::path(
    put,
    path = "/api/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID", example = "550e8400-e29b-41d4-a716-446655440000")
    ),
    request_body(content = UpdateCategoryRequest, example = json!({"name": "Consumer Electronics", "description": "Consumer electronic devices and accessories"})),
    responses(
        (status = 200, description = "Category updated", body = CategoryResponse,
         example = json!({"id": "550e8400-e29b-41d4-a716-446655440000", "name": "Consumer Electronics", "description": "Consumer electronic devices and accessories", "created_at": "2024-01-15T10:30:00Z", "updated_at": "2024-01-20T14:45:00Z"})),
        (status = 400, description = "Invalid request or validation error"),
        (status = 404, description = "Category not found"),
        (status = 409, description = "Category with same name already exists"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn update_category(
    State(service): State<Arc<CategoryService>>,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, ApiError> {
    // Validate request
    request.validate()
        .map_err(ApiError::InvalidRequest)?;
    
    // Update category via service (using &str for zero-allocation)
    let category = service
        .update_category(id, &request.name, request.description.as_deref())
        .await?
        .ok_or(ApiError::NotFound)?;
    
    // Convert to response DTO
    let response = CategoryResponse::from(category);
    
    Ok(Json(response))
}

/// Delete a category
///
/// # Path Parameters
/// - `id`: Category ID
///
/// # Responses
/// - 204: Category deleted successfully (no content)
/// - 404: Category not found
/// - 500: Internal server error
#[utoipa::path(
    delete,
    path = "/api/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID", example = "550e8400-e29b-41d4-a716-446655440000")
    ),
    responses(
        (status = 204, description = "Category deleted successfully"),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn delete_category(
    State(service): State<Arc<CategoryService>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let deleted = service.delete_category(id).await?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Note: These would be integration tests that require a test database
    // For now, we're just ensuring the handlers compile correctly
    
    #[test]
    fn test_handlers_compile() {
        // This test ensures all handlers compile and have correct signatures
        // Real tests would use mock services or test databases
    }
}
