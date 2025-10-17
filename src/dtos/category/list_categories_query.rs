use serde::{Deserialize, Serialize};
use utoipa::{ToSchema, IntoParams};

/// Query parameters for listing categories with pagination and filtering
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
pub struct ListCategoriesQuery {
    /// Page number (starting from 1)
    #[serde(default = "default_page")]
    #[schema(example = 1, default = 1)]
    pub page: u32,

    /// Number of items per page (max 100)
    #[serde(default = "default_page_size")]
    #[schema(example = 20, default = 20)]
    pub page_size: u32,

    /// Filter by name (case-insensitive partial match)
    #[schema(example = "electronic")]
    pub name_contains: Option<String>,

    /// Sort field: "name", "created_at", "updated_at"
    #[serde(default = "default_sort_by")]
    #[schema(example = "name", default = "name")]
    pub sort_by: String,

    /// Sort order: "asc" or "desc"
    #[serde(default = "default_sort_order")]
    #[schema(example = "asc", default = "asc")]
    pub sort_order: String,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    20
}

fn default_sort_by() -> String {
    "name".to_string()
}

fn default_sort_order() -> String {
    "asc".to_string()
}

impl ListCategoriesQuery {
    /// Validate and normalize query parameters
    pub fn validate(&mut self) -> Result<(), String> {
        // Ensure page is at least 1
        if self.page < 1 {
            self.page = 1;
        }
        
        // Cap page_size at 100
        if self.page_size > 100 {
            self.page_size = 100;
        }
        
        if self.page_size < 1 {
            self.page_size = 20;
        }
        
        // Validate sort_by field
        let valid_sort_fields = ["name", "created_at", "updated_at"];
        if !valid_sort_fields.contains(&self.sort_by.as_str()) {
            return Err(format!(
                "Invalid sort_by field. Valid options: {}",
                valid_sort_fields.join(", ")
            ));
        }
        
        // Validate sort_order
        let sort_order_lower = self.sort_order.to_lowercase();
        if sort_order_lower != "asc" && sort_order_lower != "desc" {
            return Err("sort_order must be 'asc' or 'desc'".to_string());
        }
        self.sort_order = sort_order_lower;
        
        Ok(())
    }
    
    /// Calculate the offset for database queries
    pub fn offset(&self) -> u32 {
        (self.page - 1) * self.page_size
    }
    
    /// Get the limit for database queries
    pub fn limit(&self) -> u32 {
        self.page_size
    }
}

impl Default for ListCategoriesQuery {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
            name_contains: None,
            sort_by: "name".to_string(),
            sort_order: "asc".to_string(),
        }
    }
}

#[cfg(test)]
mod list_categories_query_tests {
    use super::*;
    
    #[test]
    fn test_default_values() {
        let query = ListCategoriesQuery::default();
        assert_eq!(query.page, 1);
        assert_eq!(query.page_size, 20);
        assert_eq!(query.sort_by, "name");
        assert_eq!(query.sort_order, "asc");
    }
    
    #[test]
    fn test_offset_calculation() {
        let mut query = ListCategoriesQuery::default();
        assert_eq!(query.offset(), 0);
        
        query.page = 2;
        assert_eq!(query.offset(), 20);
        
        query.page = 5;
        query.page_size = 10;
        assert_eq!(query.offset(), 40);
    }
    
    #[test]
    fn test_page_size_cap() {
        let mut query = ListCategoriesQuery {
            page: 1,
            page_size: 200,
            name_contains: None,
            sort_by: "name".to_string(),
            sort_order: "asc".to_string(),
        };
        
        query.validate().unwrap();
        assert_eq!(query.page_size, 100);
    }
    
    #[test]
    fn test_invalid_sort_field() {
        let mut query = ListCategoriesQuery {
            page: 1,
            page_size: 20,
            name_contains: None,
            sort_by: "invalid_field".to_string(),
            sort_order: "asc".to_string(),
        };
        
        assert!(query.validate().is_err());
    }
    
    #[test]
    fn test_invalid_sort_order() {
        let mut query = ListCategoriesQuery {
            page: 1,
            page_size: 20,
            name_contains: None,
            sort_by: "name".to_string(),
            sort_order: "invalid".to_string(),
        };
        
        assert!(query.validate().is_err());
    }
}
