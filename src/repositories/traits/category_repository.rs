use async_trait::async_trait;
use crate::entities::category::Category;
use crate::errors::RepositoryResult;
use uuid::Uuid;

/// Query parameters for filtering and pagination
#[derive(Debug, Clone)]
pub struct CategoryQueryParams {
    /// Filter by name (case-insensitive partial match)
    pub name_contains: Option<String>,
    /// Sort field: "name", "created_at", "updated_at"
    pub sort_by: String,
    /// Sort order: "asc" or "desc"
    pub sort_order: String,
    /// Number of records to skip (for pagination)
    pub offset: u32,
    /// Maximum number of records to return
    pub limit: u32,
}

impl Default for CategoryQueryParams {
    fn default() -> Self {
        Self {
            name_contains: None,
            sort_by: "name".to_string(),
            sort_order: "asc".to_string(),
            offset: 0,
            limit: 20,
        }
    }
}

// Import for From implementation
use crate::dtos::category::ListCategoriesQuery;

/// Convert from DTO query to repository query parameters
/// This implementation handles the cloning in one place, avoiding
/// multiple clones in the service layer
impl From<&ListCategoriesQuery> for CategoryQueryParams {
    fn from(query: &ListCategoriesQuery) -> Self {
        Self {
            name_contains: query.name_contains.clone(),
            sort_by: query.sort_by.clone(),
            sort_order: query.sort_order.clone(),
            offset: query.offset(),
            limit: query.limit(),
        }
    }
}

/// Repository trait for Category operations (Interface Segregation Principle)
/// This allows for multiple implementations (PostgreSQL, MySQL, Mock, etc.)
/// 
/// Uses domain-specific RepositoryResult instead of database-specific errors
#[async_trait]
pub trait CategoryRepository: Send + Sync {
    /// Fetch a single category by ID
    /// Returns None if not found
    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Category>>;
    
    /// List categories with filtering, sorting, and pagination
    /// 
    /// # Arguments
    /// * `params` - Query parameters for filtering and pagination
    /// 
    /// # Returns
    /// A vector of categories matching the criteria
    async fn find_all(&self, params: &CategoryQueryParams) -> RepositoryResult<Vec<Category>>;
    
    /// Count total categories matching the filter criteria
    /// Used for pagination metadata
    /// 
    /// # Arguments
    /// * `name_contains` - Optional name filter (same as in find_all)
    async fn count(&self, name_contains: Option<&str>) -> RepositoryResult<u64>;
    
    /// Create a new category
    /// Returns the created category with generated ID
    async fn create(&self, name: &str, description: Option<&str>) -> RepositoryResult<Category>;
    
    /// Update an existing category
    /// Returns None if category doesn't exist
    async fn update(&self, id: Uuid, name: &str, description: Option<&str>) -> RepositoryResult<Option<Category>>;
    
    /// Delete a category by ID
    /// Returns true if deleted, false if not found
    async fn delete(&self, id: Uuid) -> RepositoryResult<bool>;
}
