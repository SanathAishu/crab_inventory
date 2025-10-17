# Composition Over Inheritance

## Core Principle

**"Favor composition over inheritance"** is a fundamental design principle that promotes building complex functionality by combining simple, focused components rather than creating deep inheritance hierarchies.

## Why Composition Over Inheritance?

### Problems with Inheritance

1. **Tight Coupling**: Child classes are tightly coupled to parent implementation details
2. **Fragile Base Class**: Changes to parent class can break child classes
3. **Limited Flexibility**: Can only inherit from one class (in most languages)
4. **Forced Relationships**: Inheritance implies "is-a" relationship, which isn't always appropriate
5. **Violation of Encapsulation**: Child classes often need to know parent implementation details

### Benefits of Composition

1. **Loose Coupling**: Components are independent and replaceable
2. **Flexibility**: Can compose behaviors at runtime
3. **Reusability**: Components can be reused in different contexts
4. **Testability**: Easier to mock and test individual components
5. **Clear Contracts**: Interactions through well-defined interfaces

## Rust's Approach

Rust **enforces composition over inheritance** by design:

- ✅ No class-based inheritance
- ✅ Trait-based polymorphism (interface-like)
- ✅ Struct composition (embedding)
- ✅ Trait objects for runtime polymorphism
- ✅ Generic constraints for compile-time polymorphism

## How We Apply This Principle

### 1. Trait-Based Design (Interface Segregation)

**Instead of inheritance hierarchies, we use traits (interfaces)**:

```rust
// ❌ BAD: Inheritance-based design (not possible in Rust)
// class BaseRepository {
//     fn find_by_id() { ... }
//     fn find_all() { ... }
// }
// 
// class CategoryRepository extends BaseRepository {
//     fn find_by_name() { ... }
// }

// ✅ GOOD: Trait-based design
pub trait CategoryRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Category>>;
    async fn find_all(&self, params: &CategoryQueryParams) -> RepositoryResult<Vec<Category>>;
    async fn count(&self, name_contains: Option<&str>) -> RepositoryResult<u64>;
    async fn create(&self, name: &str, description: Option<&str>) -> RepositoryResult<Category>;
    async fn update(&self, id: Uuid, name: &str, description: Option<&str>) -> RepositoryResult<Option<Category>>;
    async fn delete(&self, id: Uuid) -> RepositoryResult<bool>;
}
```

**Benefits**:
- Multiple implementations (PostgreSQL, MySQL, Mock)
- Testable with mock implementations
- No shared state between implementations
- Clear contract via trait definition

### 2. Dependency Injection (Composition)

**Services compose repositories via dependency injection**:

```rust
// ✅ GOOD: Composition via dependency injection
pub struct CategoryService {
    repository: Arc<dyn CategoryRepository>, // Composed, not inherited
}

impl CategoryService {
    pub fn new(repository: Arc<dyn CategoryRepository>) -> Self {
        Self { repository }
    }
}
```

**Benefits**:
- Service can work with ANY repository implementation
- Easy to swap implementations (testing, different databases)
- Clear dependency: service USES repository, not IS-A repository
- Follows Dependency Inversion Principle

### 3. Struct Composition (Embedding)

**Build complex types by embedding simpler ones**:

```rust
// ✅ GOOD: Composition of data structures
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,              // Composed
    pub pagination: PaginationMetadata, // Composed
}

pub struct PaginationMetadata {
    pub page: u32,
    pub page_size: u32,
    pub total_items: u64,
    pub total_pages: u32,
    pub has_next: bool,
    pub has_previous: bool,
}
```

**Benefits**:
- Clear structure and ownership
- Each component is independently testable
- Easy to reuse PaginationMetadata in different contexts
- No hidden dependencies

### 4. Multiple Trait Implementation

**Types can implement multiple traits (like multiple interfaces)**:

```rust
// ✅ GOOD: Multiple trait implementations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CategoryResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Category> for CategoryResponse {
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
```

**Benefits**:
- Type can have multiple behaviors (Serialize, Deserialize, ToSchema, From)
- Each trait adds specific capability
- No single inheritance hierarchy
- Composable behaviors

### 5. Generic Composition

**Use generics to compose behaviors**:

```rust
// ✅ GOOD: Generic composition
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMetadata,
}

// Works with ANY type T
impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, page: u32, page_size: u32, total_items: u64) -> Self {
        // ...
    }
}

// Usage:
let response: PaginatedResponse<CategoryResponse> = /* ... */;
let response: PaginatedResponse<ProductResponse> = /* ... */;
```

**Benefits**:
- Single implementation works for all types
- Type-safe composition
- No runtime overhead
- Reusable across entities

## Architecture Patterns Using Composition

### Layered Architecture (Our Current Design)

```
┌─────────────────────────────────────┐
│      HTTP Handlers (Axum)           │  ← Composes Services
├─────────────────────────────────────┤
│      Service Layer                  │  ← Composes Repositories
├─────────────────────────────────────┤
│      Repository Layer (Traits)      │  ← Composes Database Pool
├─────────────────────────────────────┤
│      Database (PostgreSQL)          │
└─────────────────────────────────────┘
```

**Each layer composes the layer below it**:

1. **Handlers** compose **Services**
2. **Services** compose **Repositories**
3. **Repositories** compose **Database Pools**

No inheritance - just composition with clear interfaces (traits).

### Example: Full Stack Composition

```rust
// Database pool (lowest level)
let pool = PgPool::connect(&database_url).await?;

// Repository composes pool
let repository = Arc::new(PostgresCategoryRepository::new(pool));

// Service composes repository
let service = Arc::new(CategoryService::new(repository));

// Handler composes service
let app = Router::new()
    .route("/categories", get(list_categories))
    .route("/categories/:id", get(get_category))
    .with_state(service); // Service injected into handlers
```

**Every level is replaceable**:
- Swap PostgreSQL → MySQL: Change repository implementation
- Swap repository → Cache: Add caching layer
- Test handler → Mock service: Inject mock

## Comparing Approaches

### ❌ Inheritance Approach (Not in Rust)

```rust
// Pseudo-code (not valid Rust)
class BaseService {
    repository: Repository
    
    fn get_by_id(id) {
        self.repository.find_by_id(id)
    }
}

class CategoryService extends BaseService {
    fn create_category(name) {
        // Inherits repository from BaseService
        self.repository.create(name)
    }
}
```

**Problems**:
- CategoryService is tightly coupled to BaseService
- Can't change BaseService without affecting CategoryService
- Single inheritance limitation
- Hidden dependencies

### ✅ Composition Approach (Our Design)

```rust
pub struct CategoryService {
    repository: Arc<dyn CategoryRepository>,
}

impl CategoryService {
    pub fn new(repository: Arc<dyn CategoryRepository>) -> Self {
        Self { repository }
    }
    
    pub async fn get_category(&self, id: Uuid) -> ServiceResult<Option<Category>> {
        self.repository.find_by_id(id).await.map_err(Into::into)
    }
    
    pub async fn create_category(&self, name: String, description: Option<String>) -> ServiceResult<Category> {
        // Validation logic
        let name = name.trim();
        if name.is_empty() {
            return Err(ServiceError::ValidationError("Name cannot be empty".to_string()));
        }
        
        self.repository.create(name, description.as_deref()).await.map_err(Into::into)
    }
}
```

**Benefits**:
- CategoryService explicitly declares its dependency (repository)
- Repository is injected, not inherited
- Easy to test with mock repository
- Clear, explicit relationships

## Real-World Examples in Our Codebase

### 1. Service Composes Repository

```rust
// src/services/category_service.rs
pub struct CategoryService {
    repository: Arc<dyn CategoryRepository>, // COMPOSITION
}

impl CategoryService {
    pub fn new(repository: Arc<dyn CategoryRepository>) -> Self {
        Self { repository } // Injected dependency
    }
}
```

### 2. Repository Composes Database Pool

```rust
// src/repositories/implementations/category/category_repository_impl.rs
pub struct PostgresCategoryRepository {
    pool: PgPool, // COMPOSITION
}

impl PostgresCategoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool } // Injected dependency
    }
}
```

### 3. Response Composes Entity

```rust
// src/dtos/category/category_response.rs
impl From<Category> for CategoryResponse {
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
```

### 4. Paginated Response Composes Data + Metadata

```rust
// src/dtos/category/paginated_response.rs
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,              // COMPOSITION
    pub pagination: PaginationMetadata, // COMPOSITION
}
```

## Testing Benefits

### Easy Mocking with Composition

```rust
// Mock repository for testing
pub struct MockCategoryRepository {
    find_by_id_result: Option<Category>,
}

#[async_trait]
impl CategoryRepository for MockCategoryRepository {
    async fn find_by_id(&self, _id: Uuid) -> RepositoryResult<Option<Category>> {
        Ok(self.find_by_id_result.clone())
    }
    // ... other methods
}

// Test service with mock
#[tokio::test]
async fn test_get_category() {
    let mock_repo = Arc::new(MockCategoryRepository {
        find_by_id_result: Some(test_category()),
    });
    
    let service = CategoryService::new(mock_repo); // COMPOSITION
    
    let result = service.get_category(test_uuid()).await.unwrap();
    assert!(result.is_some());
}
```

**With inheritance, testing would require**:
- Overriding methods
- Complex mocking frameworks
- Subclassing test doubles

## Guidelines for Future Development

### ✅ DO:

1. **Use traits to define interfaces**
   ```rust
   pub trait ProductRepository: Send + Sync {
       async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Product>>;
   }
   ```

2. **Inject dependencies via constructors**
   ```rust
   pub fn new(repository: Arc<dyn ProductRepository>) -> Self
   ```

3. **Compose complex types from simple ones**
   ```rust
   pub struct ComplexService {
       category_repo: Arc<dyn CategoryRepository>,
       product_repo: Arc<dyn ProductRepository>,
       cache: Arc<Cache>,
   }
   ```

4. **Use generics for reusable components**
   ```rust
   pub struct PaginatedResponse<T> { /* ... */ }
   ```

### ❌ DON'T:

1. **Try to simulate inheritance** (it doesn't exist in Rust)
2. **Create "base" structs with shared state**
3. **Use deeply nested struct hierarchies**
4. **Share mutable state between components**

## SOLID Principles + Composition

Composition over inheritance complements SOLID principles:

| SOLID Principle | How Composition Helps |
|-----------------|----------------------|
| **Single Responsibility** | Each component has one focused responsibility |
| **Open/Closed** | Extend via new implementations, not modification |
| **Liskov Substitution** | Trait implementations are interchangeable |
| **Interface Segregation** | Traits define minimal, focused interfaces |
| **Dependency Inversion** | Depend on traits (abstractions), inject implementations |

## Summary

### Key Takeaways

1. ✅ **Rust enforces composition** - No classical inheritance exists
2. ✅ **Use traits for polymorphism** - Define interfaces, not base classes
3. ✅ **Inject dependencies** - Constructor injection via `new()`
4. ✅ **Compose complex from simple** - Build up functionality
5. ✅ **Multiple trait implementations** - Add capabilities via traits
6. ✅ **Generic composition** - Reusable, type-safe components

### Our Architecture Embodies This

```
Handlers → Services → Repositories → Database
   ↓           ↓            ↓
 Composes   Composes    Composes
 Services   Repositories  Pool
```

**Every arrow is composition, not inheritance.**

### Benefits Achieved

✅ **Flexibility**: Easy to swap implementations  
✅ **Testability**: Mock any component  
✅ **Maintainability**: Clear, explicit dependencies  
✅ **Reusability**: Components work in different contexts  
✅ **Type Safety**: Compile-time guarantees  
✅ **Loose Coupling**: Changes isolated to implementations  

---

**Philosophy**: Build complex systems by composing simple, well-defined components with clear interfaces, not by creating rigid inheritance hierarchies.

**Status**: ✅ Consistently applied throughout codebase  
**Date**: October 17, 2025
