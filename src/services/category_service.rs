use crate::entities::category::Category;
use crate::errors::{ServiceResult, ServiceError};
use crate::repositories::traits::{CategoryRepository, CategoryQueryParams};
use crate::dtos::category::ListCategoriesQuery;
use uuid::Uuid;
use std::sync::Arc;

/// Service for Category business logic (Single Responsibility Principle)
/// 
/// Separates business logic from HTTP handlers and database operations.
/// Handles:
/// - Input validation (name not empty, proper trimming)
/// - Business rules (future: duplicate checking, relationship validation)
/// - Coordination with repository layer
/// - Query parameter conversion (DTO → Repository params)
pub struct CategoryService {
    repository: Arc<dyn CategoryRepository>,
}

impl CategoryService {
    /// Create a new CategoryService with any repository implementation
    /// This follows Dependency Inversion - depends on abstraction, not concrete implementation
    pub fn new(repository: Arc<dyn CategoryRepository>) -> Self {
        Self { repository }
    }

    /// Get a category by ID
    /// Returns None if not found
    pub async fn get_category(&self, id: Uuid) -> ServiceResult<Option<Category>> {
        self.repository.find_by_id(id).await.map_err(Into::into)
    }

    /// List categories with pagination, filtering, and sorting
    /// 
    /// Converts ListCategoriesQuery DTO to CategoryQueryParams for repository
    /// Uses the From trait implementation to avoid multiple clones
    pub async fn list_categories(&self, query: &ListCategoriesQuery) -> ServiceResult<Vec<Category>> {
        let params = CategoryQueryParams::from(query);
        self.repository.find_all(&params).await.map_err(Into::into)
    }
    
    /// Count total categories matching the filter
    /// Used for pagination metadata
    pub async fn count_categories(&self, name_contains: Option<&str>) -> ServiceResult<u64> {
        self.repository.count(name_contains).await.map_err(Into::into)
    }

    /// Create a new category with validation
    /// 
    /// # Arguments
    /// * `name` - Category name (will be trimmed, 1-100 chars after trimming)
    /// * `description` - Optional description
    /// 
    /// # Returns
    /// * `Ok(Category)` - Successfully created category
    /// * `Err(ServiceError::ValidationError)` - Invalid input (empty name or >100 chars)
    /// * `Err(ServiceError::DuplicateEntry)` - Category name already exists
    /// * `Err(ServiceError::Repository)` - Database error
    /// 
    /// # Examples
    /// ```
    /// # use your_crate::services::CategoryService;
    /// # use std::sync::Arc;
    /// # async fn example(service: Arc<CategoryService>) -> Result<(), Box<dyn std::error::Error>> {
    /// let category = service.create_category("Electronics", Some("Gadgets")).await?;
    /// # Ok(())
    /// # }
    /// ```
    /// 
    /// # Business Rules
    /// - Name cannot be empty or whitespace-only
    /// - Name is trimmed before storage
    /// - Name must not exceed 100 characters after trimming
    pub async fn create_category(
        &self, 
        name: &str, 
        description: Option<&str>
    ) -> ServiceResult<Category> {
        // Business logic: validate name is not empty
        let name = name.trim();
        if name.is_empty() {
            return Err(ServiceError::ValidationError(
                "Category name cannot be empty".to_string()
            ));
        }

        // Validate name length (example business rule)
        if name.len() > 100 {
            return Err(ServiceError::ValidationError(
                "Category name cannot exceed 100 characters".to_string()
            ));
        }

        self.repository
            .create(name, description)
            .await
            .map_err(|e| ServiceError::Repository(format!("Failed to create category '{name}': {e}")))
    }

    /// Update an existing category
    /// 
    /// # Arguments
    /// * `id` - UUID of the category to update
    /// * `name` - New category name (will be trimmed, 1-100 chars after trimming)
    /// * `description` - New optional description
    /// 
    /// # Returns
    /// * `Ok(Some(Category))` - Successfully updated category
    /// * `Ok(None)` - Category not found
    /// * `Err(ServiceError::ValidationError)` - Invalid input
    /// * `Err(ServiceError::Repository)` - Database error
    /// 
    /// # Examples
    /// ```
    /// # use your_crate::services::CategoryService;
    /// # use uuid::Uuid;
    /// # use std::sync::Arc;
    /// # async fn example(service: Arc<CategoryService>, id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
    /// if let Some(updated) = service.update_category(id, "New Name", None).await? {
    ///     println!("Updated: {}", updated.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    /// 
    /// # Business Rules
    /// - Same validation rules as create
    /// - Returns None if category doesn't exist
    pub async fn update_category(
        &self, 
        id: Uuid, 
        name: &str, 
        description: Option<&str>
    ) -> ServiceResult<Option<Category>> {
        // Business logic: validate name is not empty
        let name = name.trim();
        if name.is_empty() {
            return Err(ServiceError::ValidationError(
                "Category name cannot be empty".to_string()
            ));
        }

        // Validate name length
        if name.len() > 100 {
            return Err(ServiceError::ValidationError(
                "Category name cannot exceed 100 characters".to_string()
            ));
        }

        self.repository
            .update(id, name, description)
            .await
            .map_err(|e| ServiceError::Repository(format!("Failed to update category {id}: {e}")))
    }

    /// Delete a category
    /// Returns true if deleted, false if not found
    pub async fn delete_category(&self, id: Uuid) -> ServiceResult<bool> {
        self.repository.delete(id).await.map_err(Into::into)
    }
}
