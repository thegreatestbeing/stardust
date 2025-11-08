use crate::error::AppError;
use crate::jwt::JwtService;
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{post, Router},
};
use bcrypt::{hash, verify, DEFAULT_COST};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub refresh_token: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct AuthState {
    pub db: PgPool,
    pub jwt_service: JwtService,
    pub refresh_token_expiration: i64,
}

pub fn auth_routes(state: AuthState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh_token))
        .with_state(state)
}

async fn register(
    State(state): State<AuthState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    // Validate input
    if payload.username.is_empty() || payload.email.is_empty() || payload.password.is_empty() {
        return Err(AppError::Validation("All fields are required".to_string()));
    }

    if payload.password.len() < 8 {
        return Err(AppError::Validation("Password must be at least 8 characters".to_string()));
    }

    // Check if user exists
    let existing_user = sqlx::query_as::<_, (String,)>(
        "SELECT id FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    if existing_user.is_some() {
        return Err(AppError::Validation("User with this email already exists".to_string()));
    }

    // Hash password
    let hashed_password = hash(&payload.password, DEFAULT_COST)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Password hashing error: {}", e)))?;

    // Create user
    let user_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, $4)",
    )
    .bind(&user_id)
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&hashed_password)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    // Generate tokens
    let token = state
        .jwt_service
        .generate_token(&user_id, &payload.email)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Token generation error: {}", e)))?;

    let refresh_token = state
        .jwt_service
        .generate_refresh_token(&user_id, &payload.email, state.refresh_token_expiration)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Refresh token generation error: {}", e)))?;

    Ok(Json(AuthResponse {
        token,
        refresh_token,
        user: UserResponse {
            id: user_id,
            username: payload.username,
            email: payload.email,
        },
    }))
}

async fn login(
    State(state): State<AuthState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    // Find user
    let user = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, email, password_hash FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    let (user_id, email, password_hash) = user
        .ok_or_else(|| AppError::Auth("Invalid email or password".to_string()))?;

    // Verify password
    verify(&payload.password, &password_hash)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Password verification error: {}", e)))?;

    // Get username
    let username = sqlx::query_as::<_, (String,)>(
        "SELECT username FROM users WHERE id = $1",
    )
    .bind(&user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .0;

    // Generate tokens
    let token = state
        .jwt_service
        .generate_token(&user_id, &email)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Token generation error: {}", e)))?;

    let refresh_token = state
        .jwt_service
        .generate_refresh_token(&user_id, &email, state.refresh_token_expiration)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Refresh token generation error: {}", e)))?;

    Ok(Json(AuthResponse {
        token,
        refresh_token,
        user: UserResponse {
            id: user_id,
            username,
            email,
        },
    }))
}

async fn refresh_token(
    State(state): State<AuthState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<AuthResponse>, AppError> {
    let refresh_token = payload
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Validation("refresh_token is required".to_string()))?;

    let claims = state
        .jwt_service
        .verify_token(refresh_token)
        .map_err(|_| AppError::Auth("Invalid refresh token".to_string()))?;

    // Get user info
    let user = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, username, email FROM users WHERE id = $1",
    )
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let (user_id, username, email) = user;

    // Generate new tokens
    let token = state
        .jwt_service
        .generate_token(&user_id, &email)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Token generation error: {}", e)))?;

    let new_refresh_token = state
        .jwt_service
        .generate_refresh_token(&user_id, &email, state.refresh_token_expiration)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Refresh token generation error: {}", e)))?;

    Ok(Json(AuthResponse {
        token,
        refresh_token: new_refresh_token,
        user: UserResponse {
            id: user_id,
            username,
            email,
        },
    }))
}

