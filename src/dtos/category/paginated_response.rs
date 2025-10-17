use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Paginated response wrapper for list endpoints
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResponse<T> {
    /// The data items for the current page
    pub data: Vec<T>,
    
    /// Pagination metadata
    pub pagination: PaginationMetadata,
}

/// Pagination metadata
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginationMetadata {
    /// Current page number (starting from 1)
    #[schema(example = 1, minimum = 1)]
    pub page: u32,

    /// Number of items per page
    #[schema(example = 20, minimum = 1, maximum = 100)]
    pub page_size: u32,

    /// Total number of items across all pages
    #[schema(example = 150, minimum = 0)]
    pub total_items: u64,

    /// Total number of pages
    #[schema(example = 8, minimum = 0)]
    pub total_pages: u32,

    /// Whether there is a next page
    #[schema(example = true)]
    pub has_next: bool,

    /// Whether there is a previous page
    #[schema(example = false)]
    pub has_previous: bool,
}

impl<T> PaginatedResponse<T> {
    /// Create a new paginated response
    pub fn new(data: Vec<T>, page: u32, page_size: u32, total_items: u64) -> Self {
        let total_pages = ((total_items as f64) / (page_size as f64)).ceil() as u32;
        let has_next = page < total_pages;
        let has_previous = page > 1;
        
        Self {
            data,
            pagination: PaginationMetadata {
                page,
                page_size,
                total_items,
                total_pages,
                has_next,
                has_previous,
            },
        }
    }
}

#[cfg(test)]
mod paginated_response_tests {
    use super::*;
    
    #[test]
    fn test_first_page() {
        let response = PaginatedResponse::new(
            vec!["item1", "item2"],
            1,
            20,
            50,
        );
        
        assert_eq!(response.pagination.page, 1);
        assert_eq!(response.pagination.total_pages, 3);
        assert!(response.pagination.has_next);
        assert!(!response.pagination.has_previous);
    }
    
    #[test]
    fn test_middle_page() {
        let response = PaginatedResponse::new(
            vec!["item1", "item2"],
            2,
            20,
            50,
        );
        
        assert!(response.pagination.has_next);
        assert!(response.pagination.has_previous);
    }
    
    #[test]
    fn test_last_page() {
        let response = PaginatedResponse::new(
            vec!["item1", "item2"],
            3,
            20,
            50,
        );
        
        assert!(!response.pagination.has_next);
        assert!(response.pagination.has_previous);
    }
    
    #[test]
    fn test_single_page() {
        let response = PaginatedResponse::new(
            vec!["item1", "item2"],
            1,
            20,
            10,
        );
        
        assert_eq!(response.pagination.total_pages, 1);
        assert!(!response.pagination.has_next);
        assert!(!response.pagination.has_previous);
    }
}
