use crate::auth::{auth_routes, AuthState};
use crate::config::Config;
use crate::jwt::JwtService;
use crate::products::{product_routes, ProductState};
use axum::{
    routing::get,
    Router,
};
use sqlx::PgPool;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub async fn start_rest_server(config: Config) -> anyhow::Result<()> {
    // Initialize database connection
    let db = PgPool::connect(&config.database_url)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to connect to database: {}", e))?;

    // Initialize JWT service
    let jwt_service = JwtService::new(config.jwt_secret.clone(), config.jwt_expiration);

    // Create auth state
    let auth_state = AuthState {
        db: db.clone(),
        jwt_service: jwt_service.clone(),
        refresh_token_expiration: config.refresh_token_expiration,
    };

    // Create product state
    let product_state = ProductState {
        db: db.clone(),
        jwt_service: jwt_service.clone(),
    };

    // Build CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build application with routes
    let app = Router::new()
        .route("/health", get(health_check))
        .nest("/api/auth", auth_routes(auth_state))
        .nest("/api/products", product_routes(product_state))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.rest_port))
        .await
        .map_err(|e| anyhow::anyhow!("Failed to bind to port {}: {}", config.rest_port, e))?;

    tracing::info!("REST API server listening on http://0.0.0.0:{}", config.rest_port);

    axum::serve(listener, app)
        .await
        .map_err(|e| anyhow::anyhow!("Server error: {}", e))?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}

