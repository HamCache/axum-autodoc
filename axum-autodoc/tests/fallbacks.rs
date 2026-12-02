mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum_autodoc::ApiRouter;
use common::{get, send};

async fn list() -> &'static str {
    "pets"
}

async fn wrong_method() -> (StatusCode, &'static str) {
    (StatusCode::IM_A_TEAPOT, "wrong method")
}

async fn missing() -> (StatusCode, &'static str) {
    (StatusCode::GONE, "custom fallback")
}

#[tokio::test]
async fn method_not_allowed_fallback_is_served() {
    let app = ApiRouter::new()
        .get("/pets", list)
        .method_not_allowed_fallback(wrong_method)
        .finish(());
    let reply = send(&app, Request::post("/pets").body(Body::empty()).unwrap()).await;
    assert_eq!(reply.status, StatusCode::IM_A_TEAPOT);
    assert_eq!(reply.body, "wrong method");
    assert_eq!(get(&app, "/pets").await.body, "pets");
}

#[tokio::test]
async fn reset_fallback_is_served() {
    let custom = ApiRouter::new()
        .get("/pets", list)
        .fallback(missing)
        .finish(());
    let reply = get(&custom, "/nowhere").await;
    assert_eq!(reply.status, StatusCode::GONE);
    assert_eq!(reply.body, "custom fallback");

    let reset = ApiRouter::new()
        .get("/pets", list)
        .fallback(missing)
        .reset_fallback()
        .finish(());
    let reply = get(&reset, "/nowhere").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.body, "");
}
