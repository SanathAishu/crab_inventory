// Database utilities
// This module will contain database-related helper functions

pub async fn test_connection(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").fetch_one(pool).await?;
    Ok(())
}
