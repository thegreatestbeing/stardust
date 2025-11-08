mod auth;
mod config;
mod error;
mod grpc;
mod jwt;
mod products;
mod rest;

use anyhow::Result;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = config::Config::from_env()?;

    // Start REST API server
    let rest_handle = tokio::spawn(rest::start_rest_server(config.clone()));

    // Start gRPC server
    let grpc_handle = tokio::spawn(grpc::start_grpc_server(config.clone()));

    tracing::info!("Server starting on REST: {} and gRPC: {}", config.rest_port, config.grpc_port);

    tokio::select! {
        result = rest_handle => {
            if let Err(e) = result {
                tracing::error!("REST server error: {}", e);
            }
        }
        result = grpc_handle => {
            if let Err(e) = result {
                tracing::error!("gRPC server error: {}", e);
            }
        }
    }

    Ok(())
}

