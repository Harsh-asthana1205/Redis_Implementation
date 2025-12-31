#![allow(unused_imports)]
#![allow(dead_code)]
use axum::{extract::Extension, routing::get, Router};
use dotenv::dotenv;
use redis::Client;
use sentry::capture_error;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower_http::cors::CorsLayer;
use std::sync::Arc;

mod auth;
mod controllers;
mod models;
mod routes;
mod utils;

#[derive(Clone)]
pub struct DevPgPool(pub PgPool);

#[tokio::main]
async fn main() {
    dotenv().ok();
    let dev_env = std::env::var("DEV_ENV").unwrap_or_else(|_| "dev".to_string());

    let _guard = if dev_env == "prod" {
        Some(sentry::init(("https://9f5857017761b7d034501debc36ecaed@o4504557842071552.ingest.sentry.io/4506534054920192", sentry::ClientOptions {
            release: sentry::release_name!(),
            ..Default::default()
        })))
    } else {
        None
    };

    let cors_layer = CorsLayer::permissive();
    let durl_dev = std::env::var("DATABASE_URL_DEV").expect("DATABASE_URL_DEV not set");

    let pool_dev = PgPoolOptions::new()
        .max_connections(5)
        .connect(&durl_dev)
        .await
        .expect("could not connect to dev database");

    let redis_ip = std::env::var("REDIS_IP").expect("REDIS_IP not set");
    let redis_client = Client::open(redis_ip).expect("could not connect to redis");
    let redis_client = Arc::new(redis_client);

    let app = Router::new()
        .route("/", get(|| async { "VG Master Rust API" }))
        .nest("/api", routes::routes())
        .layer(cors_layer)
        .layer(Extension(DevPgPool(pool_dev)))
        .layer(Extension(redis_client));

    let addr = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(addr, app).await.unwrap();
}