use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use dotenv::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tracing::info;

mod config;
mod database;

use config::AppConfig;
use database::init_database;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = AppConfig::from_env().expect("Failed to load configuration");

    info!("Starting RapidAuther API v{}", config.app_version);
    info!("Environment: {}", config.environment);
    info!("Database URL: {}", config.database_url);

    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .expect("Failed to create database pool");

    // Initialize database schema
    init_database(&pool)
        .await
        .expect("Failed to initialize database");

    let server_url = format!("{}:{}", config.server_host, config.server_port);
    info!("Server starting on http://{}", server_url);

    // Start HTTP server
    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin_fn(|origin, _req_head| {
                let allowed_origins = env::var("ALLOWED_ORIGINS")
                    .unwrap_or_else(|_| "http://localhost:3000,http://localhost:8080".to_string());
                allowed_origins
                    .split(',')
                    .any(|allowed| origin.as_bytes().starts_with(allowed.trim().as_bytes()))
            })
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            .supports_credentials();

        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(config.clone()))
            .route("/api/v1/health", web::get().to(|| async { "OK" }))
            .route("/api/v1/test", web::get().to(|| async { 
                actix_web::HttpResponse::Ok().json(serde_json::json!({
                    "message": "RapidAuther API is running!",
                    "status": "success",
                    "timestamp": chrono::Utc::now()
                }))
            }))
    })
    .bind(&server_url)?
    .run()
    .await
}
