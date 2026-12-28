#![deny(deprecated)]

use axum_autodoc::{ApiRouter, Method};

async fn health() -> &'static str {
    "ok"
}

fn main() {
    let _ = ApiRouter::<()>::new().route_method(Method::Get, "/health", health);
}
