use sqlx::mysql::MySqlPool;

pub async fn get_db_pool() -> MySqlPool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    MySqlPool::connect(&database_url)
        .await
        .expect("Failed to connect to database")
}