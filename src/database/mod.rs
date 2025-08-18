use async_once::AsyncOnce;
use lazy_static::lazy_static;
use sqlx::postgres::PgPoolOptions;
use std::env;

lazy_static! {
    pub static ref DATABASE_POOL: AsyncOnce<sqlx::PgPool> = AsyncOnce::new(async {
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL is not set in .env file or in the environment");
        let database_pool_size = env::var("DATABASE_CONNECTIONS")
            .expect("DATABASE_CONNECTIONS is not set in .env file or in the environment");

        PgPoolOptions::new()
            .max_connections(database_pool_size.parse::<u32>().unwrap_or(5))
            .connect(&database_url)
            .await
            .expect("ERROR CREATING DATABASE CONNECTION: ")
    });
}
