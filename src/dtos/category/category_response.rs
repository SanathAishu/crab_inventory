use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::entities::category::Category;

/// Response DTO for category data
/// 
/// Separates the API response format from the internal entity structure.
/// This allows us to:
/// - Control exactly what fields are exposed in the API
/// - Add computed fields or aggregate data
/// - Version the API independently from the database schema
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CategoryResponse {
    /// Unique identifier
    #[schema(example = "550e8400-e29b-41d4-a716-446655440000", format = "uuid")]
    pub id: Uuid,

    /// Category name
    #[schema(example = "Electronics", min_length = 1, max_length = 100)]
    pub name: String,

    /// Category description
    #[schema(example = "Electronic devices and accessories")]
    pub description: Option<String>,

    /// Timestamp when the category was created (ISO 8601 format)
    #[schema(example = "2024-01-15T10:30:00Z", format = "date-time")]
    pub created_at: DateTime<Utc>,

    /// Timestamp when the category was last updated (ISO 8601 format)
    #[schema(example = "2024-01-20T14:45:00Z", format = "date-time")]
    pub updated_at: DateTime<Utc>,
}

impl From<Category> for CategoryResponse {
    /// Convert a Category entity to a CategoryResponse DTO
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
            description: category.description,
            created_at: category.created_at,
            updated_at: category.updated_at,
        }
    }
}

impl From<&Category> for CategoryResponse {
    /// Convert a Category reference to a CategoryResponse DTO
    /// Preferred over From<Category> to avoid unnecessary moves
    fn from(category: &Category) -> Self {
        Self {
            id: category.id,
            name: category.name.clone(),
            description: category.description.clone(),
            created_at: category.created_at,
            updated_at: category.updated_at,
        }
    }
}

impl CategoryResponse {
    /// Create a response from a category entity (convenience method)
    /// Alias for From trait implementation, provided for explicit API clarity
    #[allow(dead_code)]
    pub fn from_entity(category: Category) -> Self {
        Self::from(category)
    }
    
    /// Convert a vector of entities to response DTOs
    /// Prefers borrowing to avoid unnecessary moves
    pub fn from_entities(categories: &[Category]) -> Vec<Self> {
        categories.iter().map(Self::from).collect()
    }
}

#[cfg(test)]
mod category_response_tests {
    use super::*;
    
    #[test]
    fn test_from_entity() {
        let category = Category {
            id: Uuid::new_v4(),
            name: "Electronics".to_string(),
            description: Some("Electronic devices".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        
        let response = CategoryResponse::from(&category);
        
        assert_eq!(response.id, category.id);
        assert_eq!(response.name, category.name);
        assert_eq!(response.description, category.description);
    }
    
    #[test]
    fn test_from_entities() {
        let categories = vec![
            Category {
                id: Uuid::new_v4(),
                name: "Electronics".to_string(),
                description: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            Category {
                id: Uuid::new_v4(),
                name: "Books".to_string(),
                description: Some("Books and magazines".to_string()),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        ];
        
        let responses = CategoryResponse::from_entities(&categories);
        
        assert_eq!(responses.len(), 2);
        assert_eq!(responses[0].name, "Electronics");
        assert_eq!(responses[1].name, "Books");
    }
}
