use validator::ValidationError;

pub fn validate_uuid(uuid_str: &str) -> Result<(), ValidationError> {
    match uuid::Uuid::parse_str(uuid_str) {
        Ok(_) => Ok(()),
        Err(_) => {
            let mut error = ValidationError::new("invalid_uuid");
            error.message = Some("Invalid UUID format".into());
            Err(error)
        }
    }
}

pub fn validate_username(username: &str) -> Result<(), ValidationError> {
    if username.len() < 3 {
        let mut error = ValidationError::new("username_too_short");
        error.message = Some("Username must be at least 3 characters long".into());
        return Err(error);
    }

    if username.len() > 50 {
        let mut error = ValidationError::new("username_too_long");
        error.message = Some("Username must be at most 50 characters long".into());
        return Err(error);
    }

    // Check for valid characters (alphanumeric and underscore only)
    if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
        let mut error = ValidationError::new("invalid_username_format");
        error.message = Some("Username can only contain letters, numbers, and underscores".into());
        return Err(error);
    }

    Ok(())
}

pub fn validate_email(email: &str) -> Result<(), ValidationError> {
    if !email.contains('@') {
        let mut error = ValidationError::new("invalid_email");
        error.message = Some("Invalid email format".into());
        return Err(error);
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        let mut error = ValidationError::new("invalid_email");
        error.message = Some("Invalid email format".into());
        return Err(error);
    }

    let local_part = parts[0];
    let domain_part = parts[1];

    if local_part.is_empty() || domain_part.is_empty() {
        let mut error = ValidationError::new("invalid_email");
        error.message = Some("Invalid email format".into());
        return Err(error);
    }

    if !domain_part.contains('.') {
        let mut error = ValidationError::new("invalid_email");
        error.message = Some("Invalid email domain".into());
        return Err(error);
    }

    Ok(())
}

pub fn validate_password_strength(password: &str) -> Result<(), ValidationError> {
    if password.len() < 8 {
        let mut error = ValidationError::new("password_too_short");
        error.message = Some("Password must be at least 8 characters long".into());
        return Err(error);
    }

    if password.len() > 128 {
        let mut error = ValidationError::new("password_too_long");
        error.message = Some("Password must be at most 128 characters long".into());
        return Err(error);
    }

    // Check for at least one uppercase letter
    if !password.chars().any(|c| c.is_uppercase()) {
        let mut error = ValidationError::new("password_weak");
        error.message = Some("Password must contain at least one uppercase letter".into());
        return Err(error);
    }

    // Check for at least one lowercase letter
    if !password.chars().any(|c| c.is_lowercase()) {
        let mut error = ValidationError::new("password_weak");
        error.message = Some("Password must contain at least one lowercase letter".into());
        return Err(error);
    }

    // Check for at least one digit
    if !password.chars().any(|c| c.is_numeric()) {
        let mut error = ValidationError::new("password_weak");
        error.message = Some("Password must contain at least one digit".into());
        return Err(error);
    }

    Ok(())
} 