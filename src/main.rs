use axum::{extract::Extension, routing::get, Router};
use dotenv::dotenv;
use redis::Client;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower_http::cors::CorsLayer;
use std::sync::Arc;

mod auth;
mod controllers;
mod models;
mod routes;
mod utils;
mod cache;

#[derive(Clone)]
pub struct DevPgPool(pub PgPool);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file
    dotenv().ok();

    // 1. Dev Database Connection
    // Using .expect() here is acceptable for startup config 
    // because the app cannot function without a DB.
    let durl_dev = std::env::var("DATABASE_URL_DEV")
        .expect("DATABASE_URL_DEV must be set in .env");
    
    let pool_dev = PgPoolOptions::new()
        .max_connections(5)
        .connect(&durl_dev)
        .await?; // The '?' propagates the error instead of panicking
    
    // 2. Redis Connection
    let redis_ip = std::env::var("REDIS_IP")
        .expect("REDIS_IP must be set in .env");
    
    let redis_client = Client::open(redis_ip)?;
    let redis_client = Arc::new(redis_client);

    // 3. Router Setup
    let app = Router::new()
        .route("/", get(|| async { "VG Master Rust API" }))
        .nest("/api", routes::routes())
        .layer(CorsLayer::permissive())
        .layer(Extension(DevPgPool(pool_dev)))
        .layer(Extension(redis_client));

    // 4. Server Start
    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("Server successfully running on http://{}", addr);
    
    axum::serve(listener, app).await?;

    Ok(())
}