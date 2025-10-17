// Category DTOs
//
// This module contains all Data Transfer Objects for Category operations:
// - Request DTOs: Define the shape of incoming API requests
// - Response DTOs: Define the shape of outgoing API responses
// - Query DTOs: Define query parameters for list/search operations

mod create_category_request;
mod update_category_request;
mod category_response;
mod list_categories_query;
mod paginated_response;

// Re-export for convenience (may be used by future modules)
#[allow(unused_imports)]
pub use create_category_request::CreateCategoryRequest;
#[allow(unused_imports)]
pub use update_category_request::UpdateCategoryRequest;
#[allow(unused_imports)]
pub use category_response::CategoryResponse;
#[allow(unused_imports)]
pub use list_categories_query::ListCategoriesQuery;
#[allow(unused_imports)]
pub use paginated_response::{PaginatedResponse, PaginationMetadata};
