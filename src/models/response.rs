use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
    pub errors: Option<Vec<String>>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Vec<T>,
    pub pagination: PaginationInfo,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationInfo {
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
    pub total_pages: u32,
    pub has_next: bool,
    pub has_prev: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub message: String,
    pub errors: Option<Vec<String>>,
    pub timestamp: String,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T, message: &str) -> Self {
        Self {
            success: true,
            message: message.to_string(),
            data: Some(data),
            errors: None,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn error(message: &str, errors: Option<Vec<String>>) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            data: None,
            errors,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}

impl<T> PaginatedResponse<T> {
    pub fn new(
        data: Vec<T>,
        page: u32,
        per_page: u32,
        total: u64,
        message: &str,
    ) -> Self {
        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;
        let has_next = page < total_pages;
        let has_prev = page > 1;

        Self {
            success: true,
            message: message.to_string(),
            data,
            pagination: PaginationInfo {
                page,
                per_page,
                total,
                total_pages,
                has_next,
                has_prev,
            },
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}

impl ErrorResponse {
    pub fn new(message: &str, errors: Option<Vec<String>>) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            errors,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}

impl std::fmt::Display for ErrorResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

// Helper function to convert validation errors to response format
pub fn validation_errors_to_response(errors: &validator::ValidationErrors) -> ErrorResponse {
    let mut error_messages = Vec::new();
    
    for (field, field_errors) in errors.field_errors() {
        for error in field_errors {
            if let Some(message) = &error.message {
                error_messages.push(format!("{}: {}", field, message));
            } else {
                error_messages.push(format!("{}: Invalid value", field));
            }
        }
    }

    ErrorResponse::new("Validation failed", Some(error_messages))
} 