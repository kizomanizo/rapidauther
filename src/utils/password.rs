use bcrypt::{hash, verify, DEFAULT_COST};
use std::env;

pub fn hash_password(password: &str) -> Result<String, Box<dyn std::error::Error>> {
    let cost = env::var("BCRYPT_COST")
        .unwrap_or_else(|_| "12".to_string())
        .parse::<u32>()
        .unwrap_or(DEFAULT_COST);

    let hashed = hash(password, cost)?;
    Ok(hashed)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let is_valid = verify(password, hash)?;
    Ok(is_valid)
}

pub fn validate_password_strength(password: &str) -> Result<(), String> {
    let min_length = env::var("PASSWORD_MIN_LENGTH")
        .unwrap_or_else(|_| "8".to_string())
        .parse::<usize>()
        .unwrap_or(8);

    let max_length = env::var("PASSWORD_MAX_LENGTH")
        .unwrap_or_else(|_| "128".to_string())
        .parse::<usize>()
        .unwrap_or(128);

    if password.len() < min_length {
        return Err(format!("Password must be at least {} characters long", min_length));
    }

    if password.len() > max_length {
        return Err(format!("Password must be at most {} characters long", max_length));
    }

    // Check for at least one uppercase letter
    if !password.chars().any(|c| c.is_uppercase()) {
        return Err("Password must contain at least one uppercase letter".to_string());
    }

    // Check for at least one lowercase letter
    if !password.chars().any(|c| c.is_lowercase()) {
        return Err("Password must contain at least one lowercase letter".to_string());
    }

    // Check for at least one digit
    if !password.chars().any(|c| c.is_numeric()) {
        return Err("Password must contain at least one digit".to_string());
    }

    // Check for at least one special character
    let special_chars = "!@#$%^&*()_+-=[]{}|;:,.<>?";
    if !password.chars().any(|c| special_chars.contains(c)) {
        return Err("Password must contain at least one special character".to_string());
    }

    Ok(())
} 