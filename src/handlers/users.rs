use actix_web::{
    web::{Data, Json, Path, Query},
    HttpRequest, HttpResponse,
};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::{
    config::AppConfig,
    database::log_audit_event,
    middleware::auth_middleware::{get_user_claims, can_manage_user},
    models::{
        auth::UserInfo,
        response::{ApiResponse, ErrorResponse, PaginatedResponse},
        user::{UpdateUser, UpdateUserRole, User},
    },
};

#[derive(serde::Deserialize)]
pub struct UserQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    role: Option<String>,
    search: Option<String>,
}

pub async fn get_users(
    pool: Data<PgPool>,
    req: HttpRequest,
    query: Query<UserQuery>,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    // Only admin and chairman can list users
    if !can_manage_user(&current_user, "secretary") {
        let error_response = ErrorResponse::new("Insufficient permissions", None);
        return Ok(HttpResponse::Forbidden().json(error_response));
    }

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10).min(100); // Max 100 per page
    let offset = (page - 1) * per_page;

    let mut sql = String::from("SELECT * FROM users WHERE 1=1");
    let mut count_sql = String::from("SELECT COUNT(*) FROM users WHERE 1=1");
    let mut params: Vec<String> = Vec::new();
    let mut param_count = 0;

    // Add role filter
    if let Some(role) = &query.role {
        param_count += 1;
        sql.push_str(&format!(" AND role = ${}", param_count));
        count_sql.push_str(&format!(" AND role = ${}", param_count));
        params.push(role.clone());
    }

    // Add search filter
    if let Some(search) = &query.search {
        param_count += 1;
        sql.push_str(&format!(" AND (username ILIKE ${} OR email ILIKE ${})", param_count, param_count));
        count_sql.push_str(&format!(" AND (username ILIKE ${} OR email ILIKE ${})", param_count, param_count));
        params.push(format!("%{}%", search));
    }

    // Add pagination
    sql.push_str(&format!(" ORDER BY created_at DESC LIMIT {} OFFSET {}", per_page, offset));

    // Get total count
    let total: i64 = sqlx::query_scalar(&count_sql)
        .bind(&params)
        .fetch_one(pool.get_ref())
        .await
        .map_err(|e| {
            tracing::error!("Database error getting user count: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Get users
    let users = sqlx::query_as::<_, User>(&sql)
        .bind(&params)
        .fetch_all(pool.get_ref())
        .await
        .map_err(|e| {
            tracing::error!("Database error getting users: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Convert to UserInfo for response
    let user_infos: Vec<UserInfo> = users
        .into_iter()
        .map(|user| UserInfo {
            id: user.id.to_string(),
            username: user.username,
            email: user.email,
            role: user.role,
            is_active: user.is_active,
        })
        .collect();

    let response = PaginatedResponse::new(user_infos, page, per_page, total as u64, "Users retrieved successfully");

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_current_user(
    pool: Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        Uuid::parse_str(&current_user.sub).unwrap()
    )
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error getting current user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let user_info = UserInfo {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        role: user.role,
        is_active: user.is_active,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(user_info, "Current user retrieved successfully")))
}

pub async fn get_user(
    pool: Data<PgPool>,
    req: HttpRequest,
    user_id: Path<String>,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    let target_user_id = Uuid::parse_str(&user_id)
        .map_err(|_| {
            let error_response = ErrorResponse::new("Invalid user ID", None);
            actix_web::error::ErrorBadRequest(error_response)
        })?;

    let target_user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        target_user_id
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error getting user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let target_user = match target_user {
        Some(user) => user,
        None => {
            let error_response = ErrorResponse::new("User not found", None);
            return Ok(HttpResponse::NotFound().json(error_response));
        }
    };

    // Check if current user can access this user
    if current_user.sub != target_user.id.to_string() && !can_manage_user(&current_user, &target_user.role) {
        let error_response = ErrorResponse::new("Insufficient permissions", None);
        return Ok(HttpResponse::Forbidden().json(error_response));
    }

    let user_info = UserInfo {
        id: target_user.id.to_string(),
        username: target_user.username,
        email: target_user.email,
        role: target_user.role,
        is_active: target_user.is_active,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(user_info, "User retrieved successfully")))
}

pub async fn update_user(
    pool: Data<PgPool>,
    req: HttpRequest,
    user_id: Path<String>,
    update_data: Json<UpdateUser>,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    // Validate input
    if let Err(validation_errors) = update_data.validate() {
        let error_response = ErrorResponse::new(
            "Validation failed",
            Some(validation_errors.field_errors().keys().map(|k| format!("{}: Invalid value", k)).collect()),
        );
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    let target_user_id = Uuid::parse_str(&user_id)
        .map_err(|_| {
            let error_response = ErrorResponse::new("Invalid user ID", None);
            actix_web::error::ErrorBadRequest(error_response)
        })?;

    let target_user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        target_user_id
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error getting user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let target_user = match target_user {
        Some(user) => user,
        None => {
            let error_response = ErrorResponse::new("User not found", None);
            return Ok(HttpResponse::NotFound().json(error_response));
        }
    };

    // Check if current user can update this user
    if current_user.sub != target_user.id.to_string() && !can_manage_user(&current_user, &target_user.role) {
        let error_response = ErrorResponse::new("Insufficient permissions", None);
        return Ok(HttpResponse::Forbidden().json(error_response));
    }

    // Build update query
    let mut update_fields = Vec::new();
    let mut params: Vec<String> = Vec::new();
    let mut param_count = 0;

    if let Some(username) = &update_data.username {
        param_count += 1;
        update_fields.push(format!("username = ${}", param_count));
        params.push(username.clone());
    }

    if let Some(email) = &update_data.email {
        param_count += 1;
        update_fields.push(format!("email = ${}", param_count));
        params.push(email.clone());
    }

    if let Some(is_active) = update_data.is_active {
        param_count += 1;
        update_fields.push(format!("is_active = ${}", param_count));
        params.push(is_active.to_string());
    }

    if update_fields.is_empty() {
        let error_response = ErrorResponse::new("No fields to update", None);
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    update_fields.push("updated_at = NOW()".to_string());

    let sql = format!(
        "UPDATE users SET {} WHERE id = ${} RETURNING *",
        update_fields.join(", "),
        param_count + 1
    );
    params.push(target_user_id.to_string());

    let updated_user = sqlx::query_as::<_, User>(&sql)
        .bind(&params)
        .fetch_one(pool.get_ref())
        .await
        .map_err(|e| {
            tracing::error!("Database error updating user: {}", e);
            actix_web::error::ErrorInternalServerError("Internal server error")
        })?;

    // Log audit event
    let ip_address = req.connection_info().peer_addr().map(|s| s.to_string());
    let user_agent = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    
    let _ = log_audit_event(
        pool.get_ref(),
        Some(Uuid::parse_str(&current_user.sub).unwrap()),
        "user_updated",
        Some("user"),
        Some(target_user_id),
        Some(serde_json::json!({
            "updated_fields": update_data,
            "ip_address": ip_address,
            "user_agent": user_agent
        })),
        ip_address.as_deref(),
        user_agent.as_deref(),
    ).await;

    let user_info = UserInfo {
        id: updated_user.id.to_string(),
        username: updated_user.username,
        email: updated_user.email,
        role: updated_user.role,
        is_active: updated_user.is_active,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(user_info, "User updated successfully")))
}

pub async fn delete_user(
    pool: Data<PgPool>,
    req: HttpRequest,
    user_id: Path<String>,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    let target_user_id = Uuid::parse_str(&user_id)
        .map_err(|_| {
            let error_response = ErrorResponse::new("Invalid user ID", None);
            actix_web::error::ErrorBadRequest(error_response)
        })?;

    // Prevent self-deletion
    if current_user.sub == target_user_id.to_string() {
        let error_response = ErrorResponse::new("Cannot delete your own account", None);
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    let target_user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        target_user_id
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error getting user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let target_user = match target_user {
        Some(user) => user,
        None => {
            let error_response = ErrorResponse::new("User not found", None);
            return Ok(HttpResponse::NotFound().json(error_response));
        }
    };

    // Check if current user can delete this user
    if !can_manage_user(&current_user, &target_user.role) {
        let error_response = ErrorResponse::new("Insufficient permissions", None);
        return Ok(HttpResponse::Forbidden().json(error_response));
    }

    // Soft delete by setting is_active to false
    sqlx::query!(
        "UPDATE users SET is_active = false, updated_at = NOW() WHERE id = $1",
        target_user_id
    )
    .execute(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error deleting user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    // Log audit event
    let ip_address = req.connection_info().peer_addr().map(|s| s.to_string());
    let user_agent = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    
    let _ = log_audit_event(
        pool.get_ref(),
        Some(Uuid::parse_str(&current_user.sub).unwrap()),
        "user_deleted",
        Some("user"),
        Some(target_user_id),
        Some(serde_json::json!({
            "deleted_user": {
                "id": target_user.id.to_string(),
                "username": target_user.username,
                "email": target_user.email,
                "role": target_user.role
            },
            "ip_address": ip_address,
            "user_agent": user_agent
        })),
        ip_address.as_deref(),
        user_agent.as_deref(),
    ).await;

    Ok(HttpResponse::Ok().json(ApiResponse::<()>::success((), "User deleted successfully")))
}

pub async fn update_user_role(
    pool: Data<PgPool>,
    req: HttpRequest,
    user_id: Path<String>,
    role_data: Json<UpdateUserRole>,
) -> Result<HttpResponse, actix_web::Error> {
    let current_user = get_user_claims(&req)
        .ok_or_else(|| {
            let error_response = ErrorResponse::new("Unauthorized", None);
            actix_web::error::ErrorUnauthorized(error_response)
        })?;

    // Only admin can change roles
    if current_user.role != "admin" {
        let error_response = ErrorResponse::new("Only administrators can change user roles", None);
        return Ok(HttpResponse::Forbidden().json(error_response));
    }

    let target_user_id = Uuid::parse_str(&user_id)
        .map_err(|_| {
            let error_response = ErrorResponse::new("Invalid user ID", None);
            actix_web::error::ErrorBadRequest(error_response)
        })?;

    let target_user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        target_user_id
    )
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error getting user: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    let target_user = match target_user {
        Some(user) => user,
        None => {
            let error_response = ErrorResponse::new("User not found", None);
            return Ok(HttpResponse::NotFound().json(error_response));
        }
    };

    // Prevent changing admin role
    if target_user.role == "admin" {
        let error_response = ErrorResponse::new("Cannot change admin role", None);
        return Ok(HttpResponse::BadRequest().json(error_response));
    }

    let new_role = role_data.role.to_string();

    let updated_user = sqlx::query_as!(
        User,
        "UPDATE users SET role = $1, updated_at = NOW() WHERE id = $2 RETURNING *",
        new_role,
        target_user_id
    )
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| {
        tracing::error!("Database error updating user role: {}", e);
        actix_web::error::ErrorInternalServerError("Internal server error")
    })?;

    // Log audit event
    let ip_address = req.connection_info().peer_addr().map(|s| s.to_string());
    let user_agent = req.headers().get("User-Agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    
    let _ = log_audit_event(
        pool.get_ref(),
        Some(Uuid::parse_str(&current_user.sub).unwrap()),
        "user_role_updated",
        Some("user"),
        Some(target_user_id),
        Some(serde_json::json!({
            "old_role": target_user.role,
            "new_role": new_role,
            "ip_address": ip_address,
            "user_agent": user_agent
        })),
        ip_address.as_deref(),
        user_agent.as_deref(),
    ).await;

    let user_info = UserInfo {
        id: updated_user.id.to_string(),
        username: updated_user.username,
        email: updated_user.email,
        role: updated_user.role,
        is_active: updated_user.is_active,
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(user_info, "User role updated successfully")))
} 