// Run: `cargo run -p axum-autodoc --example mounted`, then open http://127.0.0.1:3009/api/openapi
use axum::routing::get;
use axum::{Json, Router};
use axum_autodoc::{ApiRouter, OpenApi};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: &'static str,
}

async fn list_users() -> Json<Vec<User>> {
    Json(vec![User { id: 1, name: "Ann" }])
}

fn app() -> Result<Router, Box<dyn std::error::Error>> {
    let api = ApiRouter::new()
        .openapi(OpenApi::new().title("Users").server("/api"))
        .get("/users", list_users)
        .try_finish(())?;
    Ok(Router::new()
        .route("/", get(|| async { "home" }))
        .nest("/api", api))
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3009").await?;
    println!("docs page: http://127.0.0.1:3009/api/openapi");
    println!("document: http://127.0.0.1:3009/api/openapi/json");
    println!("GET /api/users: http://127.0.0.1:3009/api/users");
    axum::serve(listener, app).await?;
    Ok(())
}
