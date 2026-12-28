#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::response::NoContent;
use axum_autodoc::{ApiRouter, Detail};
use common::spec;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct AdminSecretCommand {
    root_password: String,
}

async fn rotate(Json(_): Json<AdminSecretCommand>) -> NoContent {
    NoContent
}

async fn health() -> NoContent {
    NoContent
}

mod users {
    pub async fn list() -> axum::response::NoContent {
        axum::response::NoContent
    }
}

mod posts {
    pub async fn list() -> axum::response::NoContent {
        axum::response::NoContent
    }
}

async fn feed() -> NoContent {
    NoContent
}

#[tokio::test]
async fn hidden_route_schemas_stay_out_of_components() {
    let app = ApiRouter::new()
        .get("/health", health)
        .post("/admin/rotate", rotate)
        .detail(&Detail::new().hide())
        .finish(());
    let s = spec(&app).await;
    assert!(s["paths"].get("/admin/rotate").is_none());
    assert!(
        s["components"]["schemas"]
            .get("AdminSecretCommand")
            .is_none(),
        "hidden route leaked its schema: {}",
        s["components"]
    );
}

#[tokio::test]
async fn explicit_operation_id_wins_over_derived_fallback() {
    let app = ApiRouter::new()
        .get("/users", users::list)
        .get("/posts", posts::list)
        .get("/feed", feed)
        .detail(&Detail::new().operation_id("getPosts"))
        .finish(());
    let s = spec(&app).await;
    assert_eq!(s["paths"]["/feed"]["get"]["operationId"], "getPosts");
}
