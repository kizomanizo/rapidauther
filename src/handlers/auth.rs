use actix_web::{
    web::{Data, Json},
    HttpRequest, HttpResponse,
};
use sqlx::PgPool;
use validator::Validate;

use crate::{
    config::AppConfig,
    database::log_audit_event,
    models::{
        auth::{LoginRequest, LoginResponse, LogoutRequest, RefreshTokenRequest, RefreshTokenResponse, RegisterRequest, UserInfo},
        response::{ApiResponse, ErrorResponse},
    },
    utils::{jwt::{create_access_token, create_refresh_token, validate_token}, password::{hash_password, verify_password}},
};

pub async fn login(
    pool: Data<PgPool>,
    config: Data<AppConfig>,
    req: HttpRequest,
    login_data: Json<LoginRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    // Validate input
    if let Err(validation_errors) = login_data.validate() {
        let error_response = ErrorResponse::new(
            "Validation failed",
            Some(validation_errors.field_errors().keys().map(|k| format!("{}: Invalid value", k)).collect()),
        );
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    // Get user from database
    let user = sqlx::query_as!(
        crate::models::user::User,
        "SELECT * FROM users WHERE username = $1 AND is_active = true",
        login_data.username
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error during login: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let user = match user {
        Some(user) => user,
        None => {
            let error_response = ErrorResponse::new("Invalid credentials", None);
            return Ok(HttpResponse::Unauthorized().json(error_response));
        }
    };

    // Verify password
    let is_valid = verify_password(&login_data.password, &user.password_hash)
        .map_err(|e| {
            tracing::error!("Password verification error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    if !is_valid {
        let error_response = ErrorResponse::new("Invalid credentials", None);
        return Ok(HttpResponse::Unauthorized().json(error_response));
    }

    // Create tokens
    let access_token = create_access_token(&user.id.to_string(), &user.username, &user.role)
        .map_err(|e| {
            tracing::error!("Token creation error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    let refresh_token = create_refresh_token(&user.id.to_string())
        .map_err(|e| {
            tracing::error!("Refresh token creation error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Store refresh token in database
    sqlx::query!(
        "INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)",
        user.id,
        refresh_token,
        chrono::Utc::now() + chrono::Duration::days(30)
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Failed to store refresh token: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    // Log audit event
    let ip_address = req.connection_info().peer_addr().map(|s| s.to_string());
    let user_agent = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    
    let _ = log_audit_event(
        pool.get_ref(),
        Some(user.id),
        "user_login",
        Some("user"),
        Some(user.id),
        Some(serde_json::json!({
            "ip_address": ip_address,
            "user_agent": user_agent
        })),
        ip_address.as_deref(),
        user_agent.as_deref(),
    ).await;

    let response = LoginResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: 24 * 60 * 60, // 24 hours in seconds
        user: UserInfo {
            id: user.id.to_string(),
            username: user.username,
            email: user.email,
            role: user.role,
            is_active: user.is_active,
        },
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(response, "Login successful")))
}

pub async fn register(
    pool: Data<PgPool>,
    config: Data<AppConfig>,
    register_data: Json<RegisterRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    // Validate input
    if let Err(validation_errors) = register_data.validate() {
        let error_response = ErrorResponse::new(
            "Validation failed",
            Some(validation_errors.field_errors().keys().map(|k| format!("{}: Invalid value", k)).collect()),
        );
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    // Check if passwords match
    if register_data.password != register_data.password_confirmation {
        let error_response = ErrorResponse::new("Passwords do not match", None);
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    // Check if username already exists
    let existing_user = sqlx::query!(
        "SELECT id FROM users WHERE username = $1",
        register_data.username
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error during registration: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    if existing_user.is_some() {
        let error_response = ErrorResponse::new("Username already exists", None);
        return Ok(HttpResponse::Conflict().json(error_response));
    }

    // Check if email already exists
    let existing_email = sqlx::query!(
        "SELECT id FROM users WHERE email = $1",
        register_data.email
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error during registration: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    if existing_email.is_some() {
        let error_response = ErrorResponse::new("Email already exists", None);
        return Ok(HttpResponse::Conflict().json(error_response));
    }

    // Hash password
    let password_hash = hash_password(&register_data.password)
        .map_err(|e| {
            tracing::error!("Password hashing error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Create user
    let user = sqlx::query_as!(
        crate::models::user::User,
        "INSERT INTO users (username, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING *",
        register_data.username,
        register_data.email,
        password_hash,
        "member" // Default role for new registrations
    )
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Failed to create user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let response = UserInfo {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        role: user.role,
        is_active: user.is_active,
    };

    Ok(HttpResponse::Created().json(ApiResponse::success(response, "User registered successfully")))
}

pub async fn refresh_token(
    pool: Data<PgPool>,
    refresh_data: Json<RefreshTokenRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    // Validate refresh token
    let claims = validate_token(&refresh_data.refresh_token)
        .map_err(|_| {
            let error_response = ErrorResponse::new("Invalid refresh token", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    // Check if refresh token exists in database and is not revoked
    let token_record = sqlx::query!(
        "SELECT * FROM refresh_tokens WHERE token = $1 AND is_revoked = false AND expires_at > NOW()",
        refresh_data.refresh_token
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error during token refresh: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let token_record = match token_record {
        Some(record) => record,
        None => {
            let error_response = ErrorResponse::new("Invalid or expired refresh token", None);
            return Ok(HttpResponse::Unauthorized().json(error_response));
        }
    };

    // Get user information
    let user = sqlx::query_as!(
        crate::models::user::User,
        "SELECT * FROM users WHERE id = $1 AND is_active = true",
        token_record.user_id
    )
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error during token refresh: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    // Create new tokens
    let access_token = create_access_token(&user.id.to_string(), &user.username, &user.role)
        .map_err(|e| {
            tracing::error!("Token creation error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    let new_refresh_token = create_refresh_token(&user.id.to_string())
        .map_err(|e| {
            tracing::error!("Refresh token creation error: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Revoke old refresh token and store new one
    sqlx::query!(
        "UPDATE refresh_tokens SET is_revoked = true WHERE token = $1",
        refresh_data.refresh_token
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Failed to revoke old refresh token: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    sqlx::query!(
        "INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES ($1, $2, $3)",
        user.id,
        new_refresh_token,
        chrono::Utc::now() + chrono::Duration::days(30)
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Failed to store new refresh token: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let response = RefreshTokenResponse {
        access_token,
        refresh_token: new_refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: 24 * 60 * 60, // 24 hours in seconds
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(response, "Token refreshed successfully")))
}

pub async fn logout(
    pool: Data<PgPool>,
    logout_data: Json<LogoutRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    // Revoke refresh token
    sqlx::query!(
        "UPDATE refresh_tokens SET is_revoked = true WHERE token = $1",
        logout_data.refresh_token
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Failed to revoke refresh token: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    Ok(HttpResponse::Ok().json(ApiResponse::<()>::success((), "Logout successful")))
} 