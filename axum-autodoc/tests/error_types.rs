#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum_autodoc::ApiRouter;
use common::get;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use std::borrow::Cow;

#[derive(Serialize, Deserialize, JsonSchema)]
struct User {
    name: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct ApiError {
    message: String,
}

#[derive(JsonSchema)]
struct Unserializable;

impl Serialize for Unserializable {
    fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("refused"))
    }
}

fn user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

async fn succeeds<E: IntoResponse>() -> Result<Json<User>, E> {
    Ok(user())
}

async fn axum_result() -> axum::response::Result<Json<User>> {
    Ok(user())
}

async fn unserializable_error() -> Result<Json<User>, Json<Unserializable>> {
    Err(Json(Unserializable))
}

fn responses(router: &ApiRouter) -> Value {
    let document = serde_json::to_value(router.document()).unwrap();
    document["paths"]["/x"]["get"]["responses"].clone()
}

fn keys(responses: &Value) -> Vec<String> {
    responses.as_object().unwrap().keys().cloned().collect()
}

fn schema_ref(name: &str) -> Value {
    json!({"$ref": format!("#/components/schemas/{name}")})
}

fn assert_rejection(router: &ApiRouter, statuses: &[&str]) {
    let responses = responses(router);
    let mut expected = vec!["200"];
    expected.extend_from_slice(statuses);

    assert_eq!(keys(&responses), expected);
    for status in statuses {
        assert_eq!(
            responses[*status]["content"],
            json!({"text/plain": {"schema": {"type": "string"}}}),
            "{status}"
        );
    }
}

#[test]
fn axum_result_documents_default() {
    let responses = responses(&ApiRouter::new().get("/x", axum_result));

    assert_eq!(keys(&responses), ["200", "default"]);
    assert_eq!(
        responses["200"]["content"],
        json!({"application/json": {"schema": schema_ref("User")}})
    );
    assert!(responses["default"].get("content").is_none());
}

#[test]
fn text_error_is_200_text_plain() {
    for router in [
        ApiRouter::new().get("/x", succeeds::<String>),
        ApiRouter::new().get("/x", succeeds::<&'static str>),
        ApiRouter::new().get("/x", succeeds::<Box<str>>),
        ApiRouter::new().get("/x", succeeds::<Cow<'static, str>>),
    ] {
        let responses = responses(&router);
        assert_eq!(keys(&responses), ["200"]);
        assert_eq!(
            responses["200"]["content"],
            json!({
                "application/json": {"schema": schema_ref("User")},
                "text/plain": {"schema": {"type": "string"}},
            })
        );
    }
}

#[test]
fn json_error_is_200() {
    let responses = responses(&ApiRouter::new().get("/x", succeeds::<Json<ApiError>>));

    assert_eq!(keys(&responses), ["200"]);
    assert_eq!(
        responses["200"]["content"],
        json!({"application/json": {"schema": {"oneOf": [schema_ref("User"), schema_ref("ApiError")]}}})
    );
}

#[tokio::test]
async fn json_serialization_failure_stays_undocumented() {
    let documented = responses(&ApiRouter::new().get("/x", unserializable_error));
    let app = ApiRouter::new().get("/x", unserializable_error).finish(());
    let reply = get(&app, "/x").await;

    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        reply.headers["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/plain")
    );
    assert_eq!(keys(&documented), ["200"]);
    assert_eq!(
        documented["200"]["content"],
        json!({"application/json": {"schema": {"oneOf": [
            schema_ref("User"),
            schema_ref("Unserializable"),
        ]}}})
    );
}

#[test]
fn rejection_status_sets_json_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<JsonRejection>),
        &["400", "413", "415", "422"],
    );
}

#[test]
fn rejection_status_sets_form_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<FormRejection>),
        &["400", "413", "415", "422"],
    );
}

#[test]
fn rejection_status_sets_raw_form_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<RawFormRejection>),
        &["400", "413", "415"],
    );
}

#[test]
fn rejection_status_sets_query_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<QueryRejection>),
        &["400"],
    );
}

#[test]
fn rejection_status_sets_path_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<PathRejection>),
        &["400", "500"],
    );
}

#[test]
fn rejection_status_sets_raw_path_params_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<RawPathParamsRejection>),
        &["400", "500"],
    );
}

#[test]
fn rejection_status_sets_bytes_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<BytesRejection>),
        &["400", "413"],
    );
}

#[test]
fn rejection_status_sets_string_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<StringRejection>),
        &["400", "413"],
    );
}

#[test]
fn rejection_status_sets_extension_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<ExtensionRejection>),
        &["500"],
    );
}

#[test]
fn rejection_status_sets_matched_path_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<MatchedPathRejection>),
        &["500"],
    );
}

#[test]
fn rejection_status_sets_nested_path_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<NestedPathRejection>),
        &["500"],
    );
}

#[cfg(feature = "multipart")]
#[test]
fn rejection_status_sets_multipart_rejection() {
    assert_rejection(
        &ApiRouter::new().get(
            "/x",
            succeeds::<axum::extract::multipart::MultipartRejection>,
        ),
        &["400"],
    );
}

#[cfg(feature = "multipart")]
#[test]
fn rejection_status_sets_multipart_error() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<axum::extract::multipart::MultipartError>),
        &["400", "413", "500"],
    );
}

#[cfg(feature = "extra")]
#[test]
fn rejection_status_sets_typed_header_rejection() {
    assert_rejection(
        &ApiRouter::new().get(
            "/x",
            succeeds::<axum_extra::typed_header::TypedHeaderRejection>,
        ),
        &["400"],
    );
}

#[cfg(feature = "extra")]
#[test]
fn rejection_status_sets_extra_query_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<axum_extra::extract::QueryRejection>),
        &["400"],
    );
}

#[cfg(feature = "extra")]
#[test]
fn rejection_status_sets_optional_query_rejection() {
    assert_rejection(
        &ApiRouter::new().get(
            "/x",
            succeeds::<axum_extra::extract::OptionalQueryRejection>,
        ),
        &["400"],
    );
}

#[cfg(feature = "extra")]
#[test]
fn rejection_status_sets_extra_form_rejection() {
    assert_rejection(
        &ApiRouter::new().get("/x", succeeds::<axum_extra::extract::FormRejection>),
        &["400", "413", "415", "422"],
    );
}
