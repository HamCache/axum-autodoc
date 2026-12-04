// Run: `cargo run -p axum-autodoc --example hello`, then open http://localhost:3000/openapi
use axum::{Json, extract::Path};
use axum_autodoc::ApiRouter;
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

async fn get_user(Path(id): Path<u32>) -> Json<User> {
    Json(User { id, name: "Ann" })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = ApiRouter::new()
        .get("/users", list_users)
        .get("/users/{id}", get_user)
        .finish(());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
