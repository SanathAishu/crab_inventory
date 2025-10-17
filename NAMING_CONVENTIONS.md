# Naming Conventions

## File Naming Standards

### Repository Implementations

**Pattern**: `{entity}_repository_impl.rs`

**Examples**:
- `category_repository_impl.rs` - Category repository implementation
- `product_repository_impl.rs` - Product repository implementation (future)
- `supplier_repository_impl.rs` - Supplier repository implementation (future)

**Rationale**: 
- Clear and concise
- Indicates it's an implementation of the repository trait
- Avoids redundant prefixes like "postgres_" (implementation details should be transparent)
- Aligns with common Rust naming patterns

### Repository Traits

**Pattern**: `{entity}_repository.rs`

**Examples**:
- `category_repository.rs` - Category repository trait
- `product_repository.rs` - Product repository trait (future)

**Location**: `src/repositories/traits/`

### Service Files

**Pattern**: `{entity}_service.rs`

**Examples**:
- `category_service.rs` - Category business logic service
- `product_service.rs` - Product business logic service (future)

**Location**: `src/services/`

### Entity Files

**Pattern**: `{entity}.rs`

**Examples**:
- `category.rs` - Category entity
- `product.rs` - Product entity (future)

**Location**: `src/entities/`

### Handler Files

**Pattern**: `{entity}_handlers.rs` or `{feature}_handlers.rs`

**Examples**:
- `category_handlers.rs` - HTTP handlers for category endpoints (future)
- `health_handlers.rs` - Health check endpoints
- `auth_handlers.rs` - Authentication endpoints (future)

**Location**: `src/handlers/`

### DTO Files

**Pattern**: `{entity}_dtos.rs`

**Examples**:
- `category_dtos.rs` - Request/response DTOs for categories (future)
- `product_dtos.rs` - Request/response DTOs for products (future)

**Location**: `src/dtos/`

## Directory Structure

```
src/
├── entities/              # Domain entities
│   ├── mod.rs
│   └── category.rs
│
├── repositories/
│   ├── mod.rs
│   ├── traits/           # Repository interfaces
│   │   ├── mod.rs
│   │   └── category_repository.rs
│   │
│   └── implementations/  # Concrete implementations
│       ├── mod.rs
│       └── category/
│           ├── mod.rs
│           └── category_repository_impl.rs  ✅ Renamed
│
├── services/             # Business logic layer
│   ├── mod.rs
│   └── category_service.rs
│
├── handlers/             # HTTP request handlers
│   ├── mod.rs
│   └── health.rs
│
├── dtos/                 # Data Transfer Objects (future)
│   └── mod.rs
│
├── errors/               # Error types
│   ├── mod.rs
│   └── domain_errors.rs
│
├── models.rs             # Shared models/types
├── db.rs                 # Database utilities
└── main.rs               # Application entry point
```

## Struct/Type Naming

### Repository Implementations

**Pattern**: `Postgres{Entity}Repository`

**Examples**:
- `PostgresCategoryRepository` - PostgreSQL implementation
- `MockCategoryRepository` - Mock for testing (future)
- `RedisCategoryRepository` - Redis cache implementation (future)

**Rationale**: 
- Indicates the storage technology used
- Distinguishes between different implementations
- Follows Rust community patterns

### Traits

**Pattern**: `{Entity}Repository`

**Examples**:
- `CategoryRepository` - Repository trait for categories
- `ProductRepository` - Repository trait for products (future)

### Services

**Pattern**: `{Entity}Service`

**Examples**:
- `CategoryService` - Business logic for categories
- `ProductService` - Business logic for products (future)

### DTOs

**Pattern**: 
- `Create{Entity}Request` - For create operations
- `Update{Entity}Request` - For update operations
- `{Entity}Response` - For API responses

**Examples**:
- `CreateCategoryRequest`
- `UpdateCategoryRequest`
- `CategoryResponse`

## Consistency Checklist

When adding new entities:

- [ ] Entity file: `src/entities/{entity}.rs`
- [ ] Repository trait: `src/repositories/traits/{entity}_repository.rs`
- [ ] Repository impl: `src/repositories/implementations/{entity}/{entity}_repository_impl.rs`
- [ ] Service: `src/services/{entity}_service.rs`
- [ ] Handlers: `src/handlers/{entity}_handlers.rs`
- [ ] DTOs: `src/dtos/{entity}_dtos.rs`

---

**Last Updated**: October 17, 2025
**Status**: ✅ Applied to Category entity
