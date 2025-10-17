use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Request DTO for updating an existing category
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateCategoryRequest {
    /// Updated category name (1-100 characters, will be trimmed)
    #[schema(example = "Consumer Electronics", min_length = 1, max_length = 100)]
    pub name: String,

    /// Updated description (can be set to null to remove)
    #[schema(example = "Consumer electronic devices and accessories")]
    pub description: Option<String>,
}

impl UpdateCategoryRequest {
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
mod update_category_tests {
    use super::*;
    
    #[test]
    fn test_valid_request() {
        let req = UpdateCategoryRequest {
            name: "Updated Electronics".to_string(),
            description: Some("Updated description".to_string()),
        };
        assert!(req.validate().is_ok());
    }
    
    #[test]
    fn test_remove_description() {
        let req = UpdateCategoryRequest {
            name: "Electronics".to_string(),
            description: None,
        };
        assert!(req.validate().is_ok());
    }
    
    #[test]
    fn test_empty_name() {
        let req = UpdateCategoryRequest {
            name: "".to_string(),
            description: None,
        };
        assert!(req.validate().is_err());
    }
}
