//! Database setup, connection pooling, and schema creation.

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::str::FromStr;

/// Create a SQLite connection pool from the given database URL.
///
/// The URL is expected in SQLx format, e.g. `sqlite:calculator.db?mode=rwc`.
pub async fn create_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
}

/// Run schema initialization: create the `calculations` table if it does not exist.
///
/// This matches the Python SQLModel `Calculation` table structure.
pub async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS calculations (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            operation   TEXT    NOT NULL,
            a           REAL    NOT NULL,
            b           REAL    NOT NULL,
            result      REAL    NOT NULL,
            created_at  TEXT    NOT NULL DEFAULT (datetime('now'))
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
