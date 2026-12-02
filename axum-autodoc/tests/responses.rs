#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse, Redirect, Response};
use axum_autodoc::{ApiRouter, DocError, NoContent, Status};
use common::get;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

struct Missing;

impl IntoResponse for Missing {
    fn into_response(self) -> Response {
        StatusCode::NOT_FOUND.into_response()
    }
}

impl DocError for Missing {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "missing")]
    }
}

fn user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

async fn created() -> Status<201, Json<User>> {
    Status(user())
}

async fn accepted() -> Status<202, Json<User>> {
    Status(user())
}

async fn status_wrapped_error() -> Status<201, Result<Json<User>, Missing>> {
    Status(Err(Missing))
}

#[derive(Serialize, JsonSchema)]
struct ApiError {
    message: String,
}

async fn unprocessable() -> Status<422, Json<ApiError>> {
    Status(Json(ApiError {
        message: "bad".to_string(),
    }))
}

async fn gone() -> Status<204, ()> {
    Status(())
}

async fn bare_status() -> StatusCode {
    StatusCode::IM_A_TEAPOT
}

async fn with_status() -> (StatusCode, Json<User>) {
    (StatusCode::CREATED, user())
}

async fn fallible() -> Result<(StatusCode, Json<User>), Missing> {
    Ok((StatusCode::CREATED, user()))
}

async fn redirect() -> Redirect {
    Redirect::to("/elsewhere")
}

async fn raw() -> Response {
    (StatusCode::NOT_FOUND, "missing").into_response()
}

async fn header_map() -> (HeaderMap, Json<User>) {
    let mut headers = HeaderMap::new();
    headers.insert("x-one", "1".parse().unwrap());
    (headers, user())
}

async fn header_array() -> ([(&'static str, &'static str); 1], Json<User>) {
    ([("x-two", "2")], user())
}

async fn status_headers() -> (StatusCode, HeaderMap, Json<User>) {
    (StatusCode::CREATED, HeaderMap::new(), user())
}

async fn status_array() -> (StatusCode, [(&'static str, &'static str); 1], Json<User>) {
    (StatusCode::CREATED, [("x-three", "3")], user())
}

async fn appended() -> (AppendHeaders<[(&'static str, &'static str); 1]>, NoContent) {
    (AppendHeaders([("x-four", "4")]), NoContent)
}

fn router() -> ApiRouter {
    ApiRouter::new()
        .get("/created", created)
        .get("/accepted", accepted)
        .get("/gone", gone)
        .get("/unprocessable", unprocessable)
        .get("/status-error", status_wrapped_error)
        .get("/bare", bare_status)
        .get("/with-status", with_status)
        .get("/fallible", fallible)
        .get("/redirect", redirect)
        .get("/raw", raw)
        .get("/header-map", header_map)
        .get("/header-array", header_array)
        .get("/status-headers", status_headers)
        .get("/status-array", status_array)
        .get("/appended", appended)
}

#[tokio::test]
async fn status_sets_the_response_code_and_keeps_the_body() {
    let app = router().finish(());

    let reply = get(&app, "/created").await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json()["name"], "ann");

    let reply = get(&app, "/accepted").await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    assert_eq!(reply.json()["name"], "ann");

    let reply = get(&app, "/gone").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(reply.body, "");
}

#[tokio::test]
async fn status_overrides_a_status_the_body_already_carries() {
    let response = Status::<418, _>((StatusCode::OK, "tea")).into_response();
    assert_eq!(response.status(), StatusCode::IM_A_TEAPOT);
}

#[tokio::test]
async fn status_keeps_the_status_of_an_error_inside_it() {
    let app = router().finish(());

    assert_eq!(
        get(&app, "/status-error").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_other_response_types_run_unchanged() {
    let app = router().finish(());

    assert_eq!(get(&app, "/bare").await.status, StatusCode::IM_A_TEAPOT);
    assert_eq!(get(&app, "/with-status").await.status, StatusCode::CREATED);
    assert_eq!(get(&app, "/fallible").await.status, StatusCode::CREATED);
    assert_eq!(get(&app, "/redirect").await.status, StatusCode::SEE_OTHER);
    assert_eq!(get(&app, "/raw").await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/header-map").await.headers["x-one"], "1");
    assert_eq!(get(&app, "/header-array").await.headers["x-two"], "2");
    assert_eq!(get(&app, "/status-array").await.headers["x-three"], "3");
    assert_eq!(get(&app, "/appended").await.headers["x-four"], "4");
    assert_eq!(
        get(&app, "/status-headers").await.status,
        StatusCode::CREATED
    );
}

#[cfg(not(autodoc_disabled))]
mod document {
    use super::router;
    use serde_json::Value;

    fn responses(path: &str) -> Value {
        let document = serde_json::to_value(super::common::document(&router())).unwrap();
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

    #[test]
    fn status_moves_the_success_response() {
        assert_eq!(keys("/created"), ["201"]);
        assert!(responses("/created")["201"]["content"]["application/json"]["schema"].is_object());
        assert_eq!(keys("/accepted"), ["202"]);
        assert!(responses("/accepted")["202"]["content"]["application/json"]["schema"].is_object());
    }

    #[test]
    fn status_wrapper_uses_its_reason_phrase() {
        assert_eq!(keys("/unprocessable"), ["422"]);
        assert_eq!(
            responses("/unprocessable")["422"]["description"],
            "Unprocessable Entity"
        );
    }

    #[test]
    fn status_code_tuple_keeps_ok_on_default() {
        assert_eq!(responses("/with-status")["default"]["description"], "OK");
    }

    #[test]
    fn status_with_unit_documents_an_empty_response() {
        assert_eq!(keys("/gone"), ["204"]);
        assert!(responses("/gone")["204"].get("content").is_none());
    }

    #[test]
    fn a_bare_status_code_is_the_default_response_with_no_content() {
        assert_eq!(keys("/bare"), ["default"]);
        assert!(responses("/bare")["default"].get("content").is_none());
    }

    #[test]
    fn a_status_tuple_keeps_the_body_under_default() {
        assert_eq!(keys("/with-status"), ["default"]);
        assert!(responses("/with-status")["default"]["content"]["application/json"].is_object());
    }

    #[test]
    fn a_fallible_status_tuple_documents() {
        assert_eq!(keys("/fallible"), ["404", "default"]);
    }

    #[test]
    fn a_redirect_documents_its_three_statuses() {
        assert_eq!(keys("/redirect"), ["303", "307", "308"]);
        assert_eq!(responses("/redirect")["307"]["description"], "Redirect");
    }

    #[test]
    fn a_raw_response_documents_nothing() {
        assert_eq!(keys("/raw"), Vec::<String>::new());
    }

    #[test]
    fn header_tuples_document_as_their_body() {
        assert_eq!(keys("/header-map"), ["200"]);
        assert_eq!(keys("/header-array"), ["200"]);
        assert_eq!(keys("/appended"), ["204"]);
        assert_eq!(keys("/status-headers"), ["default"]);
        assert_eq!(keys("/status-array"), ["default"]);
    }
}
