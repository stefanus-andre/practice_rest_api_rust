use axum::{routing::post, Router, extract::State, Json, http::StatusCode};
use sqlx::mysql::MySqlPool;
use bcrypt::{hash, verify, DEFAULT_COST};
use uuid::Uuid;

use crate::models::user::{CreateUser, User, LoginPayload};
use crate::services::jwt::create_jwt;

pub fn auth_routes() -> Router<MySqlPool> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
}

async fn register (State(pool): State<MySqlPool>, Json(payload): Json<CreateUser>) -> Result<Json<serde_json::Value>, (StatusCode,String)> {
    let id = Uuid::new_v4().to_string();
    let hashed = hash(&payload.password, DEFAULT_COST).unwrap();

    sqlx::query("INSERT INTO users (id, name, email, password) VALUES (?,?,?,?)")
        .bind(&id)
    .bind(&payload.name)
    .bind(&payload.email)
        .bind(&hashed)
    .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "id": id,
        "name": payload.name,
        "email": payload.email,
    })))
}

async fn login(State(pool): State<MySqlPool>, Json(payload): Json<LoginPayload>) -> Result<Json<serde_json::Value>, (StatusCode,String)> {
    let row = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(&payload.email)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user = match row {
        Some(u) => u,
        None => return Err((StatusCode::UNAUTHORIZED,"Invalid Credentials".into())),
    };

    if !verify(&payload.password, &user.password).unwrap() {
        return Err((StatusCode::UNAUTHORIZED,"Invalid Credentials".into()));
    }

    let token = create_jwt(&user.id);
    Ok(Json(serde_json::json!({
        "access_token": token,
        "token_type": "Bearer",
        "user":
        {
            "id": user.id,
            "name" :  user.name,
            "email" : user.email,
        }
    })))
}
