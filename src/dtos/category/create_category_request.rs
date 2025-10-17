use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Request DTO for creating a new category
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateCategoryRequest {
    /// Category name (1-100 characters, will be trimmed)
    #[schema(example = "Electronics", min_length = 1, max_length = 100)]
    pub name: String,

    /// Optional description of the category
    #[schema(example = "Electronic devices and accessories")]
    pub description: Option<String>,
}

impl CreateCategoryRequest {
    /// Validate the request
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        
        if name.is_empty() {
            return Err("Category name cannot be empty".to_string());
        }
        
        if name.len() > 100 {
            return Err("Category name cannot exceed 100 characters".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod create_category_tests {
    use super::*;
    
    #[test]
    fn test_valid_request() {
        let req = CreateCategoryRequest {
            name: "Electronics".to_string(),
            description: Some("Electronic devices".to_string()),
        };
        assert!(req.validate().is_ok());
    }
    
    #[test]
    fn test_empty_name() {
        let req = CreateCategoryRequest {
            name: "   ".to_string(),
            description: None,
        };
        assert!(req.validate().is_err());
    }
    
    #[test]
    fn test_name_too_long() {
        let req = CreateCategoryRequest {
            name: "a".repeat(101),
            description: None,
        };
        assert!(req.validate().is_err());
    }
}
