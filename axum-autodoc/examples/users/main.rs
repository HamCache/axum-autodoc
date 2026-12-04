// Run: `cargo run -p axum-autodoc --example users --all-features`, then open http://localhost:3000/openapi (the environment variables PORT, JWT_SECRET, OPENAPI_VERSION and EXPORT_TS set the port, the secret, the OpenAPI version and where the TypeScript client is written)
mod adapters;
mod application;
mod domain;

use adapters::InMemoryUserRepo;
use adapters::http::{AppState, router};
use application::UserService;
use axum_autodoc::JwtKeys;
use std::sync::Arc;

#[tokio::main]
#[allow(clippy::expect_used)]
async fn main() {
    let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "change-me".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let export = std::env::var("EXPORT_TS").unwrap_or_else(|_| "web/api.ts".to_string());

    let state = AppState::new(
        UserService::new(Arc::new(InMemoryUserRepo::default())),
        JwtKeys::hs256(secret.as_bytes()).expect("JWT_SECRET must not be empty"),
    );
    let app = router(state, Some(&export));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("port must be free");
    eprintln!("listening on http://localhost:{port}");
    if axum_autodoc::ENABLED {
        eprintln!("docs at http://localhost:{port}/openapi");
    }
    axum::serve(listener, app).await.expect("server failed");
}
