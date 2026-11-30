#![allow(clippy::unwrap_used)]

use super::{api, AppState};
use crate::adapters::InMemoryUserRepo;
use crate::application::UserService;
use axum::http::StatusCode;
use axum_autodoc::{JwtKeys, TestClient};
use serde_json::{json, Value};
use std::sync::Arc;

fn client() -> TestClient {
    let state = AppState::new(
        UserService::new(Arc::new(InMemoryUserRepo::default())),
        JwtKeys::hs256(b"test-secret").unwrap(),
    );
    api(None).test_client(state)
}

#[tokio::test]
async fn creates_and_finds_a_user() {
    let client = client();

    let created = client
        .post("/users")
        .json(&json!({ "name": "Ann", "email": "ann@example.com" }))
        .send()
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let id = created.json::<Value>()["id"].as_str().unwrap().to_string();

    let found = client.get(&format!("/users/{id}")).send().await;
    assert_eq!(found.status(), StatusCode::OK);
    assert_eq!(found.json::<Value>()["email"], "ann@example.com");
}

#[tokio::test]
async fn rejects_an_invalid_body_with_every_issue() {
    let rejected = client()
        .post("/users")
        .json(&json!({ "name": "", "email": "nope" }))
        .send()
        .await;
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        rejected.json::<Value>()["issues"].as_array().unwrap().len(),
        2
    );
}

#[tokio::test]
async fn deleting_needs_a_token() {
    let client = client();
    let path = "/users/6f0c6d6e-0000-4000-8000-000000000000";

    assert_eq!(
        client.delete(path).send().await.status(),
        StatusCode::UNAUTHORIZED
    );

    let token = client
        .post("/auth/token")
        .json(&json!({ "name": "admin" }))
        .send()
        .await
        .json::<Value>()["token"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        client.delete(path).bearer(&token).send().await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn reads_the_session_from_headers_and_cookies() {
    let reply = client()
        .get("/session")
        .header("x-request-id", "req-12345")
        .header("cookie", "sid=abcdef123; theme=2")
        .send()
        .await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.json::<Value>()["sid"], "abcdef123");
    assert_eq!(reply.json::<Value>()["request_id"], "req-12345");
}
