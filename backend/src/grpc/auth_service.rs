use crate::grpc::auth;
use crate::jwt::JwtService;
use sqlx::PgPool;
use std::sync::Arc;
use tonic::{Request, Response, Status};

pub struct AuthServiceImpl {
    db: Arc<PgPool>,
    jwt_service: Arc<JwtService>,
    refresh_token_expiration: i64,
}

impl AuthServiceImpl {
    pub fn new(db: PgPool, jwt_service: JwtService, refresh_token_expiration: i64) -> Self {
        Self {
            db: Arc::new(db),
            jwt_service: Arc::new(jwt_service),
            refresh_token_expiration,
        }
    }
}

#[tonic::async_trait]
impl auth::auth_service_server::AuthService for AuthServiceImpl {
    async fn register(
        &self,
        request: Request<auth::RegisterRequest>,
    ) -> Result<Response<auth::AuthResponse>, Status> {
        let req = request.into_inner();
        
        // Validate input
        if req.username.is_empty() || req.email.is_empty() || req.password.is_empty() {
            return Err(Status::invalid_argument("All fields are required"));
        }

        if req.password.len() < 8 {
            return Err(Status::invalid_argument("Password must be at least 8 characters"));
        }

        // Check if user exists
        let existing = sqlx::query_as::<_, (String,)>(
            "SELECT id FROM users WHERE email = $1",
        )
        .bind(&req.email)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        if existing.is_some() {
            return Err(Status::already_exists("User with this email already exists"));
        }

        // Hash password
        let hashed_password = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST)
            .map_err(|e| Status::internal(format!("Password hashing error: {}", e)))?;

        // Create user
        let user_id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, $4)",
        )
        .bind(&user_id)
        .bind(&req.username)
        .bind(&req.email)
        .bind(&hashed_password)
        .execute(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        // Generate tokens
        let token = self.jwt_service
            .generate_token(&user_id, &req.email)
            .map_err(|e| Status::internal(format!("Token generation error: {}", e)))?;

        let refresh_token = self.jwt_service
            .generate_refresh_token(&user_id, &req.email, self.refresh_token_expiration)
            .map_err(|e| Status::internal(format!("Refresh token generation error: {}", e)))?;

        Ok(Response::new(auth::AuthResponse {
            token,
            refresh_token,
            user: Some(auth::User {
                id: user_id,
                username: req.username,
                email: req.email,
            }),
        }))
    }

    async fn login(
        &self,
        request: Request<auth::LoginRequest>,
    ) -> Result<Response<auth::AuthResponse>, Status> {
        let req = request.into_inner();

        // Find user
        let user = sqlx::query_as::<_, (String, String, String)>(
            "SELECT id, email, password_hash FROM users WHERE email = $1",
        )
        .bind(&req.email)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        let (user_id, email, password_hash) = user
            .ok_or_else(|| Status::unauthenticated("Invalid email or password"))?;

        // Verify password
        bcrypt::verify(&req.password, &password_hash)
            .map_err(|e| Status::internal(format!("Password verification error: {}", e)))?;

        // Get username
        let username = sqlx::query_as::<_, (String,)>(
            "SELECT username FROM users WHERE id = $1",
        )
        .bind(&user_id)
        .fetch_one(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .0;

        // Generate tokens
        let token = self.jwt_service
            .generate_token(&user_id, &email)
            .map_err(|e| Status::internal(format!("Token generation error: {}", e)))?;

        let refresh_token = self.jwt_service
            .generate_refresh_token(&user_id, &email, self.refresh_token_expiration)
            .map_err(|e| Status::internal(format!("Refresh token generation error: {}", e)))?;

        Ok(Response::new(auth::AuthResponse {
            token,
            refresh_token,
            user: Some(auth::User {
                id: user_id,
                username,
                email,
            }),
        }))
    }

    async fn validate_token(
        &self,
        request: Request<auth::ValidateTokenRequest>,
    ) -> Result<Response<auth::ValidateTokenResponse>, Status> {
        let req = request.into_inner();

        let claims = self.jwt_service
            .verify_token(&req.token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;

        // Get user info
        let user = sqlx::query_as::<_, (String, String, String)>(
            "SELECT id, username, email FROM users WHERE id = $1",
        )
        .bind(&claims.sub)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .ok_or_else(|| Status::not_found("User not found"))?;

        let (id, username, email) = user;

        Ok(Response::new(auth::ValidateTokenResponse {
            valid: true,
            user: Some(auth::User {
                id,
                username,
                email,
            }),
        }))
    }

    async fn refresh_token(
        &self,
        request: Request<auth::RefreshTokenRequest>,
    ) -> Result<Response<auth::AuthResponse>, Status> {
        let req = request.into_inner();

        let claims = self.jwt_service
            .verify_token(&req.refresh_token)
            .map_err(|_| Status::unauthenticated("Invalid refresh token"))?;

        // Get user info
        let user = sqlx::query_as::<_, (String, String, String)>(
            "SELECT id, username, email FROM users WHERE id = $1",
        )
        .bind(&claims.sub)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .ok_or_else(|| Status::not_found("User not found"))?;

        let (user_id, username, email) = user;

        // Generate new tokens
        let token = self.jwt_service
            .generate_token(&user_id, &email)
            .map_err(|e| Status::internal(format!("Token generation error: {}", e)))?;

        let new_refresh_token = self.jwt_service
            .generate_refresh_token(&user_id, &email, self.refresh_token_expiration)
            .map_err(|e| Status::internal(format!("Refresh token generation error: {}", e)))?;

        Ok(Response::new(auth::AuthResponse {
            token,
            refresh_token: new_refresh_token,
            user: Some(auth::User {
                id: user_id,
                username,
                email,
            }),
        }))
    }
}

