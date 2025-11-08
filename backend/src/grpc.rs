use crate::config::Config;
use crate::jwt::JwtService;
use sqlx::PgPool;
use std::net::SocketAddr;
use tonic::transport::Server;

pub mod auth {
    tonic::include_proto!("auth");
}

pub mod products {
    tonic::include_proto!("products");
}

mod auth_service;
mod product_service;

pub async fn start_grpc_server(config: Config) -> anyhow::Result<()> {
    // Initialize database connection
    let db = PgPool::connect(&config.database_url)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to connect to database: {}", e))?;

    // Initialize JWT service
    let jwt_service = JwtService::new(config.jwt_secret.clone(), config.jwt_expiration);

    let addr: SocketAddr = format!("0.0.0.0:{}", config.grpc_port)
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid gRPC address: {}", e))?;

    tracing::info!("gRPC server listening on {}", addr);

    Server::builder()
        .add_service(auth::auth_service_server::AuthServiceServer::new(
            auth_service::AuthServiceImpl::new(db.clone(), jwt_service.clone(), config.refresh_token_expiration),
        ))
        .add_service(products::product_service_server::ProductServiceServer::new(
            product_service::ProductServiceImpl::new(db.clone(), jwt_service.clone()),
        ))
        .serve(addr)
        .await
        .map_err(|e| anyhow::anyhow!("gRPC server error: {}", e))?;

    Ok(())
}

