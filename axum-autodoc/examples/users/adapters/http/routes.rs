use super::handlers::{
    chat, create_user, delete_user, find_user, health, issue_token, list_users, session,
    upload_avatar, user_events,
};
use super::state::AppState;
use axum::Router;
use axum_autodoc::{ApiRouter, Method, OpenApi};

#[allow(clippy::expect_used)]
pub fn api(export_ts: Option<&str>) -> ApiRouter<AppState> {
    let mut openapi = OpenApi::new()
        .title("User API")
        .version("1.0.0")
        .description("Example service built with axum-autodoc")
        .license("MIT")
        .server("http://localhost:3000")
        .tag("Users", "User management")
        .tag("Auth", "Access tokens");
    if let Ok(version) = std::env::var("OPENAPI_VERSION") {
        let version = version
            .parse()
            .expect("OPENAPI_VERSION must be 3.0, 3.1 or 3.2");
        openapi = openapi.spec_version(version);
    }
    if let Some(target) = export_ts {
        openapi = openapi.export_ts(target);
    }

    ApiRouter::new()
        .openapi(openapi)
        .route_method(Method::Get, "/health", health)
        .merge(auth())
        .get("/session", session)
        .get("/chat", chat)
        .nest("/users", users())
}

fn auth() -> ApiRouter<AppState> {
    ApiRouter::new().post("/auth/token", issue_token)
}

fn users() -> ApiRouter<AppState> {
    ApiRouter::new()
        .tag("Users")
        .get("/", list_users)
        .post("/", create_user)
        .get("/events", user_events)
        .get("/{id}", find_user)
        .delete("/{id}", delete_user)
        .post("/{id}/avatar", upload_avatar)
}

pub fn router(state: AppState, export_ts: Option<&str>) -> Router {
    api(export_ts).finish(state)
}
