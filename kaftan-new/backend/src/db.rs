use dotenvy::dotenv;
use sqlx::{Pool, Postgres};
use std::env;

pub async fn connect_db() -> Pool<Postgres> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(
            env::var("MAX_CONNECTIONS")
                .unwrap_or("5".to_string())
                .parse()
                .expect("MAX_CONNECTIONS must be a number"),
        )
        .connect(&database_url)
        .await
        .expect("Failed to connect to the database")
}
