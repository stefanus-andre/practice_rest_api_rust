use axum::{routing::{get}, Router, extract::{State, Path}, Json, http::StatusCode};

use sqlx::mysql::MySqlPool;
use bcrypt::{hash, DEFAULT_COST};
use crate::models::user::{User, CreateUser};

pub fn user_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/users", get(list_users)) // should be GET, not POST
        .route("/users/{id}", get(get_user).put(update_user).delete(delete_user))
}

async fn list_users(State(pool): State<MySqlPool>) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let rows = sqlx::query_as::<_, User>("SELECT * FROM users").fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows.into_iter().map(|u| serde_json::json!({"id": u.id, "name": u.name, "email": u.email})).collect()))
}

async fn get_user(State(pool): State<MySqlPool>, Path(id): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id=?")
        .bind(id)
        .fetch_optional(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    match user {
        Some(u) => Ok(Json(serde_json::json!({ "id": u.id, "name": u.name, "email": u.email }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn update_user(State(pool): State<MySqlPool>, Path(id): Path<String>, Json(payload): Json<CreateUser>) -> Result<Json<serde_json::Value>, StatusCode> {
    let hashed = hash(&payload.password, DEFAULT_COST).unwrap();
    let res = sqlx::query("UPDATE users SET name=?, email=?, password=? WHERE id=?")
        .bind(&payload.name)
        .bind(&payload.email)
        .bind(&hashed)
        .bind(&id)
        .execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if res.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(serde_json::json!({ "id": id, "name": payload.name, "email": payload.email })))
}

async fn delete_user(State(pool): State<MySqlPool>, Path(id): Path<String>) -> Result<StatusCode, StatusCode> {
    let res = sqlx::query("DELETE FROM users WHERE id=?").bind(id).execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if res.rows_affected() == 0 { return Err(StatusCode::NOT_FOUND); }
    Ok(StatusCode::NO_CONTENT)
}