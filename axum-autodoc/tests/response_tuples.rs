#![cfg(all(feature = "extra", not(autodoc_disabled)))]
#![allow(clippy::unwrap_used, clippy::type_complexity)]

use axum::Json;
use axum::extract::Extension;
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderMap, HeaderName, Response, StatusCode};
use axum_autodoc::ApiRouter;
use axum_extra::TypedHeader;
use axum_extra::extract::cookie::CookieJar;
use axum_extra::headers::ETag;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize, JsonSchema)]
struct User {
    name: String,
}

fn user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

fn etag() -> TypedHeader<ETag> {
    TypedHeader("\"v1\"".parse().unwrap())
}

fn map() -> HeaderMap {
    HeaderMap::new()
}

fn parts() -> Parts {
    Response::new(()).into_parts().0
}

async fn five_parts() -> (
    HeaderMap,
    HeaderMap,
    [(HeaderName, &'static str); 1],
    Extension<u8>,
    TypedHeader<ETag>,
    Json<User>,
) {
    (
        map(),
        map(),
        [(HeaderName::from_static("x-five"), "5")],
        Extension(5),
        etag(),
        user(),
    )
}

async fn sixteen_parts() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    CookieJar,
    TypedHeader<ETag>,
    Json<User>,
) {
    (
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        CookieJar::new(),
        etag(),
        user(),
    )
}

async fn status_sixteen_parts() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    CookieJar,
    TypedHeader<ETag>,
    Json<User>,
) {
    (
        StatusCode::CREATED,
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        CookieJar::new(),
        etag(),
        user(),
    )
}

async fn parts_sixteen_parts() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    CookieJar,
    TypedHeader<ETag>,
    Json<User>,
) {
    (
        parts(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        CookieJar::new(),
        etag(),
        user(),
    )
}

async fn template_sixteen_parts() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    CookieJar,
    TypedHeader<ETag>,
    Json<User>,
) {
    (
        Response::new(()),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        map(),
        CookieJar::new(),
        etag(),
        user(),
    )
}

async fn parts_lead() -> (Parts, Json<User>) {
    (parts(), user())
}

async fn template_lead() -> (Response<()>, Json<User>) {
    (Response::new(()), user())
}

async fn body_alone() -> (Json<User>,) {
    (user(),)
}

async fn optional_part() -> (Option<TypedHeader<ETag>>, Json<User>) {
    (Some(etag()), user())
}

async fn nested_part() -> ((TypedHeader<ETag>, Extension<u8>), Json<User>) {
    ((etag(), Extension(1)), user())
}

async fn empty_part() -> ((), Json<User>) {
    ((), user())
}

async fn extensions_part() -> (Extensions, Json<User>) {
    (Extensions::new(), user())
}

async fn mixed_parts() -> ((), ((), TypedHeader<ETag>), Extensions, Json<User>) {
    ((), ((), etag()), Extensions::new(), user())
}

fn api() -> ApiRouter {
    ApiRouter::new()
        .get("/five", five_parts)
        .get("/sixteen", sixteen_parts)
        .get("/status-sixteen", status_sixteen_parts)
        .get("/parts-sixteen", parts_sixteen_parts)
        .get("/template-sixteen", template_sixteen_parts)
        .get("/optional", optional_part)
        .get("/nested", nested_part)
        .get("/empty", empty_part)
        .get("/extensions", extensions_part)
        .get("/mixed", mixed_parts)
        .get("/parts-lead", parts_lead)
        .get("/template-lead", template_lead)
        .get("/body-alone", body_alone)
}

fn responses(path: &str) -> Value {
    let document = serde_json::to_value(api().document()).unwrap();
    document["paths"][path]["get"]["responses"].clone()
}

fn keys(path: &str) -> Vec<String> {
    responses(path)
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

fn user_content() -> Value {
    json!({"application/json": {"schema": {"$ref": "#/components/schemas/User"}}})
}

fn required_etag() -> Value {
    json!({"required": true, "schema": {"type": "string"}})
}

#[test]
fn tuples_up_to_sixteen_parts_are_documented() {
    let sixteen_headers = json!({
        "Set-Cookie": {"schema": {"type": "string"}},
        "etag": required_etag(),
    });
    for (path, status, headers) in [
        ("/five", "200", json!({"etag": required_etag()})),
        ("/sixteen", "200", sixteen_headers.clone()),
        ("/status-sixteen", "default", sixteen_headers.clone()),
        ("/parts-sixteen", "default", sixteen_headers.clone()),
        ("/template-sixteen", "default", sixteen_headers),
        ("/parts-lead", "default", Value::Null),
        ("/template-lead", "default", Value::Null),
        ("/body-alone", "200", Value::Null),
    ] {
        assert_eq!(keys(path), [status], "{path}");
        let response = &responses(path)[status];
        assert_eq!(response["headers"], headers, "{path}");
        assert_eq!(response["content"], user_content(), "{path}");
    }
}

#[test]
fn an_option_part_documents_an_optional_header() {
    let response = &responses("/optional")["200"];

    assert_eq!(
        response["headers"],
        json!({"etag": {"schema": {"type": "string"}}})
    );
    assert_eq!(response["content"], user_content());
}

#[test]
fn nested_and_empty_parts() {
    for (path, headers) in [
        ("/nested", Some(json!({"etag": required_etag()}))),
        ("/mixed", Some(json!({"etag": required_etag()}))),
        ("/empty", None),
        ("/extensions", None),
    ] {
        assert_eq!(keys(path), ["200"], "{path}");
        let response = &responses(path)["200"];
        assert_eq!(response.get("headers").cloned(), headers, "{path}");
        assert_eq!(response["content"], user_content(), "{path}");
    }
}
