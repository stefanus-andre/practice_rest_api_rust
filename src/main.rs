mod db;
mod routes;
mod services;
mod models;

use axum::Router;
use routes::{auth::auth_routes, user::user_routes};
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let pool = db::get_db_pool().await;

    let app = Router::new()
        .merge(auth_routes())
        .merge(user_routes())
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = TcpListener::bind(addr).await.unwrap();

    println!("🚀 Server running at http://{}", addr);
    
    axum::serve(listener, app)
        .await
        .unwrap();
}
