#![allow(clippy::unwrap_used)]

mod common;

use axum::extract::Request;
use axum::http::StatusCode;
use axum_autodoc::ApiRouter;
use common::{PinDocument, get};
use std::convert::Infallible;
use tower::service_fn;

#[tokio::test]
async fn route_service_in_group_takes_the_group_prefix() {
    let app = ApiRouter::new()
        .group("/api", |r| {
            r.route_service(
                "/health",
                service_fn(|_: Request| async { Ok::<_, Infallible>("healthy") }),
            )
        })
        .pinned()
        .finish(());

    let reply = get(&app, "/api/health").await;

    assert_eq!(reply.status, StatusCode::OK, "GET /api/health");
    assert_eq!(reply.body, "healthy");
}

#[tokio::test]
async fn nest_service_in_group_takes_the_group_prefix() {
    let app = ApiRouter::new()
        .group("/api", |r| {
            r.nest_service(
                "/static",
                service_fn(|_: Request| async { Ok::<_, Infallible>("static file") }),
            )
        })
        .pinned()
        .finish(());

    let reply = get(&app, "/api/static/app.css").await;

    assert_eq!(reply.status, StatusCode::OK, "GET /api/static/app.css");
    assert_eq!(reply.body, "static file");
}
