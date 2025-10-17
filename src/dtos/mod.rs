// Data Transfer Objects (DTOs)
// 
// DTOs are separate from entities to:
// - Decouple API contracts from database schemas
// - Add validation rules specific to API endpoints
// - Control what data is exposed in requests/responses
// - Allow API versioning without changing entities

pub mod category;

// Re-export for convenience
