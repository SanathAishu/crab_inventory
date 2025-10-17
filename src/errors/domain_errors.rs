use thiserror::Error;

/// Domain-specific errors for repository operations
#[derive(Error, Debug)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Duplicate entry: {0}")]
    DuplicateEntry(String),

    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),
}

/// Convert sqlx errors to repository errors
impl From<sqlx::Error> for RepositoryError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => {
                RepositoryError::NotFound("Record not found".to_string())
            }
            sqlx::Error::Database(db_err) => {
                // Check for unique constraint violations
                if let Some(code) = db_err.code() {
                    if code == "23505" {
                        // PostgreSQL unique violation
                        return RepositoryError::DuplicateEntry(
                            db_err.message().to_string()
                        );
                    }
                    if code == "23503" {
                        // Foreign key violation
                        return RepositoryError::ConstraintViolation(
                            db_err.message().to_string()
                        );
                    }
                }
                RepositoryError::DatabaseError(db_err.message().to_string())
            }
            sqlx::Error::PoolTimedOut => {
                RepositoryError::ConnectionError("Connection pool timeout".to_string())
            }
            _ => RepositoryError::DatabaseError(err.to_string()),
        }
    }
}

/// Business logic errors
#[derive(Error, Debug)]
pub enum ServiceError {
    #[error("Validation error: {0}")]
    ValidationError(String),

    /// Entity not found error
    /// Currently handled via Option<T> returns, but kept for future explicit error handling
    #[allow(dead_code)]
    #[error("Entity not found: {0}")]
    NotFound(String),

    /// Duplicate entry error
    /// Will be used when unique constraint violations are explicitly handled
    #[allow(dead_code)]
    #[error("Duplicate entry: {0}")]
    DuplicateEntry(String),

    /// Business rule violation error
    /// Reserved for complex business rules beyond simple validation
    #[allow(dead_code)]
    #[error("Business rule violation: {0}")]
    BusinessRuleViolation(String),

    #[error("Repository error: {0}")]
    Repository(String),
}

/// Convert RepositoryError to ServiceError for service layer error handling
impl From<RepositoryError> for ServiceError {
    fn from(err: RepositoryError) -> Self {
        ServiceError::Repository(err.to_string())
    }
}

pub type RepositoryResult<T> = Result<T, RepositoryError>;
pub type ServiceResult<T> = Result<T, ServiceError>;
