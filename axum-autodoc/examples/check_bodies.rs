// Run: `cargo run -p axum-autodoc --example check_bodies --features check-bodies`; it checks one body that matches its schema and one that does not, prints the message of the second and exits, serving nothing
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, Documented};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

async fn find_user(Path(id): Path<u32>) -> Json<User> {
    Json(User {
        id,
        name: "Ann".to_string(),
    })
}

async fn legacy_user(Path(id): Path<u32>) -> Documented<Response, Json<User>> {
    let from_the_old_service = json!({ "id": id, "full_name": "Ann" });
    Documented::new(Json(from_the_old_service).into_response())
}

fn app() -> ApiRouter {
    ApiRouter::new()
        .get("/users/{id}", find_user)
        .get("/legacy/users/{id}", legacy_user)
}

#[tokio::test]
async fn users_match_the_document() {
    let client = app().test_client(()).check_bodies();

    let found = client.get("/users/7").send().await;
    assert_eq!(found.status(), StatusCode::OK);
}

#[tokio::main]
async fn main() {
    let client = app().test_client(()).check_bodies();

    let found = client.get("/users/7").send().await;
    assert_eq!(found.status(), StatusCode::OK);
    eprintln!("GET /users/7 matches its schema: {}", found.text());

    let legacy = tokio::spawn(async move { client.get("/legacy/users/7").send().await.text() });
    match legacy.await {
        Ok(body) => eprintln!("GET /legacy/users/7 is not checked: {body}"),
        Err(_) => eprintln!("GET /legacy/users/7 panicked with the message above"),
    }
}
