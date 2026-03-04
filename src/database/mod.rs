use sqlx::{PgPool, Row};

pub async fn establish_connection(database_url: &str) -> PgPool {
    PgPool::connect(database_url)
        .await
        .expect("Failed to connect to database")
}