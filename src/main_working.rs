use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer, HttpResponse};
use actix_web::web::Json;
use dotenv::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tracing::info;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{Utc, Duration};
use jsonwebtoken::{encode, EncodingKey, Header};
use bcrypt::{hash, verify, DEFAULT_COST};

mod config;
mod database;

use config::AppConfig;
use database::init_database;

#[derive(Debug, Serialize, Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct LoginResponse {
    access_token: String,
    refresh_token: String,
    user: UserInfo,
}

#[derive(Debug, Serialize, Deserialize)]
struct UserInfo {
    id: String,
    username: String,
    email: String,
    role: String,
    is_active: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    username: String,
    role: String,
    exp: i64,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    success: bool,
    message: String,
    data: Option<T>,
    timestamp: String,
}

impl<T> ApiResponse<T> {
    fn success(data: T, message: &str) -> Self {
        Self {
            success: true,
            message: message.to_string(),
            data: Some(data),
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

async fn login(
    pool: web::Data<sqlx::PgPool>,
    login_data: Json<LoginRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    // Find user by username
    let user = sqlx::query!(
        "SELECT * FROM users WHERE username = $1 AND is_active = true",
        login_data.username
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let user = match user {
        Some(user) => user,
        None => {
            return Ok(HttpResponse::Unauthorized().json(ApiResponse::<()> {
                success: false,
                message: "Invalid credentials".to_string(),
                data: None,
                timestamp: Utc::now().to_rfc3339(),
            }));
        }
    };

    // Verify password
    let password_valid = verify(&login_data.password, &user.password_hash)
        .map_err(|e| {
            tracing::error!("Password verification error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    if !password_valid {
        return Ok(HttpResponse::Unauthorized().json(ApiResponse::<()> {
            success: false,
            message: "Invalid credentials".to_string(),
            data: None,
            timestamp: Utc::now().to_rfc3339(),
        }));
    }

    // Create JWT claims
    let expiration = Utc::now() + Duration::hours(24);
    let claims = Claims {
        sub: user.id.to_string(),
        username: user.username.clone(),
        role: user.role.clone(),
        exp: expiration.timestamp(),
    };

    // Create access token
    let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| {
        "your-super-secret-jwt-key-change-this-in-production".to_string()
    });
    
    let access_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
    .map_err(|e| {
        tracing::error!("JWT encoding error: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    // Create refresh token
    let refresh_token = Uuid::new_v4().to_string();
    let refresh_expiration = Utc::now() + Duration::days(30);

    // Store refresh token
    sqlx::query!(
        "INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)",
        user.id,
        refresh_token,
        refresh_expiration
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error storing refresh token: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let user_info = UserInfo {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        role: user.role,
        is_active: user.is_active,
    };

    let response = LoginResponse {
        access_token,
        refresh_token,
        user: user_info,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(response, "Login successful")))
}

async fn create_initial_users(pool: &sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    let roles = vec![
        ("admin", "admin"),
        ("chairman", "chairman"),
        ("secretary", "secretary"),
        ("member", "member"),
    ];

    for (username, role) in roles {
        // Check if user already exists
        let existing_user = sqlx::query!(
            "SELECT id FROM users WHERE username = $1",
            username
        )
        .fetch_optional(pool)
        .await?;

        if existing_user.is_none() {
            let hashed_password = hash(username, DEFAULT_COST)?;

            sqlx::query!(
                "INSERT INTO users (username, password_hash, role, email) VALUES ($1, $2, $3, $4)",
                username,
                hashed_password,
                role,
                format!("{}@example.com", username)
            )
            .execute(pool)
            .await?;

            info!("Created initial user: {} with role: {}", username, role);
        }
    }

    Ok(())
}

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

    // Create initial users
    create_initial_users(&pool)
        .await
        .expect("Failed to create initial users");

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
            .route("/api/v1/auth/login", web::post().to(login))
    })
    .bind(&server_url)?
    .run()
    .await
} 