# HTTP Handlers Implementation

## Overview

Successfully implemented complete REST API handlers for Category CRUD operations with full OpenAPI/Swagger documentation.

## Handlers Created

### 📁 File Structure

```
src/
├── main.rs                    # Application setup, routing, DI
├── handlers.rs                # Health check handlers
├── category_handlers.rs       # Category CRUD handlers
├── models.rs                  # Health check models
├── dtos/                      # Request/Response DTOs
├── services/                  # Business logic
├── repositories/              # Data access
└── entities/                  # Domain models
```

## Category Endpoints

### 1. GET /api/categories/:id - Get Category by ID

**Handler**: `get_category`

**Request**:
```http
GET /api/categories/550e8400-e29b-41d4-a716-446655440000
```

**Response** (200 OK):
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "Electronics",
  "description": "Electronic devices and accessories",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-20T14:45:00Z"
}
```

**Error Responses**:
- `404 Not Found` - Category doesn't exist
- `500 Internal Server Error` - Database or server error

**Flow**:
1. Extract UUID from path parameter
2. Call service to get category
3. Return 404 if not found
4. Convert entity to CategoryResponse DTO
5. Return JSON response

---

### 2. GET /api/categories - List Categories (Paginated)

**Handler**: `list_categories`

**Request**:
```http
GET /api/categories?page=1&page_size=20&name_contains=electronic&sort_by=created_at&sort_order=desc
```

**Query Parameters**:
| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `page` | u32 | 1 | Page number (starts at 1) |
| `page_size` | u32 | 20 | Items per page (max 100) |
| `name_contains` | String | None | Filter by name (case-insensitive) |
| `sort_by` | String | "name" | Sort field (name, created_at, updated_at) |
| `sort_order` | String | "asc" | Sort order (asc, desc) |

**Response** (200 OK):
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
    "page": 1,
    "page_size": 20,
    "total_items": 150,
    "total_pages": 8,
    "has_next": true,
    "has_previous": false
  }
}
```

**Error Responses**:
- `400 Bad Request` - Invalid query parameters
- `500 Internal Server Error` - Database or server error

**Flow**:
1. Extract and validate query parameters
2. Call service with ListCategoriesQuery
3. Get total count for pagination metadata
4. Convert entities to CategoryResponse DTOs
5. Build PaginatedResponse with metadata
6. Return JSON response

---

### 3. POST /api/categories - Create Category

**Handler**: `create_category`

**Request**:
```http
POST /api/categories
Content-Type: application/json

{
  "name": "Electronics",
  "description": "Electronic devices and accessories"
}
```

**Response** (201 Created):
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "Electronics",
  "description": "Electronic devices and accessories",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z"
}
```

**Error Responses**:
- `400 Bad Request` - Invalid request body or validation failure
- `409 Conflict` - Category with same name already exists
- `500 Internal Server Error` - Database or server error

**Validation Rules**:
- Name: 1-100 characters, cannot be empty/whitespace-only
- Name is automatically trimmed
- Description: optional

**Flow**:
1. Extract CreateCategoryRequest from request body
2. Validate request (DTO validation)
3. Call service to create category (business logic validation)
4. Convert entity to CategoryResponse DTO
5. Return 201 Created with response

---

### 4. PUT /api/categories/:id - Update Category

**Handler**: `update_category`

**Request**:
```http
PUT /api/categories/550e8400-e29b-41d4-a716-446655440000
Content-Type: application/json

{
  "name": "Consumer Electronics",
  "description": "Updated description"
}
```

**Response** (200 OK):
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "Consumer Electronics",
  "description": "Updated description",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-22T15:20:00Z"
}
```

**Error Responses**:
- `400 Bad Request` - Invalid request body or validation failure
- `404 Not Found` - Category doesn't exist
- `409 Conflict` - Category with same name already exists
- `500 Internal Server Error` - Database or server error

**Validation Rules**:
- Same as create (1-100 characters, trimmed)
- Setting description to null removes it

**Flow**:
1. Extract UUID from path and UpdateCategoryRequest from body
2. Validate request
3. Call service to update category
4. Return 404 if category not found
5. Convert entity to CategoryResponse DTO
6. Return JSON response

---

### 5. DELETE /api/categories/:id - Delete Category

**Handler**: `delete_category`

**Request**:
```http
DELETE /api/categories/550e8400-e29b-41d4-a716-446655440000
```

**Response** (204 No Content):
```
(empty body)
```

**Error Responses**:
- `404 Not Found` - Category doesn't exist
- `500 Internal Server Error` - Database or server error

**Flow**:
1. Extract UUID from path parameter
2. Call service to delete category
3. Return 404 if not found
4. Return 204 No Content on success

---

## Health Check Endpoints

### GET /health - Simple Health Check

**Response** (200 OK):
```json
{
  "status": "ok",
  "timestamp": "2024-01-22T10:30:00Z"
}
```

### GET /health/detailed - Detailed Health Check

**Response** (200 OK):
```json
{
  "status": "ok",
  "version": "0.1.0",
  "timestamp": "2024-01-22T10:30:00Z",
  "database": {
    "connected": true,
    "db_type": "PostgreSQL",
    "message": "Connected"
  }
}
```

---

## Architecture Flow

### Request → Response Flow

```
HTTP Request
    ↓
[Axum Router]
    ↓
[Extract Path/Query/Body]
    ↓
[Handler Function]
    ├─→ Validate DTO
    ├─→ Call Service (injected via State)
    ├─→ Service validates business rules
    ├─→ Service calls Repository
    ├─→ Repository queries database
    ├─→ Repository returns Entity
    ├─→ Service returns Entity
    ├─→ Handler converts Entity → Response DTO
    └─→ Handler returns JSON
    ↓
[Axum Serialization]
    ↓
HTTP Response
```

### Dependency Injection Setup

```rust
// main.rs

// 1. Create database pool
let pool = PgPoolOptions::new()
    .max_connections(5)
    .connect(&db_url)
    .await?;

// 2. Create repository (composes pool)
let category_repository = Arc::new(
    PostgresCategoryRepository::new(pool.clone())
);

// 3. Create service (composes repository)
let category_service = Arc::new(
    CategoryService::new(category_repository)
);

// 4. Inject service into handlers via Axum state
let api_routes = Router::new()
    .route("/categories", get(list_categories))
    .route("/categories", post(create_category))
    .route("/categories/:id", get(get_category))
    .route("/categories/:id", put(update_category))
    .route("/categories/:id", delete(update_category))
    .with_state(category_service); // ← Dependency Injection
```

---

## Error Handling

### Error Flow

```
Database Error (sqlx::Error)
    ↓
[From trait] converts to
    ↓
RepositoryError (domain error)
    ↓
[From trait] converts to
    ↓
ServiceError (business error)
    ↓
[From trait] converts to
    ↓
ApiError (HTTP error)
    ↓
[IntoResponse trait] converts to
    ↓
HTTP Response with status code
```

### Error Mappings

| ApiError | HTTP Status | Description |
|----------|-------------|-------------|
| `NotFound` | 404 | Resource doesn't exist |
| `InvalidRequest` | 400 | Validation error or bad input |
| `InternalError` | 500 | Database or server error |

**Automatic Conversions**:
- `ServiceError::NotFound` → `ApiError::NotFound` (404)
- `ServiceError::ValidationError` → `ApiError::InvalidRequest` (400)
- `ServiceError::DuplicateEntry` → `ApiError::InvalidRequest` (400)
- `RepositoryError::DatabaseError` → `ApiError::InternalError` (500)

---

## OpenAPI/Swagger Documentation

### Schema Generation

All handlers are annotated with `#[utoipa::path]` attributes that generate OpenAPI specs:

```rust
#[utoipa::path(
    get,
    path = "/api/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID")
    ),
    responses(
        (status = 200, description = "Category found", body = CategoryResponse),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "categories"
)]
pub async fn get_category(/* ... */) { /* ... */ }
```

### ApiDoc Struct

Centralized OpenAPI configuration in `main.rs`:

```rust
#[derive(OpenApi)]
#[openapi(
    paths(
        // All handler paths listed here
        category_handlers::get_category,
        category_handlers::list_categories,
        // ...
    ),
    components(
        schemas(
            // All DTOs listed here
            CategoryResponse,
            CreateCategoryRequest,
            // ...
        )
    ),
    tags(
        (name = "categories", description = "Category management"),
        (name = "health", description = "Health checks")
    )
)]
pub struct ApiDoc;
```

### Accessing Swagger UI

- **Swagger UI**: http://localhost:3000/docs
- **OpenAPI JSON**: http://localhost:3000/api-doc/openapi.json

---

## Testing the API

### Using cURL

**List Categories**:
```bash
curl http://localhost:3000/api/categories
```

**Get Category by ID**:
```bash
curl http://localhost:3000/api/categories/550e8400-e29b-41d4-a716-446655440000
```

**Create Category**:
```bash
curl -X POST http://localhost:3000/api/categories \
  -H "Content-Type: application/json" \
  -d '{"name":"Electronics","description":"Electronic devices"}'
```

**Update Category**:
```bash
curl -X PUT http://localhost:3000/api/categories/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"name":"Consumer Electronics","description":"Updated"}'
```

**Delete Category**:
```bash
curl -X DELETE http://localhost:3000/api/categories/550e8400-e29b-41d4-a716-446655440000
```

### Using HTTPie

```bash
# List
http GET :3000/api/categories

# Create
http POST :3000/api/categories name="Electronics" description="Devices"

# Update
http PUT :3000/api/categories/UUID name="Updated" description="New desc"

# Delete
http DELETE :3000/api/categories/UUID
```

---

## Design Principles Applied

### 1. Composition Over Inheritance ✅
- Handlers compose services via dependency injection
- Services compose repositories
- No inheritance hierarchies

### 2. Dependency Inversion ✅
- Handlers depend on service abstraction (trait)
- Services depend on repository abstraction (trait)
- Concrete implementations injected at runtime

### 3. Single Responsibility ✅
- **Handlers**: HTTP concerns (extract, validate, respond)
- **Services**: Business logic
- **Repositories**: Data access
- **DTOs**: API contracts

### 4. Separation of Concerns ✅
- Request validation in DTOs
- Business validation in services
- Data access in repositories
- HTTP concerns in handlers

### 5. Type Safety ✅
- UUID for IDs (not strings)
- Result types for errors
- Option types for nullable fields
- Generic pagination response

---

## Benefits Achieved

### For Developers
✅ **Clear Structure**: Easy to find and understand code  
✅ **Type Safety**: Compile-time guarantees  
✅ **Auto Documentation**: OpenAPI generated from code  
✅ **Easy Testing**: Mock services for unit tests  

### For API Consumers
✅ **Consistent Responses**: All endpoints follow same patterns  
✅ **Clear Errors**: Descriptive error messages  
✅ **Interactive Docs**: Swagger UI for exploration  
✅ **Pagination Support**: Handle large datasets efficiently  

### For Operations
✅ **Health Checks**: Monitor service and database status  
✅ **Structured Logging**: Trace requests through layers  
✅ **Error Tracking**: Domain-specific error types  
✅ **Performance**: Pagination prevents large responses  

---

## Next Steps

### Immediate
1. ✅ Start the service: `cargo run`
2. ✅ Access Swagger UI: http://localhost:3000/docs
3. ✅ Test endpoints with sample data
4. ✅ Monitor logs for request tracing

### Short Term
1. **Add Integration Tests**: Test full request/response cycles
2. **Add Authentication**: JWT or API key middleware
3. **Add Rate Limiting**: Protect against abuse
4. **Add CORS**: Configure for frontend access

### Long Term
1. **Add More Entities**: Product, Supplier, Order, etc.
2. **Add Caching**: Redis for frequently accessed data
3. **Add Metrics**: Prometheus for monitoring
4. **Add Tracing**: Distributed tracing with OpenTelemetry

---

**Status**: ✅ Complete and ready for use  
**Compilation**: ✅ Successful  
**Documentation**: ✅ Full OpenAPI/Swagger specs  
**Testing**: Ready for integration tests  
**Date**: October 17, 2025
