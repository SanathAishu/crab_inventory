# Data Transfer Objects (DTOs)

## Overview

DTOs are separate from domain entities to decouple the API contract from the internal data model. This separation provides:

- **API Stability**: Change database schema without breaking API
- **Validation**: Request-specific validation rules
- **Security**: Control exactly what data is exposed
- **Versioning**: Support multiple API versions
- **Documentation**: Clear OpenAPI/Swagger schemas

## Directory Structure

```
src/dtos/
├── mod.rs                                  # Root DTO module
└── category/                               # Category DTOs
    ├── mod.rs                              # Category DTO exports
    ├── create_category_request.rs          # Create request DTO
    ├── update_category_request.rs          # Update request DTO
    ├── category_response.rs                # Response DTO
    ├── list_categories_query.rs            # Query parameters
    └── paginated_response.rs               # Pagination wrapper
```

## Category DTOs

### 1. CreateCategoryRequest

**Purpose**: Request body for creating a new category

**Fields**:
- `name: String` - Category name (1-100 chars, trimmed)
- `description: Option<String>` - Optional description

**Validation**:
- Name cannot be empty or whitespace-only
- Name length: 1-100 characters
- Automatic trimming of whitespace

**Example**:
```json
{
  "name": "Electronics",
  "description": "Electronic devices and accessories"
}
```

**Usage**:
```rust
let request = CreateCategoryRequest {
    name: "Electronics".to_string(),
    description: Some("Electronic devices".to_string()),
};

// Validate before processing
request.validate()?;
```

**Tests Included**:
- ✅ Valid request
- ✅ Empty name rejection
- ✅ Name too long rejection

---

### 2. UpdateCategoryRequest

**Purpose**: Request body for updating an existing category

**Fields**:
- `name: String` - Updated category name (1-100 chars)
- `description: Option<String>` - Updated description (can be null)

**Validation**:
- Same rules as CreateCategoryRequest
- Setting `description` to `null` removes it

**Example**:
```json
{
  "name": "Consumer Electronics",
  "description": "Updated description"
}
```

**Remove Description Example**:
```json
{
  "name": "Electronics",
  "description": null
}
```

**Tests Included**:
- ✅ Valid update
- ✅ Remove description
- ✅ Empty name rejection

---

### 3. CategoryResponse

**Purpose**: Response DTO for category data (single or list item)

**Fields**:
- `id: Uuid` - Unique identifier
- `name: String` - Category name
- `description: Option<String>` - Category description
- `created_at: DateTime<Utc>` - Creation timestamp
- `updated_at: DateTime<Utc>` - Last update timestamp

**Conversions**:
- `From<Category>` - Convert entity to response
- `from_entity()` - Convenience method
- `from_entities()` - Convert Vec<Category> to Vec<CategoryResponse>

**Example**:
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "Electronics",
  "description": "Electronic devices and accessories",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-20T14:45:00Z"
}
```

**Usage**:
```rust
// Single entity
let response = CategoryResponse::from(category);

// Multiple entities
let responses = CategoryResponse::from_entities(categories);
```

**Tests Included**:
- ✅ Entity to response conversion
- ✅ Batch conversion (Vec<Category> → Vec<CategoryResponse>)

---

### 4. ListCategoriesQuery

**Purpose**: Query parameters for listing/filtering categories

**Fields**:
- `page: u32` - Page number (default: 1, min: 1)
- `page_size: u32` - Items per page (default: 20, max: 100)
- `name_contains: Option<String>` - Filter by name (case-insensitive)
- `sort_by: String` - Sort field (default: "name")
- `sort_order: String` - Sort direction (default: "asc")

**Valid Sort Fields**:
- `name` - Sort by category name
- `created_at` - Sort by creation date
- `updated_at` - Sort by last update date

**Valid Sort Orders**:
- `asc` - Ascending order
- `desc` - Descending order

**Example Query String**:
```
GET /api/categories?page=2&page_size=10&name_contains=elec&sort_by=created_at&sort_order=desc
```

**Validation**:
- Page number normalized to minimum 1
- Page size capped at 100
- Invalid sort fields rejected
- Sort order normalized to lowercase

**Helper Methods**:
```rust
query.offset()  // Calculate database offset: (page - 1) * page_size
query.limit()   // Returns page_size for database LIMIT clause
```

**Usage**:
```rust
let mut query = ListCategoriesQuery {
    page: 2,
    page_size: 50,
    name_contains: Some("electronic".to_string()),
    sort_by: "name".to_string(),
    sort_order: "asc".to_string(),
};

query.validate()?;

let offset = query.offset(); // 50
let limit = query.limit();   // 50
```

**Tests Included**:
- ✅ Default values
- ✅ Offset calculation
- ✅ Page size cap enforcement
- ✅ Invalid sort field rejection
- ✅ Invalid sort order rejection

---

### 5. PaginatedResponse<T>

**Purpose**: Generic wrapper for paginated list responses

**Fields**:
- `data: Vec<T>` - The actual data items
- `pagination: PaginationMetadata` - Pagination metadata

**PaginationMetadata Fields**:
- `page: u32` - Current page number
- `page_size: u32` - Items per page
- `total_items: u64` - Total items across all pages
- `total_pages: u32` - Total number of pages
- `has_next: bool` - Whether there's a next page
- `has_previous: bool` - Whether there's a previous page

**Example**:
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "Electronics",
      "description": "Electronic devices",
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-20T14:45:00Z"
    }
  ],
  "pagination": {
    "page": 2,
    "page_size": 20,
    "total_items": 150,
    "total_pages": 8,
    "has_next": true,
    "has_previous": true
  }
}
```

**Usage**:
```rust
let response = PaginatedResponse::new(
    category_responses,  // Vec<CategoryResponse>
    query.page,          // Current page
    query.page_size,     // Page size
    total_count,         // Total items from DB
);
```

**Tests Included**:
- ✅ First page metadata
- ✅ Middle page metadata
- ✅ Last page metadata
- ✅ Single page metadata

---

## Design Principles

### 1. Separation of Concerns
- **Entities**: Database representation (internal)
- **DTOs**: API representation (external)
- **Services**: Use entities internally
- **Handlers**: Use DTOs for requests/responses

### 2. Validation Strategy
- **Request DTOs**: Validate incoming data
- **Service Layer**: Business rule validation
- **Repository Layer**: Database constraint validation

### 3. Conversion Pattern
```
HTTP Request → Request DTO → Service (uses Entity) → Response DTO → HTTP Response
```

### 4. OpenAPI Integration
- All DTOs derive `ToSchema` for automatic Swagger docs
- Example values provided via `#[schema(example = "...")]`
- Clear field descriptions in doc comments

## Testing Strategy

Each DTO includes comprehensive unit tests:

1. **Happy Path**: Valid data passes validation
2. **Edge Cases**: Boundary conditions (empty, max length, etc.)
3. **Error Cases**: Invalid data rejected with clear errors
4. **Conversions**: Entity ↔ DTO conversions work correctly

**Run Tests**:
```bash
cargo test dtos
```

**Test Coverage**: ✅ 17 tests passing

## Usage in Handlers (Future)

```rust
// POST /api/categories
async fn create_category(
    State(service): State<Arc<CategoryService>>,
    Json(request): Json<CreateCategoryRequest>,
) -> Result<Json<CategoryResponse>, ApiError> {
    // Validate request
    request.validate()
        .map_err(|e| ApiError::InvalidRequest(e))?;
    
    // Call service (uses entity internally)
    let category = service
        .create_category(request.name, request.description)
        .await?;
    
    // Convert entity to response DTO
    let response = CategoryResponse::from(category);
    
    Ok(Json(response))
}

// GET /api/categories
async fn list_categories(
    State(service): State<Arc<CategoryService>>,
    Query(mut query): Query<ListCategoriesQuery>,
) -> Result<Json<PaginatedResponse<CategoryResponse>>, ApiError> {
    // Validate and normalize query params
    query.validate()
        .map_err(|e| ApiError::InvalidRequest(e))?;
    
    // Get data from service
    let categories = service.list_categories().await?;
    let total = service.count_categories().await?;
    
    // Convert to response DTOs
    let responses = CategoryResponse::from_entities(categories);
    
    // Wrap in pagination
    let response = PaginatedResponse::new(
        responses,
        query.page,
        query.page_size,
        total,
    );
    
    Ok(Json(response))
}
```

## Benefits Recap

✅ **Type Safety**: Compile-time guarantees for API contracts  
✅ **Validation**: Request validation before hitting business logic  
✅ **Documentation**: Auto-generated OpenAPI specs  
✅ **Flexibility**: API can evolve independently from database  
✅ **Testing**: Comprehensive unit tests for all DTOs  
✅ **Security**: Control exactly what fields are exposed  
✅ **Pagination**: Built-in support for large datasets  

---

**Status**: ✅ Complete and tested  
**Test Results**: 17/17 passing  
**Next Steps**: Create HTTP handlers to use these DTOs
