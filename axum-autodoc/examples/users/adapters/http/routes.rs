use super::handlers::{create_user, delete_user, find_user, health, issue_token, list_users};
use super::state::AppState;
use axum::Router;
use axum_autodoc::{ApiRouter, OpenApi};

pub fn router(state: AppState, export_ts: Option<&str>) -> Router {
    let mut openapi = OpenApi::new()
        .title("User API")
        .version("1.0.0")
        .description("Example service built with axum-autodoc")
        .license("MIT")
        .server("http://localhost:3000")
        .tag("Users", "User management")
        .tag("Auth", "Access tokens");
    if let Some(target) = export_ts {
        openapi = openapi.export_ts(target);
    }

    ApiRouter::new()
        .openapi(openapi)
        .get("/health", health)
        .post("/auth/token", issue_token)
        .group("/users", |users| {
            users
                .tag("Users")
                .get("/", list_users)
                .post("/", create_user)
                .get("/{id}", find_user)
                .delete("/{id}", delete_user)
        })
        .finish(state)
}
