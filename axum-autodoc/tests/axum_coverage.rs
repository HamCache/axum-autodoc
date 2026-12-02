#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use axum::body::{Body, Bytes};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Extension, NestedPath, Path, Query, RawForm, RawPathParams};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, Version};
use axum::response::{AppendHeaders, IntoResponse, Redirect, Response};
use axum::{Json, Router};
use axum_autodoc::ApiRouter;
use common::{get, post_json, send};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::convert::Infallible;

#[derive(Serialize, Deserialize, JsonSchema)]
struct User {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Failure {
    message: String,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Search {
    q: String,
}

#[derive(Clone)]
struct Marker;

fn user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

type Pair = [(&'static str, &'static str); 1];

async fn err_status() -> Result<Json<User>, StatusCode> {
    Err(StatusCode::NOT_FOUND)
}

async fn err_string() -> Result<Json<User>, (StatusCode, String)> {
    Err((StatusCode::CONFLICT, "taken".to_string()))
}

async fn err_str() -> Result<Json<User>, (StatusCode, &'static str)> {
    Err((StatusCode::GONE, "gone"))
}

async fn err_json() -> Result<Json<User>, (StatusCode, Json<Failure>)> {
    Err((
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(Failure {
            message: "bad".to_string(),
        }),
    ))
}

async fn err_infallible() -> Result<Json<User>, Infallible> {
    Ok(user())
}

#[allow(clippy::result_large_err)]
async fn err_response() -> Result<Json<User>, Response> {
    Err((StatusCode::BAD_GATEWAY, "upstream").into_response())
}

#[allow(clippy::result_large_err)]
async fn err_status_response() -> Result<Json<User>, (StatusCode, Response)> {
    Err((StatusCode::BAD_GATEWAY, "upstream".into_response()))
}

async fn err_redirect() -> Result<Json<User>, Redirect> {
    Err(Redirect::to("/login"))
}

async fn rejected_json(body: Result<Json<User>, JsonRejection>) -> Json<u16> {
    match body {
        Ok(_) => Json(0),
        Err(rejection) => Json(rejection.status().as_u16()),
    }
}

async fn rejected_path(id: Result<Path<u32>, PathRejection>) -> Json<u16> {
    match id {
        Ok(_) => Json(0),
        Err(rejection) => Json(rejection.status().as_u16()),
    }
}

async fn rejected_query(search: Result<Query<Search>, QueryRejection>) -> Json<u16> {
    match search {
        Ok(_) => Json(0),
        Err(rejection) => Json(rejection.status().as_u16()),
    }
}

async fn strict_then_handled(
    _search: Query<Search>,
    _body: Result<Json<User>, JsonRejection>,
) -> Json<u16> {
    Json(0)
}

async fn handled_then_strict(
    _search: Result<Query<Search>, QueryRejection>,
    _body: Json<User>,
) -> Json<u16> {
    Json(0)
}

async fn out_bytes() -> Bytes {
    Bytes::from_static(b"bytes")
}

async fn out_vec() -> Vec<u8> {
    b"vec".to_vec()
}

async fn out_body() -> Body {
    Body::from("body")
}

async fn out_boxed_bytes() -> Box<[u8]> {
    b"boxed".to_vec().into_boxed_slice()
}

async fn out_cow_bytes() -> Cow<'static, [u8]> {
    Cow::Borrowed(b"cow")
}

async fn out_static_bytes() -> &'static [u8] {
    b"slice"
}

async fn out_array_bytes() -> [u8; 3] {
    *b"arr"
}

async fn out_cow_str() -> Cow<'static, str> {
    Cow::Borrowed("cow text")
}

async fn out_box_str() -> Box<str> {
    "box text".into()
}

async fn in_version(version: Version) -> String {
    format!("{version:?}")
}

async fn in_parts(parts: Parts) -> String {
    parts.uri.path().to_string()
}

async fn in_nested(nested: NestedPath) -> String {
    nested.as_str().to_string()
}

async fn in_raw_form(RawForm(bytes): RawForm) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn in_raw_params(params: RawPathParams) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(",")
}

async fn in_body(body: Body) -> String {
    let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    bytes.len().to_string()
}

async fn part_header_map() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-map", "m".parse().unwrap());
    headers
}

async fn part_array() -> Pair {
    [("x-array", "a")]
}

async fn part_append() -> AppendHeaders<Pair> {
    AppendHeaders([("x-append", "p")])
}

async fn part_extension() -> Extension<Marker> {
    Extension(Marker)
}

async fn part_extension_body() -> (Extension<Marker>, Json<User>) {
    (Extension(Marker), user())
}

async fn part_status_extension() -> (StatusCode, Extension<Marker>, Json<User>) {
    (StatusCode::CREATED, Extension(Marker), user())
}

async fn part_two() -> (HeaderMap, Pair, Json<User>) {
    (HeaderMap::new(), [("x-two", "2")], user())
}

async fn part_three() -> (HeaderMap, Pair, Extension<Marker>, Json<User>) {
    (
        HeaderMap::new(),
        [("x-three", "3")],
        Extension(Marker),
        user(),
    )
}

async fn part_status_two() -> (StatusCode, HeaderMap, Extension<Marker>, Json<User>) {
    (
        StatusCode::CREATED,
        HeaderMap::new(),
        Extension(Marker),
        user(),
    )
}

async fn part_status_three() -> (StatusCode, AppendHeaders<Pair>, Pair, HeaderMap, Json<User>) {
    (
        StatusCode::CREATED,
        AppendHeaders([("x-a", "1")]),
        [("x-b", "2")],
        HeaderMap::new(),
        user(),
    )
}

fn api() -> ApiRouter {
    ApiRouter::new()
        .get("/err/status", err_status)
        .get("/err/string", err_string)
        .get("/err/str", err_str)
        .get("/err/json", err_json)
        .get("/err/infallible", err_infallible)
        .get("/err/response", err_response)
        .get("/err/status-response", err_status_response)
        .get("/err/redirect", err_redirect)
        .post("/rejected/json", rejected_json)
        .get("/rejected/path/{id}", rejected_path)
        .get("/rejected/query", rejected_query)
        .post("/rejected/strict-first", strict_then_handled)
        .post("/rejected/handled-first", handled_then_strict)
        .get("/out/bytes", out_bytes)
        .get("/out/vec", out_vec)
        .get("/out/body", out_body)
        .get("/out/boxed-bytes", out_boxed_bytes)
        .get("/out/cow-bytes", out_cow_bytes)
        .get("/out/static-bytes", out_static_bytes)
        .get("/out/array-bytes", out_array_bytes)
        .get("/out/cow-str", out_cow_str)
        .get("/out/box-str", out_box_str)
        .get("/in/version", in_version)
        .get("/in/parts", in_parts)
        .get("/in/nested", in_nested)
        .get("/in/raw-form", in_raw_form)
        .post("/in/raw-form", in_raw_form)
        .options("/in/raw-form", in_raw_form)
        .trace("/in/raw-form", in_raw_form)
        .get("/in/raw-params/{a}/{b}", in_raw_params)
        .post("/in/body", in_body)
        .get("/part/header-map", part_header_map)
        .get("/part/array", part_array)
        .get("/part/append", part_append)
        .get("/part/extension", part_extension)
        .get("/part/extension-body", part_extension_body)
        .get("/part/status-extension", part_status_extension)
        .get("/part/two", part_two)
        .get("/part/three", part_three)
        .get("/part/status-two", part_status_two)
        .get("/part/status-three", part_status_three)
}

fn app() -> Router {
    api().finish(())
}

#[tokio::test]
async fn errors_written_as_axum_types_reach_the_client_unchanged() {
    let app = app();

    let reply = get(&app, "/err/status").await;
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (StatusCode::NOT_FOUND, "")
    );

    let reply = get(&app, "/err/string").await;
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (StatusCode::CONFLICT, "taken")
    );

    let reply = get(&app, "/err/str").await;
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (StatusCode::GONE, "gone")
    );

    let reply = get(&app, "/err/json").await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["message"], "bad");

    assert_eq!(get(&app, "/err/infallible").await.status, StatusCode::OK);
    assert_eq!(
        get(&app, "/err/response").await.status,
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(
        get(&app, "/err/status-response").await.status,
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(
        get(&app, "/err/redirect").await.status,
        StatusCode::SEE_OTHER
    );
}

#[tokio::test]
async fn a_result_extractor_hands_its_rejection_to_the_handler() {
    let app = app();

    let reply = post_json(&app, "/rejected/json", "not json").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), 400);

    let request = axum::http::Request::post("/rejected/json")
        .body(Body::from("{}"))
        .unwrap();
    let reply = send(&app, request).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), 415);

    let reply = get(&app, "/rejected/path/abc").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), 400);

    let reply = get(&app, "/rejected/query").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), 400);
}

#[tokio::test]
async fn a_strict_extractor_beside_a_result_one_still_rejects() {
    let app = app();

    let reply = post_json(&app, "/rejected/strict-first", "not json").await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);

    let reply = post_json(&app, "/rejected/strict-first?q=x", "not json").await;
    assert_eq!(reply.status, StatusCode::OK);

    let reply = post_json(&app, "/rejected/handled-first", "not json").await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn binary_and_text_bodies_carry_the_content_type_that_is_documented() {
    let app = app();

    for (path, body) in [
        ("/out/bytes", "bytes"),
        ("/out/vec", "vec"),
        ("/out/boxed-bytes", "boxed"),
        ("/out/cow-bytes", "cow"),
        ("/out/static-bytes", "slice"),
        ("/out/array-bytes", "arr"),
    ] {
        let reply = get(&app, path).await;
        assert_eq!(
            reply.headers["content-type"], "application/octet-stream",
            "{path}"
        );
        assert_eq!(reply.body, body, "{path}");
    }

    for (path, body) in [("/out/cow-str", "cow text"), ("/out/box-str", "box text")] {
        let reply = get(&app, path).await;
        assert_eq!(
            reply.headers["content-type"], "text/plain; charset=utf-8",
            "{path}"
        );
        assert_eq!(reply.body, body, "{path}");
    }
}

#[tokio::test]
async fn a_body_response_sends_its_bytes_with_no_content_type() {
    let reply = get(&app(), "/out/body").await;

    assert_eq!(reply.body, "body");
    assert_eq!(reply.headers.get("content-type"), None);
}

#[cfg(feature = "test-client")]
#[tokio::test]
async fn the_test_client_accepts_a_raw_response_error() {
    let client = api().test_client(());

    for path in ["/err/response", "/err/status-response"] {
        let response = client.get(path).send().await;
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY, "{path}");
    }
}

#[tokio::test]
async fn the_less_common_extractors_read_what_they_say() {
    let app = app();

    assert_eq!(get(&app, "/in/version").await.body, "HTTP/1.1");
    assert_eq!(get(&app, "/in/parts").await.body, "/in/parts");
    assert_eq!(get(&app, "/in/raw-form?a=1&b=2").await.body, "a=1&b=2");
    assert_eq!(get(&app, "/in/raw-params/x/y").await.body, "a=x,b=y");

    let request = axum::http::Request::post("/in/raw-form")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("k=v"))
        .unwrap();
    assert_eq!(send(&app, request).await.body, "k=v");

    for method in ["POST", "OPTIONS"] {
        let request = axum::http::Request::builder()
            .method(method)
            .uri("/in/raw-form?a=1")
            .header("content-type", "text/plain")
            .body(Body::from("k=v"))
            .unwrap();
        assert_eq!(
            send(&app, request).await.status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{method}"
        );
    }

    let request = axum::http::Request::post("/in/body")
        .body(Body::from("12345"))
        .unwrap();
    assert_eq!(send(&app, request).await.body, "5");
}

#[tokio::test]
async fn nested_path_reads_the_prefix_the_router_is_nested_under() {
    let nested = Router::new().nest("/api", app());
    assert_eq!(get(&nested, "/api/in/nested").await.body, "/api");
}

#[tokio::test]
async fn response_parts_keep_their_runtime_behaviour() {
    let app = app();

    assert_eq!(get(&app, "/part/header-map").await.headers["x-map"], "m");
    assert_eq!(get(&app, "/part/array").await.headers["x-array"], "a");
    assert_eq!(get(&app, "/part/append").await.headers["x-append"], "p");
    assert_eq!(get(&app, "/part/extension").await.status, StatusCode::OK);
    assert_eq!(
        get(&app, "/part/extension-body").await.json()["name"],
        "ann"
    );
    assert_eq!(
        get(&app, "/part/status-extension").await.status,
        StatusCode::CREATED
    );
    assert_eq!(get(&app, "/part/two").await.headers["x-two"], "2");
    assert_eq!(get(&app, "/part/three").await.headers["x-three"], "3");
    assert_eq!(
        get(&app, "/part/status-two").await.status,
        StatusCode::CREATED
    );

    let reply = get(&app, "/part/status-three").await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.headers["x-a"], "1");
    assert_eq!(reply.headers["x-b"], "2");
}

#[cfg(not(autodoc_disabled))]
mod document {
    use super::api;
    use serde_json::{Value, json};

    fn operation(method: &str, path: &str) -> Value {
        let document = serde_json::to_value(super::common::document(&api())).unwrap();
        document["paths"][path][method].clone()
    }

    fn keys(method: &str, path: &str) -> Vec<String> {
        operation(method, path)["responses"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }

    fn binary() -> Value {
        json!({"type": "string", "format": "binary", "contentMediaType": "application/octet-stream"})
    }

    #[test]
    fn a_bare_status_code_error_documents_default_with_no_content() {
        assert_eq!(keys("get", "/err/status"), ["200", "default"]);
        let operation = operation("get", "/err/status");
        assert!(operation["responses"]["default"].get("content").is_none());
    }

    #[test]
    fn a_status_and_text_error_documents_default_as_text() {
        for path in ["/err/string", "/err/str"] {
            assert_eq!(keys("get", path), ["200", "default"], "{path}");
            let default = &operation("get", path)["responses"]["default"];
            assert_eq!(
                default["content"]["text/plain"]["schema"],
                json!({"type": "string"}),
                "{path}"
            );
        }
    }

    #[test]
    fn a_status_and_json_error_documents_default_with_the_body_schema() {
        assert_eq!(keys("get", "/err/json"), ["200", "default"]);
        let default = &operation("get", "/err/json")["responses"]["default"];
        assert_eq!(
            default["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/Failure"
        );
    }

    #[test]
    fn an_infallible_error_adds_no_error_response() {
        assert_eq!(keys("get", "/err/infallible"), ["200"]);
    }

    #[test]
    fn a_raw_response_error_documents_default_with_no_content() {
        for path in ["/err/response", "/err/status-response"] {
            assert_eq!(keys("get", path), ["200", "default"], "{path}");
            assert!(
                operation("get", path)["responses"]["default"]
                    .get("content")
                    .is_none()
            );
        }
    }

    #[test]
    fn a_redirect_error_documents_its_three_statuses() {
        assert_eq!(keys("get", "/err/redirect"), ["200", "303", "307", "308"]);
    }

    #[test]
    fn a_result_extractor_keeps_its_input_and_drops_its_rejections() {
        let json_op = operation("post", "/rejected/json");
        assert_eq!(
            json_op["requestBody"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/User"
        );
        assert_eq!(keys("post", "/rejected/json"), ["200"]);

        let path_op = operation("get", "/rejected/path/{id}");
        assert_eq!(path_op["parameters"][0]["name"], "id");
        assert_eq!(path_op["parameters"][0]["in"], "path");
        assert_eq!(keys("get", "/rejected/path/{id}"), ["200"]);

        let query_op = operation("get", "/rejected/query");
        assert_eq!(query_op["parameters"][0]["name"], "q");
        assert_eq!(query_op["parameters"][0]["in"], "query");
        assert_eq!(keys("get", "/rejected/query"), ["200"]);
    }

    #[test]
    fn a_result_extractor_never_removes_a_rejection_another_extractor_documents() {
        assert_eq!(keys("post", "/rejected/strict-first"), ["200", "400"]);
        assert_eq!(
            keys("post", "/rejected/handled-first"),
            ["200", "400", "413", "415", "422"]
        );
        assert_eq!(
            operation("post", "/rejected/handled-first")["parameters"][0]["name"],
            "q"
        );
    }

    #[test]
    fn binary_outputs_document_octet_stream_with_a_binary_string() {
        for path in [
            "/out/bytes",
            "/out/vec",
            "/out/body",
            "/out/boxed-bytes",
            "/out/cow-bytes",
            "/out/static-bytes",
            "/out/array-bytes",
        ] {
            assert_eq!(keys("get", path), ["200"], "{path}");
            let ok = &operation("get", path)["responses"]["200"];
            assert_eq!(
                ok["content"]["application/octet-stream"]["schema"],
                binary(),
                "{path}"
            );
        }
    }

    #[test]
    fn text_outputs_document_text_plain() {
        for path in ["/out/cow-str", "/out/box-str"] {
            let ok = &operation("get", path)["responses"]["200"];
            assert_eq!(
                ok["content"]["text/plain"]["schema"],
                json!({"type": "string"}),
                "{path}"
            );
        }
    }

    #[test]
    fn extractors_with_nothing_to_document_add_nothing() {
        for path in ["/in/version", "/in/parts", "/in/nested"] {
            let operation = operation("get", path);
            assert!(operation.get("parameters").is_none(), "{path}");
            assert!(operation.get("requestBody").is_none(), "{path}");
            assert_eq!(keys("get", path), ["200"], "{path}");
        }
    }

    #[test]
    fn raw_form_documents_the_query_on_get_and_a_form_body_on_every_other_method() {
        for method in ["post", "options", "trace"] {
            let operation = operation(method, "/in/raw-form");
            let content = &operation["requestBody"]["content"]["application/x-www-form-urlencoded"];
            assert_eq!(content["schema"], json!({"type": "object"}), "{method}");
            assert_eq!(
                keys(method, "/in/raw-form"),
                ["200", "400", "413", "415"],
                "{method}"
            );
        }

        let get = operation("get", "/in/raw-form");
        assert!(get.get("requestBody").is_none());
        assert_eq!(keys("get", "/in/raw-form"), ["200"]);
    }

    #[test]
    fn raw_path_params_documents_every_path_param_as_a_string() {
        let operation = operation("get", "/in/raw-params/{a}/{b}");
        let parameters = operation["parameters"].as_array().unwrap();
        assert_eq!(parameters.len(), 2);
        for (parameter, name) in parameters.iter().zip(["a", "b"]) {
            assert_eq!(parameter["name"], name);
            assert_eq!(parameter["in"], "path");
            assert_eq!(parameter["schema"], json!({"type": "string"}));
        }
        assert_eq!(keys("get", "/in/raw-params/{a}/{b}"), ["200", "400"]);
    }

    #[test]
    fn a_body_input_documents_an_octet_stream_request_body() {
        let operation = operation("post", "/in/body");
        assert_eq!(
            operation["requestBody"]["content"]["application/octet-stream"]["schema"],
            binary()
        );
        assert_eq!(keys("post", "/in/body"), ["200"]);
    }

    #[test]
    fn a_part_alone_is_an_empty_ok_response() {
        for path in [
            "/part/header-map",
            "/part/array",
            "/part/append",
            "/part/extension",
        ] {
            assert_eq!(keys("get", path), ["200"], "{path}");
            assert!(
                operation("get", path)["responses"]["200"]
                    .get("content")
                    .is_none(),
                "{path}"
            );
        }
    }

    #[test]
    fn parts_in_front_of_a_body_document_the_body() {
        for path in ["/part/extension-body", "/part/two", "/part/three"] {
            assert_eq!(keys("get", path), ["200"], "{path}");
            let ok = &operation("get", path)["responses"]["200"];
            assert_eq!(
                ok["content"]["application/json"]["schema"]["$ref"], "#/components/schemas/User",
                "{path}"
            );
        }
    }

    #[test]
    fn a_status_before_parts_documents_the_body_under_default() {
        for path in [
            "/part/status-extension",
            "/part/status-two",
            "/part/status-three",
        ] {
            assert_eq!(keys("get", path), ["default"], "{path}");
            let default = &operation("get", path)["responses"]["default"];
            assert_eq!(
                default["content"]["application/json"]["schema"]["$ref"],
                "#/components/schemas/User",
                "{path}"
            );
        }
    }
}

#[cfg(feature = "ws")]
mod socket {
    use super::{Body, StatusCode, get, send};
    use axum::extract::ws::WebSocketUpgrade;
    use axum::response::IntoResponse;
    use axum_autodoc::{ApiRouter, DocOutput, Socket, SocketConnection};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, JsonSchema)]
    #[allow(dead_code)]
    struct Ask {
        text: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct Answer {
        text: String,
    }

    async fn nothing(_connection: SocketConnection<Ask, Answer>) {}

    async fn typed(socket: Socket<Ask, Answer>) -> impl IntoResponse + DocOutput {
        socket.on_upgrade(nothing)
    }

    async fn plain(upgrade: WebSocketUpgrade) -> axum::response::Response {
        upgrade.on_upgrade(|_| async {})
    }

    fn api() -> ApiRouter {
        ApiRouter::new().get("/typed", typed).get("/plain", plain)
    }

    #[tokio::test]
    async fn a_request_that_is_not_an_upgrade_is_rejected_with_a_status() {
        let app = api().finish(());
        for path in ["/typed", "/plain"] {
            let reply = get(&app, path).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{path}");
            assert!(
                reply.headers["content-type"]
                    .to_str()
                    .unwrap()
                    .starts_with("text/plain")
            );
        }
    }

    #[tokio::test]
    async fn a_request_the_connection_cannot_upgrade_is_426() {
        let app = api().finish(());
        for path in ["/typed", "/plain"] {
            let request = axum::http::Request::get(path)
                .header("connection", "upgrade")
                .header("upgrade", "websocket")
                .header("sec-websocket-version", "13")
                .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(&app, request).await.status,
                StatusCode::UPGRADE_REQUIRED
            );
        }
    }

    #[cfg(feature = "test-client")]
    #[tokio::test]
    async fn the_test_client_accepts_the_rejection_of_a_plain_request() {
        let client = api().test_client(());
        for path in ["/typed", "/plain"] {
            let response = client.get(path).send().await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        }
    }

    #[cfg(not(autodoc_disabled))]
    #[test]
    fn socket_routes_document_the_upgrade_rejections() {
        let document = serde_json::to_value(super::common::document(&api())).unwrap();
        for path in ["/typed", "/plain"] {
            let responses = document["paths"][path]["get"]["responses"]
                .as_object()
                .unwrap();
            let statuses: Vec<_> = responses.keys().map(String::as_str).collect();
            assert_eq!(statuses, ["101", "400", "405", "426"], "{path}");
            for status in ["400", "405", "426"] {
                assert_eq!(
                    responses[status]["content"]["text/plain"]["schema"]["type"], "string",
                    "{path} {status}"
                );
            }
        }
    }
}
