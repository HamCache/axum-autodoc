#![cfg(feature = "jwt")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use common::{PinDocument, send};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    role: String,
    exp: u64,
}

#[derive(Serialize)]
struct NoRole {
    sub: String,
    exp: u64,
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
    JwtKeys::hs256(b"test-secret").unwrap()
}

async fn call(token: &str) -> common::Reply {
    let app = ApiRouter::new()
        .get("/me", me)
        .pinned()
        .finish(AppState { jwt: keys() });
    let request = Request::get("/me")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    send(&app, request).await
}

#[tokio::test]
async fn rejected_token_bodies_do_not_echo_verifier_internals() {
    let expired = keys()
        .sign(&Claims {
            sub: "ann".into(),
            role: "admin".into(),
            exp: 1,
        })
        .unwrap();
    let wrong_key = JwtKeys::hs256(b"other")
        .unwrap()
        .sign(&Claims {
            sub: "ann".into(),
            role: "admin".into(),
            exp: 4_102_444_800,
        })
        .unwrap();
    let missing_claim = keys()
        .sign(&NoRole {
            sub: "ann".into(),
            exp: 4_102_444_800,
        })
        .unwrap();
    let mut messages = Vec::new();
    for token in [expired, wrong_key, missing_claim] {
        let reply = call(&token).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        messages.push(
            reply.json()["issues"][0]["message"]
                .as_str()
                .unwrap()
                .to_string(),
        );
    }
    assert_eq!(messages[0], messages[1], "bodies differ: {messages:?}");
    assert_eq!(messages[1], messages[2], "bodies differ: {messages:?}");
}
