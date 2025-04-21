use sqlx::postgres::{PgPool, PgPoolOptions};

pub async fn init_db(db_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    // Create a connection pool with SQLx
    let pool = PgPoolOptions::new()
        .max_connections(max_connections) // Adjust based on your needs
        .connect(db_url)
        .await?;

    // Run migrations if needed (optional)
    // sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
