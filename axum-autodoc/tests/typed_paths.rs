#![cfg(feature = "extra")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::http::StatusCode;
use axum_autodoc::ApiRouter;
use axum_autodoc::routing::get;
use axum_extra::routing::TypedPath;
use common::get as get_reply;
use schemars::JsonSchema;
use serde::Deserialize;
#[cfg(not(autodoc_disabled))]
use serde_json::{Value, json};

#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/users/{id}")]
struct UserPath {
    id: u32,
}

async fn show_user(UserPath { id }: UserPath) -> String {
    format!("user {id}")
}

async fn alpha() -> &'static str {
    "a"
}

#[cfg(not(autodoc_disabled))]
fn document(router: &ApiRouter) -> Value {
    serde_json::to_value(common::document(router)).unwrap()
}

#[cfg(not(autodoc_disabled))]
#[test]
fn typed_get_documents_the_typed_paths_fields() {
    let router = ApiRouter::new().typed_get(show_user);

    let operation = &document(&router)["paths"]["/users/{id}"]["get"];

    assert_eq!(operation["operationId"], "show_user");
    assert_eq!(
        operation["parameters"],
        json!([{
            "name": "id",
            "in": "path",
            "required": true,
            "schema": { "type": "integer", "format": "uint32", "minimum": 0 }
        }])
    );
}

#[tokio::test]
async fn typed_get_serves_the_typed_path() {
    let app = ApiRouter::new().typed_get(show_user).finish(());

    let reply = get_reply(&app, "/users/7").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body, "user 7");
}

#[tokio::test]
async fn route_with_tsr_documents_the_canonical_path_only() {
    let router = ApiRouter::new().route_with_tsr("/a", get(alpha));
    #[cfg(not(autodoc_disabled))]
    {
        let paths = document(&router)["paths"].clone();
        assert!(paths.get("/a").is_some());
        assert!(paths.get("/a/").is_none());
    }
    let app = router.try_finish(()).unwrap();

    let canonical = get_reply(&app, "/a").await;
    let twin = get_reply(&app, "/a/?x=1").await;

    assert_eq!(canonical.status, StatusCode::OK);
    assert_eq!(twin.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(twin.headers["location"], "/a?x=1");
}
