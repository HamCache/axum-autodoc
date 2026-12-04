#![cfg(feature = "jwt")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use common::send;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    nbf: Option<u64>,
}

#[derive(Clone)]
struct AppState {
    jwt: JwtKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}

async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

fn keys() -> JwtKeys {
    JwtKeys::hs256(b"a secret of at least 32 bytes long").unwrap()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

async fn status_with_nbf(nbf: Option<u64>) -> (StatusCode, serde_json::Value) {
    let token = keys()
        .sign(&Claims {
            sub: "ann".into(),
            exp: 4_102_444_800,
            nbf,
        })
        .unwrap();
    let app = ApiRouter::new()
        .get("/me", me)
        .finish(AppState { jwt: keys() });
    let request = Request::get("/me")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let reply = send(&app, request).await;
    (reply.status, reply.json())
}

#[tokio::test]
async fn rejects_a_token_whose_nbf_is_far_in_the_future() {
    let (status, body) = status_with_nbf(Some(now() + 3600)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "unauthorized");
    assert_eq!(body["issues"][0]["message"], "invalid token");
}

#[tokio::test]
async fn rejects_a_token_whose_nbf_is_past_the_leeway() {
    let (status, _) = status_with_nbf(Some(now() + 120)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn accepts_a_token_whose_nbf_is_within_the_leeway() {
    let (status, body) = status_with_nbf(Some(now() + 30)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ann");
}

#[tokio::test]
async fn accepts_a_token_whose_nbf_has_passed() {
    let (status, _) = status_with_nbf(Some(now() - 3600)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn accepts_a_token_with_no_nbf() {
    let (status, _) = status_with_nbf(None).await;
    assert_eq!(status, StatusCode::OK);
}
