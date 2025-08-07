use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateUser {
    #[validate(length(min = 3, max = 50, message = "Username must be between 3 and 50 characters"))]
    pub username: String,
    
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    
    #[validate(length(min = 8, max = 128, message = "Password must be between 8 and 128 characters"))]
    pub password: String,
    
    #[serde(default = "default_role")]
    pub role: Role,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateUser {
    #[validate(length(min = 3, max = 50, message = "Username must be between 3 and 50 characters"))]
    pub username: Option<String>,
    
    #[validate(email(message = "Invalid email format"))]
    pub email: Option<String>,
    
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateUserRole {
    pub role: Role,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Role {
    Admin,
    Chairman,
    Secretary,
    Member,
}

impl Role {
    pub fn to_string(&self) -> String {
        match self {
            Role::Admin => "admin".to_string(),
            Role::Chairman => "chairman".to_string(),
            Role::Secretary => "secretary".to_string(),
            Role::Member => "member".to_string(),
        }
    }

    pub fn from_string(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "admin" => Ok(Role::Admin),
            "chairman" => Ok(Role::Chairman),
            "secretary" => Ok(Role::Secretary),
            "member" => Ok(Role::Member),
            _ => Err(format!("Invalid role: {}", s)),
        }
    }

    pub fn get_hierarchy_level(&self) -> u8 {
        match self {
            Role::Admin => 4,
            Role::Chairman => 3,
            Role::Secretary => 2,
            Role::Member => 1,
        }
    }

    pub fn can_manage(&self, target_role: &Role) -> bool {
        self.get_hierarchy_level() > target_role.get_hierarchy_level()
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

fn default_role() -> Role {
    Role::Member
}

impl User {
    pub fn get_role(&self) -> Result<Role, String> {
        Role::from_string(&self.role)
    }

    pub fn has_role(&self, role: &Role) -> bool {
        self.get_role().map(|r| r == *role).unwrap_or(false)
    }

    pub fn can_manage_user(&self, target_user: &User) -> bool {
        let current_role = self.get_role().unwrap_or(Role::Member);
        let target_role = target_user.get_role().unwrap_or(Role::Member);
        current_role.can_manage(&target_role)
    }
} 