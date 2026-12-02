use crate::domain::User;
use axum_autodoc::File;
use chrono::{DateTime, Utc};
use garde::Validate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct UserResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id.0,
            name: user.name.as_str().to_string(),
            email: user.email.as_str().to_string(),
            created_at: user.created_at,
        }
    }
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct CreateUserRequest {
    #[garde(length(min = 1, max = 50))]
    pub name: String,
    #[garde(email)]
    pub email: String,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct ListUsersQuery {
    #[garde(range(min = 1))]
    pub page: Option<u32>,
    #[garde(range(min = 1, max = 100))]
    pub size: Option<u32>,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct UserPath {
    #[garde(skip)]
    pub id: Uuid,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct TokenRequest {
    #[garde(length(min = 1))]
    pub name: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct NewAvatar {
    #[garde(skip)]
    pub image: File,
    #[garde(length(max = 100))]
    pub caption: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AvatarResponse {
    pub bytes: usize,
    pub content_type: Option<String>,
    pub caption: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UserEvent {
    Created { user: UserResponse },
    Deleted { id: Uuid },
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ChatIn {
    pub text: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ChatOut {
    pub number: u32,
    pub text: String,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct ClientInfo {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 8))]
    pub request_id: String,
    #[serde(rename = "x-retries")]
    #[garde(range(max = 5))]
    pub retries: Option<u8>,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct Session {
    #[garde(length(min = 8))]
    pub sid: String,
    #[garde(range(min = 1))]
    pub theme: Option<u32>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SessionResponse {
    pub sid: String,
    pub theme: u32,
    pub request_id: String,
    pub retries: u8,
}
