use crate::models::auth::Claims;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

pub fn create_access_token(user_id: &str, username: &str, role: &str) -> Result<String, Box<dyn std::error::Error>> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let expiration = env::var("JWT_EXPIRATION").unwrap_or_else(|_| "24h".to_string());
    
    // Parse expiration time (e.g., "24h" -> 24 hours)
    let exp_duration = parse_duration(&expiration)?;
    let exp = chrono::Utc::now().timestamp() + exp_duration;

    let claims = Claims::new(user_id.to_string(), username.to_string(), role.to_string(), exp);
    
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )?;

    Ok(token)
}

pub fn create_refresh_token(user_id: &str) -> Result<String, Box<dyn std::error::Error>> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    
    // Refresh tokens expire in 30 days
    let exp = chrono::Utc::now().timestamp() + (30 * 24 * 60 * 60);

    let claims = Claims::new(
        user_id.to_string(),
        "refresh".to_string(),
        "refresh".to_string(),
        exp,
    );
    
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )?;

    Ok(token)
}

pub fn validate_token(token: &str) -> Result<Claims, Box<dyn std::error::Error>> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

pub fn decode_token_without_validation(token: &str) -> Result<Claims, Box<dyn std::error::Error>> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    
    let mut validation = Validation::default();
    validation.validate_exp = false;
    
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &validation,
    )?;

    Ok(token_data.claims)
}

fn parse_duration(duration: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let duration = duration.to_lowercase();
    
    if duration.ends_with('h') {
        let hours: i64 = duration.trim_end_matches('h').parse()?;
        Ok(hours * 60 * 60)
    } else if duration.ends_with('m') {
        let minutes: i64 = duration.trim_end_matches('m').parse()?;
        Ok(minutes * 60)
    } else if duration.ends_with('s') {
        let seconds: i64 = duration.trim_end_matches('s').parse()?;
        Ok(seconds)
    } else if duration.ends_with('d') {
        let days: i64 = duration.trim_end_matches('d').parse()?;
        Ok(days * 24 * 60 * 60)
    } else {
        // Default to hours if no unit specified
        let hours: i64 = duration.parse()?;
        Ok(hours * 60 * 60)
    }
}

pub fn is_token_expired(claims: &Claims) -> bool {
    let now = chrono::Utc::now().timestamp();
    claims.exp < now
} 