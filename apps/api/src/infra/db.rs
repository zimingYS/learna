use sqlx::{PgPool, postgres::PgPoolOptions};

/// Open a PostgreSQL connection pool and verify that a connection can be made.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new().connect(database_url).await
}

/// Apply the checked-in SQLx migrations to the database.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
