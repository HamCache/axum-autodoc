#![cfg(not(autodoc_disabled))]

mod common;

use axum::body::Body;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_autodoc::openapi::{self, Document, Json, MediaType, Parameter};
use axum_autodoc::{ApiRouter, DocContext, DocInput, DocOutput, Method};
use common::send;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::future::{Future, ready};

fn as_version(mut document: Document, version: &str) -> Value {
    document.openapi = version.to_string();
    serde_json::to_value(&document).unwrap_or_default()
}

fn typed(name: &str) -> Json {
    Json::object([("type", Json::string(name))])
}

async fn tunnel() {}

#[tokio::test]
async fn connect_documented_through_additional_operations_under_3_2_only() {
    let router = ApiRouter::new().route_method(Method::Connect, "/tunnel", tunnel);
    let document = common::document(&router);
    let app = router.finish(());

    let current = as_version(document.clone(), "3.2.0");
    let reply = send(
        &app,
        Request::builder()
            .method("CONNECT")
            .uri("/tunnel")
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    let item = &current["paths"]["/tunnel"];
    assert_eq!(
        item["additionalOperations"]["CONNECT"]["responses"]["200"]["description"],
        "OK"
    );
    assert!(item.get("connect").is_none());
    for version in ["3.1.1", "3.0.3"] {
        assert_eq!(
            as_version(document.clone(), version)["paths"]["/tunnel"],
            json!({}),
            "{version}"
        );
    }
    assert_eq!(reply.status, StatusCode::OK);
}

struct SessionCookie;

impl<S: Send + Sync> FromRequestParts<S> for SessionCookie {
    type Rejection = Infallible;

    fn from_request_parts(
        _parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(Ok(Self))
    }
}

impl DocInput for SessionCookie {
    fn describe(cx: &mut DocContext<'_>) {
        cx.operation()
            .add_parameter(Parameter::cookie("session", typed("string"), true));
    }
}

async fn profile(_session: SessionCookie) -> &'static str {
    "profile"
}

#[test]
fn cookie_style_only_under_3_2() {
    let document = common::document(&ApiRouter::<()>::new().get("/profile", profile));
    let parameter = |version| {
        as_version(document.clone(), version)["paths"]["/profile"]["get"]["parameters"][0].clone()
    };

    assert_eq!(
        parameter("3.2.0"),
        json!({
            "name": "session",
            "in": "cookie",
            "required": true,
            "style": "cookie",
            "schema": {"type": "string"}
        })
    );
    for version in ["3.1.1", "3.0.3"] {
        assert!(parameter(version).get("style").is_none(), "{version}");
        assert_eq!(parameter(version)["in"], "cookie", "{version}");
    }
}

const LINES: &str = "application/jsonl; charset=utf-8";

struct Lines;

impl IntoResponse for Lines {
    fn into_response(self) -> Response {
        ([("content-type", LINES)], "{\"n\":1}\n").into_response()
    }
}

impl DocOutput for Lines {
    fn describe(cx: &mut DocContext<'_>) {
        let media = MediaType::new(typed("string")).with_item_schema(typed("integer"));
        let mut response = openapi::Response::empty("Lines");
        response.content.insert(LINES.to_string(), media);
        cx.operation().add_response(200, response);
    }
}

async fn lines() -> Lines {
    Lines
}

#[test]
fn sequential_media_type_with_parameters_gets_item_schema() {
    let document = common::document(&ApiRouter::<()>::new().get("/lines", lines));

    let content =
        &as_version(document, "3.2.0")["paths"]["/lines"]["get"]["responses"]["200"]["content"];

    assert_eq!(
        content,
        &json!({LINES: {"itemSchema": {"type": "integer"}}})
    );
}
