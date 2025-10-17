use async_trait::async_trait;
use crate::entities::category::Category;
use crate::errors::RepositoryResult;
use crate::repositories::traits::{CategoryRepository, CategoryQueryParams};
use sqlx::PgPool;
use uuid::Uuid;

/// PostgreSQL implementation of CategoryRepository (Dependency Inversion Principle)
/// 
/// Other implementations can be: MySqlCategoryRepository, MockCategoryRepository, etc.
/// 
/// Features:
/// - Pagination support (limit/offset)
/// - Filtering (case-insensitive name search)
/// - Sorting (by name, created_at, updated_at)
/// - Count queries for pagination metadata
/// 
/// Error Handling:
/// - SQLx errors are automatically converted to RepositoryError via From trait
/// - PostgreSQL constraint violations (unique, FK) are mapped to specific error types
pub struct PostgresCategoryRepository {
    pool: PgPool,
}

impl PostgresCategoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    /// Build WHERE clause for filtering
    fn build_where_clause(name_contains: Option<&str>) -> String {
        if name_contains.is_some() {
            "WHERE LOWER(name) LIKE LOWER($1)".to_string()
        } else {
            String::new()
        }
    }
    
    /// Build ORDER BY clause for sorting
    fn build_order_clause(sort_by: &str, sort_order: &str) -> String {
        let order = if sort_order.to_lowercase() == "desc" {
            "DESC"
        } else {
            "ASC"
        };
        
        // Sanitize sort_by to prevent SQL injection
        let column = match sort_by {
            "created_at" => "created_at",
            "updated_at" => "updated_at",
            _ => "name", // Default to name
        };
        
        format!("ORDER BY {column} {order}")
    }
}

#[async_trait]
impl CategoryRepository for PostgresCategoryRepository {
    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Category>> {
        let result = sqlx::query_as::<_, Category>(
            "SELECT * FROM inventory.categories WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?; // sqlx::Error is automatically converted to RepositoryError
        
        Ok(result)
    }

    async fn find_all(&self, params: &CategoryQueryParams) -> RepositoryResult<Vec<Category>> {
        let where_clause = Self::build_where_clause(params.name_contains.as_deref());
        let order_clause = Self::build_order_clause(&params.sort_by, &params.sort_order);
        
        let query = format!(
            "SELECT * FROM inventory.categories {where_clause} {order_clause} LIMIT $1 OFFSET $2"
        );
        
        let mut query_builder = sqlx::query_as::<_, Category>(&query);
        
        // Bind filter parameter if present
        if let Some(name) = &params.name_contains {
            query_builder = query_builder.bind(format!("%{name}%"));
        }
        
        // Bind limit and offset
        // Note: If name_contains is present, limit is $2 and offset is $3
        // If not present, limit is $1 and offset is $2
        let categories = if params.name_contains.is_some() {
            query_builder
                .bind(params.limit as i64)
                .bind(params.offset as i64)
                .fetch_all(&self.pool)
                .await?
        } else {
            query_builder
                .bind(params.limit as i64)
                .bind(params.offset as i64)
                .fetch_all(&self.pool)
                .await?
        };
        
        Ok(categories)
    }
    
    async fn count(&self, name_contains: Option<&str>) -> RepositoryResult<u64> {
        let where_clause = Self::build_where_clause(name_contains);
        let query = format!("SELECT COUNT(*) as count FROM inventory.categories {where_clause}");
        
        let count: (i64,) = if let Some(name) = name_contains {
            sqlx::query_as(&query)
                .bind(format!("%{name}%"))
                .fetch_one(&self.pool)
                .await?
        } else {
            sqlx::query_as(&query)
                .fetch_one(&self.pool)
                .await?
        };
        
        Ok(count.0 as u64)
    }

    async fn create(&self, name: &str, description: Option<&str>) -> RepositoryResult<Category> {
        let category = sqlx::query_as::<_, Category>(
            "INSERT INTO inventory.categories (id, name, description) 
             VALUES (uuid_generate_v4(), $1, $2) 
             RETURNING *"
        )
        .bind(name)
        .bind(description)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(category)
    }

    async fn update(&self, id: Uuid, name: &str, description: Option<&str>) -> RepositoryResult<Option<Category>> {
        let result = sqlx::query_as::<_, Category>(
            "UPDATE inventory.categories 
             SET name = $1, description = $2, updated_at = NOW() 
             WHERE id = $3 
             RETURNING *"
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(result)
    }

    async fn delete(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query(
            "DELETE FROM inventory.categories WHERE id = $1"
        )
        .bind(id)
        .execute(&self.pool)
        .await?;
        
        // Return true if one row was deleted, false if not found
        Ok(result.rows_affected() > 0)
    }
}
