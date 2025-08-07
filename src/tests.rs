#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::user::Role;

    #[test]
    fn test_role_hierarchy() {
        assert!(Role::Admin.can_manage(&Role::Chairman));
        assert!(Role::Admin.can_manage(&Role::Secretary));
        assert!(Role::Admin.can_manage(&Role::Member));
        
        assert!(Role::Chairman.can_manage(&Role::Secretary));
        assert!(Role::Chairman.can_manage(&Role::Member));
        assert!(!Role::Chairman.can_manage(&Role::Admin));
        
        assert!(Role::Secretary.can_manage(&Role::Member));
        assert!(!Role::Secretary.can_manage(&Role::Admin));
        assert!(!Role::Secretary.can_manage(&Role::Chairman));
        
        assert!(!Role::Member.can_manage(&Role::Admin));
        assert!(!Role::Member.can_manage(&Role::Chairman));
        assert!(!Role::Member.can_manage(&Role::Secretary));
    }

    #[test]
    fn test_role_serialization() {
        assert_eq!(Role::Admin.to_string(), "admin");
        assert_eq!(Role::Chairman.to_string(), "chairman");
        assert_eq!(Role::Secretary.to_string(), "secretary");
        assert_eq!(Role::Member.to_string(), "member");
    }

    #[test]
    fn test_role_deserialization() {
        assert_eq!(Role::from_string("admin").unwrap(), Role::Admin);
        assert_eq!(Role::from_string("chairman").unwrap(), Role::Chairman);
        assert_eq!(Role::from_string("secretary").unwrap(), Role::Secretary);
        assert_eq!(Role::from_string("member").unwrap(), Role::Member);
        
        assert!(Role::from_string("invalid").is_err());
    }

    #[test]
    fn test_password_validation() {
        // Valid password
        assert!(crate::utils::password::validate_password_strength("SecurePass123!").is_ok());
        
        // Too short
        assert!(crate::utils::password::validate_password_strength("Short1!").is_err());
        
        // No uppercase
        assert!(crate::utils::password::validate_password_strength("securepass123!").is_err());
        
        // No lowercase
        assert!(crate::utils::password::validate_password_strength("SECUREPASS123!").is_err());
        
        // No digit
        assert!(crate::utils::password::validate_password_strength("SecurePass!").is_err());
        
        // No special character
        assert!(crate::utils::password::validate_password_strength("SecurePass123").is_err());
    }
} 