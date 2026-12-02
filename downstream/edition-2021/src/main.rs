use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_autodoc::{api, api_impl, ApiRouter, DocError, OpenApi};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
    nickname: Option<String>,
}

#[derive(Serialize, JsonSchema)]
struct ErrorResponse {
    message: String,
}

#[derive(DocError)]
#[doc_error(body = ErrorResponse)]
#[allow(dead_code)]
enum ProfileError {
    /// Missing or expired access token
    #[doc_error(status = 401)]
    Unauthorized,
    /// Profile not found
    #[doc_error(status = 404)]
    NotFound,
    /// Profile store unavailable
    #[doc_error(status = 500)]
    StoreUnavailable,
}

impl IntoResponse for ProfileError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Missing or expired access token"),
            Self::NotFound => (StatusCode::NOT_FOUND, "Profile not found"),
            Self::StoreUnavailable => (StatusCode::INTERNAL_SERVER_ERROR, "Profile store unavailable"),
        };
        let body = ErrorResponse { message: message.to_string() };
        (status, Json(body)).into_response()
    }
}

#[api(tag = "Users", summary = "List users", description = "Newest first")]
async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}

#[api(summary = "Find a user")]
async fn find_user(Path(id): Path<u32>) -> Result<Json<User>, ProfileError> {
    match id {
        0 => Err(ProfileError::NotFound),
        id => Ok(Json(User { id, name: "Ann".to_string(), nickname: None })),
    }
}

struct Accounts;

#[api_impl]
impl Accounts {
    /// List the accounts
    #[api(tag = "Accounts", response(200, "All accounts"))]
    async fn list() -> Json<Vec<User>> {
        Json(Vec::new())
    }
}

fn openapi() -> OpenApi {
    OpenApi::new().title("User API").version("1.2.0").path("/openapi").spec_path("/openapi/json")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = ApiRouter::new()
        .openapi(openapi())
        .get("/accounts", Accounts::list)
        .group("/users", |users| users.tag("Users").get("/", list_users).get("/{id}", find_user))
        .try_finish(())?;

    let _ = app;
    Ok(())
}
