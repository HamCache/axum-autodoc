#![cfg(feature = "jwt")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{HeaderValue, Request, StatusCode};
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use common::send;
#[cfg(not(autodoc_disabled))]
use common::{get, spec, status_codes};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Claims {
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

async fn maybe(auth: Option<Auth<Claims>>) -> Json<Option<String>> {
    Json(auth.map(|Auth(claims)| claims.sub))
}

#[cfg(not(autodoc_disabled))]
async fn maybe_then_me(_maybe: Option<Auth<Claims>>, Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

#[cfg(not(autodoc_disabled))]
async fn me_then_maybe(Auth(claims): Auth<Claims>, _maybe: Option<Auth<Claims>>) -> Json<String> {
    Json(claims.sub)
}

#[cfg(not(autodoc_disabled))]
fn mixed_app() -> axum::Router {
    ApiRouter::new()
        .get("/maybe-then-me", maybe_then_me)
        .get("/me-then-maybe", me_then_maybe)
        .finish(AppState { jwt: keys() })
}

async fn public() -> &'static str {
    "hi"
}

fn keys() -> JwtKeys {
    JwtKeys::hs256(b"test-secret").unwrap()
}

fn app() -> axum::Router {
    ApiRouter::new()
        .get("/me", me)
        .get("/public", public)
        .get("/maybe", maybe)
        .finish(AppState { jwt: keys() })
}

async fn call(token: Option<&str>) -> common::Reply {
    let mut request = Request::get("/me");
    if let Some(token) = token {
        request = request.header("authorization", token);
    }
    send(&app(), request.body(Body::empty()).unwrap()).await
}

#[tokio::test]
async fn accepts_valid_tokens() {
    let token = keys()
        .sign(&Claims {
            sub: "ann".into(),
            exp: 4_102_444_800,
        })
        .unwrap();
    let reply = call(Some(&format!("Bearer {token}"))).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), "ann");
}

#[tokio::test]
async fn rejects_missing_tokens() {
    let reply = call(None).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.headers["www-authenticate"], "Bearer");
    assert_eq!(reply.json()["error"], "unauthorized");
}

#[tokio::test]
async fn rejects_invalid_and_expired_tokens() {
    assert_eq!(
        call(Some("Bearer nope")).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(Some("Basic abc")).await.status,
        StatusCode::UNAUTHORIZED
    );
    let expired = keys()
        .sign(&Claims {
            sub: "ann".into(),
            exp: 1,
        })
        .unwrap();
    let reply = call(Some(&format!("Bearer {expired}"))).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn optional_auth_accepts_anonymous_and_rejects_bad_tokens() {
    let anonymous = send(&app(), Request::get("/maybe").body(Body::empty()).unwrap()).await;
    assert_eq!(anonymous.json(), serde_json::Value::Null);
    let bad = Request::get("/maybe")
        .header("authorization", "Bearer nope")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app(), bad).await.status, StatusCode::UNAUTHORIZED);
    let basic = Request::get("/maybe")
        .header("authorization", "Basic YW5uOnNlY3JldA==")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app(), basic).await.json(), serde_json::Value::Null);
}

fn with_raw_authorization(path: &str, value: &[u8]) -> Request<Body> {
    let mut request = Request::get(path).body(Body::empty()).unwrap();
    request
        .headers_mut()
        .insert("authorization", HeaderValue::from_bytes(value).unwrap());
    request
}

#[tokio::test]
async fn optional_auth_refuses_a_non_ascii_bearer_header() {
    let request = with_raw_authorization("/maybe", b"Bearer caf\xe9");
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.headers["www-authenticate"], "Bearer");
    let request = with_raw_authorization("/maybe", b"bEaReR \xff\xfe");
    assert_eq!(send(&app(), request).await.status, StatusCode::UNAUTHORIZED);
    let required = with_raw_authorization("/me", b"Bearer caf\xe9");
    let required = send(&app(), required).await;
    assert_eq!(required.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn optional_auth_keeps_a_non_ascii_header_without_the_bearer_scheme_anonymous() {
    for value in [&b"Basic caf\xe9"[..], b"\xff\xfe", b"Bearercaf\xe9"] {
        let reply = send(&app(), with_raw_authorization("/maybe", value)).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.json(), serde_json::Value::Null);
    }
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_optional_security() {
    let s = spec(&app()).await;
    assert_eq!(
        s["paths"]["/maybe"]["get"]["security"],
        serde_json::json!([{}, {"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_a_required_auth_after_an_optional_one_as_required() {
    let s = spec(&mixed_app()).await;
    assert_eq!(
        s["paths"]["/maybe-then-me"]["get"]["security"],
        serde_json::json!([{"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_a_required_auth_before_an_optional_one_as_required() {
    let s = spec(&mixed_app()).await;
    assert_eq!(
        s["paths"]["/me-then-maybe"]["get"]["security"],
        serde_json::json!([{"bearerAuth": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_security() {
    let s = spec(&app()).await;
    assert_eq!(
        s["components"]["securitySchemes"]["bearerAuth"],
        serde_json::json!({"type": "http", "scheme": "bearer", "bearerFormat": "JWT"})
    );
    let me = &s["paths"]["/me"]["get"];
    assert_eq!(me["security"], serde_json::json!([{"bearerAuth": []}]));
    assert_eq!(status_codes(me), vec!["200", "401"]);
    assert_eq!(
        s["paths"]["/public"]["get"]["security"],
        serde_json::json!([])
    );
    assert_eq!(get(&app(), "/public").await.status, StatusCode::OK);
}
