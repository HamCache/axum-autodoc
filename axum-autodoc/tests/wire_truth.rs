#![cfg(not(autodoc_disabled))]
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::type_complexity,
    clippy::result_large_err,
    clippy::unused_async
)]

mod common;

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::extract::{Extension, MatchedPath, NestedPath, Path, Query, RawForm, RawPathParams};
use axum::http::header::CONTENT_TYPE;
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderMap, HeaderName, Request, Response, StatusCode};
use axum::response::{AppendHeaders, ErrorResponse, Html, IntoResponse, NoContent, Redirect};
use axum_autodoc::{ApiRouter, Created, DocError, Status};
use common::{ApiError, Reply, User, user};
use http_body_util::Full;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::borrow::Cow;
use std::convert::Infallible;

enum Truth {
    Documented,
    Silent,
}

struct Row {
    name: &'static str,
    case: &'static str,
    status: u16,
    api: fn() -> ApiRouter,
    request: fn() -> Request<Body>,
    truth: Truth,
}

#[derive(Clone)]
struct Marker;

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Search {
    q: String,
}

const BODY_LIMIT: usize = 2 * 1024 * 1024;

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

fn post(uri: &str, content_type: Option<&str>, body: impl Into<Body>) -> Request<Body> {
    let mut request = Request::post(uri);
    if let Some(content_type) = content_type {
        request = request.header(CONTENT_TYPE, content_type);
    }
    request.body(body.into()).unwrap()
}

fn too_large(uri: &str, content_type: &str) -> Request<Body> {
    post(uri, Some(content_type), vec![b'a'; BODY_LIMIT + 1])
}

fn map() -> HeaderMap {
    HeaderMap::new()
}

fn parts(status: StatusCode) -> Parts {
    Response::builder()
        .status(status)
        .body(())
        .unwrap()
        .into_parts()
        .0
}

fn template(status: StatusCode) -> Response<()> {
    Response::builder().status(status).body(()).unwrap()
}

async fn out_json() -> Json<User> {
    user()
}

async fn out_html() -> Html<&'static str> {
    Html("<p>ann</p>")
}

async fn out_string() -> String {
    "ann".to_string()
}

async fn out_str() -> &'static str {
    "ann"
}

async fn out_cow_str() -> Cow<'static, str> {
    Cow::Borrowed("ann")
}

async fn out_box_str() -> Box<str> {
    "ann".into()
}

async fn out_bytes() -> Bytes {
    Bytes::from_static(b"bytes")
}

async fn out_bytes_mut() -> bytes::BytesMut {
    bytes::BytesMut::from(&b"bytes"[..])
}

async fn out_vec() -> Vec<u8> {
    b"vec".to_vec()
}

async fn out_boxed_bytes() -> Box<[u8]> {
    b"boxed".to_vec().into_boxed_slice()
}

async fn out_cow_bytes() -> Cow<'static, [u8]> {
    Cow::Borrowed(b"cow")
}

async fn out_static_bytes() -> &'static [u8] {
    b"static"
}

async fn out_array() -> [u8; 3] {
    *b"abc"
}

async fn out_body() -> Body {
    Body::from("body")
}

async fn out_header_map() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-one", "1".parse().unwrap());
    headers
}

async fn out_header_array() -> [(&'static str, &'static str); 1] {
    [("x-one", "1")]
}

async fn out_append_headers() -> AppendHeaders<[(&'static str, &'static str); 2]> {
    AppendHeaders([("x-one", "1"), ("x-one", "2")])
}

async fn out_extension() -> Extension<Marker> {
    Extension(Marker)
}

async fn out_extensions() -> Extensions {
    Extensions::new()
}

async fn out_chain() -> bytes::buf::Chain<Bytes, Bytes> {
    bytes::Buf::chain(Bytes::from_static(b"ab"), Bytes::from_static(b"cd"))
}

async fn out_extension_body() -> (Extension<Marker>, Json<User>) {
    (Extension(Marker), user())
}

async fn out_one_part() -> (HeaderMap, Json<User>) {
    (map(), user())
}

async fn out_nested_parts() -> ((HeaderMap, Extension<u8>), (), Extensions, Json<User>) {
    ((map(), Extension(1)), (), Extensions::new(), user())
}

async fn out_sixteen_parts() -> (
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
    [(HeaderName, &'static str); 1],
    Extension<Marker>,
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
        [(HeaderName::from_static("x-sixteen"), "16")],
        Extension(Marker),
        user(),
    )
}

async fn out_parts_then_text() -> (Extension<Marker>, String) {
    (Extension(Marker), "ann".to_string())
}

async fn err_temporary_redirect() -> Result<Json<User>, Redirect> {
    Err(Redirect::temporary("/elsewhere"))
}

async fn out_created() -> Created<User> {
    Created(user().0)
}

async fn out_form() -> axum::Form<User> {
    axum::Form(user().0)
}

async fn out_status_201() -> Status<201, Json<User>> {
    Status(user())
}

async fn out_header_array_lead() -> ([(HeaderName, &'static str); 1], Json<User>) {
    ([(HeaderName::from_static("x-one"), "1")], user())
}

async fn out_append_headers_lead() -> (AppendHeaders<[(&'static str, &'static str); 1]>, Json<User>)
{
    (AppendHeaders([("x-one", "1")]), user())
}

struct Teapot;

impl DocError for Teapot {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(418, "short and stout")]
    }
}

impl IntoResponse for Teapot {
    fn into_response(self) -> Response<Body> {
        StatusCode::IM_A_TEAPOT.into_response()
    }
}

async fn ok_doc_error() -> Result<Json<User>, Teapot> {
    Ok(user())
}

async fn err_doc_error() -> Result<Json<User>, Teapot> {
    Err(Teapot)
}

async fn out_redirect_see_other() -> Redirect {
    Redirect::to("/elsewhere")
}

async fn out_redirect_temporary() -> Redirect {
    Redirect::temporary("/elsewhere")
}

async fn out_redirect_permanent() -> Redirect {
    Redirect::permanent("/elsewhere")
}

async fn err_permanent_redirect() -> Result<Json<User>, Redirect> {
    Err(Redirect::permanent("/elsewhere"))
}

async fn out_status_alone() -> StatusCode {
    StatusCode::ACCEPTED
}

async fn out_status_lead() -> (StatusCode, Json<User>) {
    (StatusCode::CREATED, user())
}

async fn out_status_lead_sixteen() -> (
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
    HeaderMap,
    Extension<Marker>,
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
        map(),
        Extension(Marker),
        user(),
    )
}

async fn out_parts_lead() -> (Parts, Json<User>) {
    (parts(StatusCode::ACCEPTED), user())
}

async fn out_parts_lead_one_part() -> (Parts, HeaderMap, Json<User>) {
    (parts(StatusCode::ACCEPTED), map(), user())
}

async fn out_parts_lead_sixteen() -> (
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
    HeaderMap,
    Extension<Marker>,
    Json<User>,
) {
    (
        parts(StatusCode::ACCEPTED),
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
        map(),
        Extension(Marker),
        user(),
    )
}

async fn out_template_lead() -> (Response<()>, Json<User>) {
    (template(StatusCode::ACCEPTED), user())
}

async fn out_template_lead_one_part() -> (Response<()>, Extension<Marker>, Json<User>) {
    (template(StatusCode::ACCEPTED), Extension(Marker), user())
}

async fn out_template_lead_sixteen() -> (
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
    HeaderMap,
    Extension<Marker>,
    Json<User>,
) {
    (
        template(StatusCode::ACCEPTED),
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
        map(),
        Extension(Marker),
        user(),
    )
}

async fn out_single() -> (Json<User>,) {
    (user(),)
}

async fn out_axum_no_content() -> NoContent {
    NoContent
}

async fn out_response() -> Response<Body> {
    (StatusCode::ACCEPTED, "raw").into_response()
}

async fn out_string_response() -> Response<String> {
    Response::new("text".to_string())
}

async fn out_full_response() -> Response<Full<Bytes>> {
    Response::new(Full::new(Bytes::from_static(b"bytes")))
}

async fn out_parts_alone() -> Parts {
    parts(StatusCode::ACCEPTED)
}

async fn result_ok() -> Result<Json<User>, StatusCode> {
    Ok(user())
}

async fn err_status() -> Result<Json<User>, StatusCode> {
    Err(StatusCode::NOT_FOUND)
}

async fn err_status_string() -> Result<Json<User>, (StatusCode, String)> {
    Err((StatusCode::CONFLICT, "taken".to_string()))
}

async fn err_status_str() -> Result<Json<User>, (StatusCode, &'static str)> {
    Err((StatusCode::GONE, "gone"))
}

async fn err_status_json() -> Result<Json<User>, (StatusCode, Json<ApiError>)> {
    Err((
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(ApiError {
            message: "bad".to_string(),
        }),
    ))
}

async fn ok_infallible() -> Result<Json<User>, Infallible> {
    Ok(user())
}

async fn err_response() -> Result<Json<User>, Response<Body>> {
    Err((StatusCode::BAD_GATEWAY, "upstream").into_response())
}

async fn err_redirect() -> Result<Json<User>, Redirect> {
    Err(Redirect::to("/login"))
}

async fn ok_error_response() -> axum::response::Result<Json<User>> {
    Ok(user())
}

async fn err_error_response() -> axum::response::Result<Json<User>> {
    Err(ErrorResponse::from((StatusCode::CONFLICT, "taken")))
}

async fn ok_string_error() -> Result<Json<User>, String> {
    Ok(user())
}

async fn err_string() -> Result<Json<User>, String> {
    Err("no".to_string())
}

async fn err_str() -> Result<Json<User>, &'static str> {
    Err("no")
}

async fn err_box_str() -> Result<Json<User>, Box<str>> {
    Err("no".into())
}

async fn err_cow_str() -> Result<Json<User>, Cow<'static, str>> {
    Err(Cow::Borrowed("no"))
}

async fn ok_json_error() -> Result<Json<User>, Json<ApiError>> {
    Ok(user())
}

async fn err_json() -> Result<Json<User>, Json<ApiError>> {
    Err(Json(ApiError {
        message: "no".to_string(),
    }))
}

async fn json_returned(
    body: Result<Json<User>, JsonRejection>,
) -> Result<Json<User>, JsonRejection> {
    body
}

async fn json_extracted(Json(body): Json<User>) -> Json<User> {
    Json(body)
}

async fn form_returned(
    form: Result<axum::Form<User>, FormRejection>,
) -> Result<Json<User>, FormRejection> {
    form.map(|axum::Form(form)| Json(form))
}

async fn raw_form_returned(
    form: Result<RawForm, RawFormRejection>,
) -> Result<Bytes, RawFormRejection> {
    form.map(|RawForm(bytes)| bytes)
}

async fn query_returned(
    query: Result<Query<Search>, QueryRejection>,
) -> Result<Json<User>, QueryRejection> {
    query.map(|_| user())
}

async fn path_returned(id: Result<Path<u32>, PathRejection>) -> Result<Json<u32>, PathRejection> {
    id.map(|Path(id)| Json(id))
}

async fn raw_path_returned(
    params: Result<RawPathParams, RawPathParamsRejection>,
) -> Result<Json<usize>, RawPathParamsRejection> {
    params.map(|params| Json(params.iter().count()))
}

async fn bytes_returned(body: Result<Bytes, BytesRejection>) -> Result<Bytes, BytesRejection> {
    body
}

async fn string_returned(body: Result<String, StringRejection>) -> Result<String, StringRejection> {
    body
}

async fn extension_returned(
    marker: Result<Extension<Marker>, ExtensionRejection>,
) -> Result<Json<User>, ExtensionRejection> {
    marker.map(|_| user())
}

async fn matched_path_returned(
    path: Result<MatchedPath, MatchedPathRejection>,
) -> Result<String, MatchedPathRejection> {
    path.map(|path| path.as_str().to_string())
}

async fn nested_path_returned(
    path: Result<NestedPath, NestedPathRejection>,
) -> Result<String, NestedPathRejection> {
    path.map(|path| path.as_str().to_string())
}

async fn forget_extensions(mut request: Request<Body>) -> Request<Body> {
    request.extensions_mut().clear();
    request
}

async fn forget_matched_path(mut request: Request<Body>) -> Request<Body> {
    request.extensions_mut().remove::<MatchedPath>();
    request
}

fn rows() -> Vec<Row> {
    let mut rows = core_rows();
    rows.extend(error_rows());
    #[cfg(feature = "macros")]
    rows.extend(macros::rows());
    #[cfg(feature = "sse")]
    rows.extend(sse::rows());
    #[cfg(feature = "extra")]
    rows.extend(extra::rows());
    #[cfg(feature = "multipart")]
    rows.extend(multipart::rows());
    rows
}

fn core_rows() -> Vec<Row> {
    vec![
        Row {
            name: "Json<T>",
            case: "json",
            status: 200,
            api: || ApiRouter::new().get("/x", out_json),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Html<T>",
            case: "html",
            status: 200,
            api: || ApiRouter::new().get("/x", out_html),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "String",
            case: "string",
            status: 200,
            api: || ApiRouter::new().get("/x", out_string),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "&'static str",
            case: "static-str",
            status: 200,
            api: || ApiRouter::new().get("/x", out_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Cow<'static, str>",
            case: "cow-str",
            status: 200,
            api: || ApiRouter::new().get("/x", out_cow_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Box<str>",
            case: "box-str",
            status: 200,
            api: || ApiRouter::new().get("/x", out_box_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Bytes",
            case: "bytes",
            status: 200,
            api: || ApiRouter::new().get("/x", out_bytes),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "BytesMut",
            case: "bytes-mut",
            status: 200,
            api: || ApiRouter::new().get("/x", out_bytes_mut),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Vec<u8>",
            case: "vec-u8",
            status: 200,
            api: || ApiRouter::new().get("/x", out_vec),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Box<[u8]>",
            case: "box-bytes",
            status: 200,
            api: || ApiRouter::new().get("/x", out_boxed_bytes),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Cow<'static, [u8]>",
            case: "cow-bytes",
            status: 200,
            api: || ApiRouter::new().get("/x", out_cow_bytes),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "&'static [u8]",
            case: "static-bytes",
            status: 200,
            api: || ApiRouter::new().get("/x", out_static_bytes),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "[u8; N]",
            case: "byte-array",
            status: 200,
            api: || ApiRouter::new().get("/x", out_array),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Body",
            case: "body",
            status: 200,
            api: || ApiRouter::new().get("/x", out_body),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "HeaderMap",
            case: "header-map-alone",
            status: 200,
            api: || ApiRouter::new().get("/x", out_header_map),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "[(K, V); N]",
            case: "header-array-alone",
            status: 200,
            api: || ApiRouter::new().get("/x", out_header_array),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "AppendHeaders<I>",
            case: "append-headers-alone",
            status: 200,
            api: || ApiRouter::new().get("/x", out_append_headers),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Extension<T>",
            case: "extension-alone",
            status: 200,
            api: || ApiRouter::new().get("/x", out_extension),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Extensions",
            case: "extensions-alone",
            status: 200,
            api: || ApiRouter::new().get("/x", out_extensions),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Chain<T, U>",
            case: "chain",
            status: 200,
            api: || ApiRouter::new().get("/x", out_chain),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Extension<T>, U)",
            case: "extension-body",
            status: 200,
            api: || ApiRouter::new().get("/x", out_extension_body),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Extension<T>, U)",
            case: "one-part-tuple",
            status: 200,
            api: || ApiRouter::new().get("/x", out_one_part),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Extension<T>, U)",
            case: "nested-and-empty-parts",
            status: 200,
            api: || ApiRouter::new().get("/x", out_nested_parts),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Extension<T>, U)",
            case: "sixteen-part-tuple",
            status: 200,
            api: || ApiRouter::new().get("/x", out_sixteen_parts),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "U",
            case: "parts-then-text",
            status: 200,
            api: || ApiRouter::new().get("/x", out_parts_then_text),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "E",
            case: "temporary-redirect-error",
            status: 307,
            api: || ApiRouter::new().get("/x", err_temporary_redirect),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "StatusCode",
            case: "status-code-alone",
            status: 202,
            api: || ApiRouter::new().get("/x", out_status_alone),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "StatusCode",
            case: "status-code-lead",
            status: 201,
            api: || ApiRouter::new().get("/x", out_status_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "StatusCode",
            case: "status-code-lead-sixteen",
            status: 201,
            api: || ApiRouter::new().get("/x", out_status_lead_sixteen),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Parts, P1.., U)",
            case: "parts-lead",
            status: 202,
            api: || ApiRouter::new().get("/x", out_parts_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Parts, P1.., U)",
            case: "parts-lead-one-part",
            status: 202,
            api: || ApiRouter::new().get("/x", out_parts_lead_one_part),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Parts, P1.., U)",
            case: "parts-lead-sixteen",
            status: 202,
            api: || ApiRouter::new().get("/x", out_parts_lead_sixteen),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Response<()>, P1.., U)",
            case: "response-template-lead",
            status: 202,
            api: || ApiRouter::new().get("/x", out_template_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Response<()>, P1.., U)",
            case: "response-template-lead-one-part",
            status: 202,
            api: || ApiRouter::new().get("/x", out_template_lead_one_part),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(Response<()>, P1.., U)",
            case: "response-template-lead-sixteen",
            status: 202,
            api: || ApiRouter::new().get("/x", out_template_lead_sixteen),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(T,)",
            case: "single-tuple",
            status: 200,
            api: || ApiRouter::new().get("/x", out_single),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, E>",
            case: "result-success",
            status: 200,
            api: || ApiRouter::new().get("/x", result_ok),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "StatusCode",
            case: "status-code-error",
            status: 404,
            api: || ApiRouter::new().get("/x", err_status),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(StatusCode, String)",
            case: "status-string-error",
            status: 409,
            api: || ApiRouter::new().get("/x", err_status_string),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(StatusCode, &'static str)",
            case: "status-str-error",
            status: 410,
            api: || ApiRouter::new().get("/x", err_status_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(StatusCode, Json<U>)",
            case: "status-json-error",
            status: 422,
            api: || ApiRouter::new().get("/x", err_status_json),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Infallible",
            case: "infallible-error",
            status: 200,
            api: || ApiRouter::new().get("/x", ok_infallible),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Response",
            case: "response-error",
            status: 502,
            api: || ApiRouter::new().get("/x", err_response),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Response",
            case: "response-alone",
            status: 202,
            api: || ApiRouter::new().get("/x", out_response),
            request: || get("/x"),
            truth: Truth::Silent,
        },
        Row {
            name: "Redirect",
            case: "redirect-error",
            status: 303,
            api: || ApiRouter::new().get("/x", err_redirect),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Created<T>",
            case: "created",
            status: 201,
            api: || ApiRouter::new().get("/x", out_created),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Form<T>",
            case: "form-response",
            status: 200,
            api: || ApiRouter::new().get("/x", out_form),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Status<201, T>",
            case: "status-201",
            status: 201,
            api: || ApiRouter::new().get("/x", out_status_201),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(StatusCode, T)",
            case: "status-lead-json",
            status: 201,
            api: || ApiRouter::new().get("/x", out_status_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "(HeaderMap, T)",
            case: "header-map-lead",
            status: 200,
            api: || ApiRouter::new().get("/x", out_one_part),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "([(K, V); N], T)",
            case: "header-array-lead",
            status: 200,
            api: || ApiRouter::new().get("/x", out_header_array_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "AppendHeaders<_>",
            case: "append-headers-lead",
            status: 200,
            api: || ApiRouter::new().get("/x", out_append_headers_lead),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, E: DocError>",
            case: "doc-error-success",
            status: 200,
            api: || ApiRouter::new().get("/x", ok_doc_error),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, E: DocError>",
            case: "doc-error-error",
            status: 418,
            api: || ApiRouter::new().get("/x", err_doc_error),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Redirect",
            case: "redirect-response",
            status: 303,
            api: || ApiRouter::new().get("/x", out_redirect_see_other),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Redirect",
            case: "redirect-response-temporary",
            status: 307,
            api: || ApiRouter::new().get("/x", out_redirect_temporary),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Redirect",
            case: "redirect-response-permanent",
            status: 308,
            api: || ApiRouter::new().get("/x", out_redirect_permanent),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Redirect",
            case: "redirect-permanent-error",
            status: 308,
            api: || ApiRouter::new().get("/x", err_permanent_redirect),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "axum::response::NoContent",
            case: "axum-no-content",
            status: 204,
            api: || ApiRouter::new().get("/x", out_axum_no_content),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Response<B>",
            case: "string-response",
            status: 200,
            api: || ApiRouter::new().get("/x", out_string_response),
            request: || get("/x"),
            truth: Truth::Silent,
        },
        Row {
            name: "Response<B>",
            case: "full-response",
            status: 200,
            api: || ApiRouter::new().get("/x", out_full_response),
            request: || get("/x"),
            truth: Truth::Silent,
        },
        Row {
            name: "Parts",
            case: "parts-alone",
            status: 202,
            api: || ApiRouter::new().get("/x", out_parts_alone),
            request: || get("/x"),
            truth: Truth::Silent,
        },
    ]
}

fn error_rows() -> Vec<Row> {
    vec![
        Row {
            name: "ErrorResponse",
            case: "error-response-success",
            status: 200,
            api: || ApiRouter::new().get("/x", ok_error_response),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "ErrorResponse",
            case: "error-response-error",
            status: 409,
            api: || ApiRouter::new().get("/x", err_error_response),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, String>",
            case: "string-error-success",
            status: 200,
            api: || ApiRouter::new().get("/x", ok_string_error),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, String>",
            case: "string-error",
            status: 200,
            api: || ApiRouter::new().get("/x", err_string),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, &'static str>",
            case: "static-str-error",
            status: 200,
            api: || ApiRouter::new().get("/x", err_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, Box<str>>",
            case: "box-str-error",
            status: 200,
            api: || ApiRouter::new().get("/x", err_box_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, Cow<'static, str>>",
            case: "cow-str-error",
            status: 200,
            api: || ApiRouter::new().get("/x", err_cow_str),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, Json<E>>",
            case: "json-error-success",
            status: 200,
            api: || ApiRouter::new().get("/x", ok_json_error),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "Result<T, Json<E>>",
            case: "json-error",
            status: 200,
            api: || ApiRouter::new().get("/x", err_json),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-rejection-success",
            status: 200,
            api: || ApiRouter::new().post("/x", json_returned),
            request: || post("/x", Some("application/json"), r#"{"name":"ann"}"#),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-rejection-syntax",
            status: 400,
            api: || ApiRouter::new().post("/x", json_returned),
            request: || post("/x", Some("application/json"), "{"),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-rejection-content-type",
            status: 415,
            api: || ApiRouter::new().post("/x", json_returned),
            request: || post("/x", None, r#"{"name":"ann"}"#),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-rejection-data",
            status: 422,
            api: || ApiRouter::new().post("/x", json_returned),
            request: || post("/x", Some("application/json"), r#"{"name":1}"#),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-rejection-too-large",
            status: 413,
            api: || ApiRouter::new().post("/x", json_returned),
            request: || too_large("/x", "application/json"),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-extractor-syntax",
            status: 400,
            api: || ApiRouter::new().post("/x", json_extracted),
            request: || post("/x", Some("application/json"), "{"),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-extractor-content-type",
            status: 415,
            api: || ApiRouter::new().post("/x", json_extracted),
            request: || post("/x", Some("text/plain"), r#"{"name":"ann"}"#),
            truth: Truth::Documented,
        },
        Row {
            name: "JsonRejection",
            case: "json-extractor-data",
            status: 422,
            api: || ApiRouter::new().post("/x", json_extracted),
            request: || post("/x", Some("application/json"), "{}"),
            truth: Truth::Documented,
        },
        Row {
            name: "FormRejection",
            case: "form-rejection-content-type",
            status: 415,
            api: || ApiRouter::new().post("/x", form_returned),
            request: || post("/x", None, "name=ann"),
            truth: Truth::Documented,
        },
        Row {
            name: "FormRejection",
            case: "form-rejection-body-data",
            status: 422,
            api: || ApiRouter::new().post("/x", form_returned),
            request: || post("/x", Some("application/x-www-form-urlencoded"), "other=1"),
            truth: Truth::Documented,
        },
        Row {
            name: "FormRejection",
            case: "form-rejection-query-data",
            status: 400,
            api: || ApiRouter::new().get("/x", form_returned),
            request: || get("/x?other=1"),
            truth: Truth::Documented,
        },
        Row {
            name: "FormRejection",
            case: "form-rejection-too-large",
            status: 413,
            api: || ApiRouter::new().post("/x", form_returned),
            request: || too_large("/x", "application/x-www-form-urlencoded"),
            truth: Truth::Documented,
        },
        Row {
            name: "RawFormRejection",
            case: "raw-form-rejection-content-type",
            status: 415,
            api: || ApiRouter::new().post("/x", raw_form_returned),
            request: || post("/x", None, "name=ann"),
            truth: Truth::Documented,
        },
        Row {
            name: "RawFormRejection",
            case: "raw-form-rejection-too-large",
            status: 413,
            api: || ApiRouter::new().post("/x", raw_form_returned),
            request: || too_large("/x", "application/x-www-form-urlencoded"),
            truth: Truth::Documented,
        },
        Row {
            name: "QueryRejection",
            case: "query-rejection",
            status: 400,
            api: || ApiRouter::new().get("/x", query_returned),
            request: || get("/x?other=1"),
            truth: Truth::Documented,
        },
        Row {
            name: "QueryRejection",
            case: "query-rejection-success",
            status: 200,
            api: || ApiRouter::new().get("/x", query_returned),
            request: || get("/x?q=ann"),
            truth: Truth::Documented,
        },
        Row {
            name: "PathRejection",
            case: "path-rejection-parse",
            status: 400,
            api: || ApiRouter::new().get("/x/{id}", path_returned),
            request: || get("/x/abc"),
            truth: Truth::Documented,
        },
        Row {
            name: "PathRejection",
            case: "path-rejection-parameter-count",
            status: 500,
            api: || ApiRouter::new().get("/x", path_returned),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "RawPathParamsRejection",
            case: "raw-path-params-rejection-utf8",
            status: 400,
            api: || ApiRouter::new().get("/x/{id}", raw_path_returned),
            request: || get("/x/%FF"),
            truth: Truth::Documented,
        },
        Row {
            name: "RawPathParamsRejection",
            case: "raw-path-params-rejection-missing",
            status: 500,
            api: || {
                ApiRouter::new()
                    .get("/x", raw_path_returned)
                    .route_layer(axum::middleware::map_request(forget_extensions))
            },
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "BytesRejection",
            case: "bytes-rejection-too-large",
            status: 413,
            api: || ApiRouter::new().post("/x", bytes_returned),
            request: || too_large("/x", "application/octet-stream"),
            truth: Truth::Documented,
        },
        Row {
            name: "StringRejection",
            case: "string-rejection-utf8",
            status: 400,
            api: || ApiRouter::new().post("/x", string_returned),
            request: || post("/x", Some("text/plain"), vec![0xff_u8, 0xfe]),
            truth: Truth::Documented,
        },
        Row {
            name: "StringRejection",
            case: "string-rejection-too-large",
            status: 413,
            api: || ApiRouter::new().post("/x", string_returned),
            request: || too_large("/x", "text/plain"),
            truth: Truth::Documented,
        },
        Row {
            name: "ExtensionRejection",
            case: "extension-rejection",
            status: 500,
            api: || ApiRouter::new().get("/x", extension_returned),
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "MatchedPathRejection",
            case: "matched-path-rejection",
            status: 500,
            api: || {
                ApiRouter::new()
                    .get("/x", matched_path_returned)
                    .route_layer(axum::middleware::map_request(forget_matched_path))
            },
            request: || get("/x"),
            truth: Truth::Documented,
        },
        Row {
            name: "NestedPathRejection",
            case: "nested-path-rejection",
            status: 500,
            api: || ApiRouter::new().get("/x", nested_path_returned),
            request: || get("/x"),
            truth: Truth::Documented,
        },
    ]
}

#[cfg(feature = "macros")]
mod macros {
    use super::{Row, Truth, get};
    use crate::common::{User, user};
    use axum::Json;
    use axum::response::IntoResponse;
    use axum_autodoc::{ApiRouter, api};

    #[api(response(200, "ok", body = Json<User>))]
    async fn out_impl_into_response() -> impl IntoResponse {
        user()
    }

    pub(super) fn rows() -> Vec<Row> {
        vec![Row {
            name: "impl IntoResponse",
            case: "impl-into-response",
            status: 200,
            api: || ApiRouter::new().get("/x", out_impl_into_response),
            request: || get("/x"),
            truth: Truth::Documented,
        }]
    }
}

#[cfg(feature = "sse")]
mod sse {
    use super::{Row, Truth, get};
    use crate::common::{User, user};
    use axum::response::Sse;
    use axum::response::sse::Event;
    use axum_autodoc::{ApiRouter, EventStream};
    use futures_util::stream;
    use std::convert::Infallible;

    async fn out_event_stream() -> EventStream<User> {
        EventStream::new(stream::iter([user().0]))
    }

    async fn out_sse() -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
        Sse::new(stream::iter([Ok(Event::default().data("hello"))]))
    }

    pub(super) fn rows() -> Vec<Row> {
        vec![
            Row {
                name: "EventStream<T>",
                case: "event-stream",
                status: 200,
                api: || ApiRouter::new().get("/x", out_event_stream),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Sse<S>",
                case: "sse",
                status: 200,
                api: || ApiRouter::new().get("/x", out_sse),
                request: || get("/x"),
                truth: Truth::Documented,
            },
        ]
    }
}

#[cfg(feature = "extra")]
mod extra {
    use super::{Marker, Row, Search, Truth, get, post, too_large};
    use crate::common::{User, user};
    use axum::Json;
    use axum::extract::Extension;
    use axum::http::HeaderName;
    use axum::http::{HeaderMap, StatusCode};
    use axum_autodoc::ApiRouter;
    use axum_extra::TypedHeader;
    use axum_extra::either::{Either, Either8};
    use axum_extra::extract::cookie::{Cookie, CookieJar};
    use axum_extra::extract::{
        Form, FormRejection, OptionalQuery, OptionalQueryRejection, Query, QueryRejection,
    };
    use axum_extra::headers::ETag;
    use axum_extra::json_lines::AsResponse;
    use axum_extra::response::{Attachment, Css, ErasedJson, JavaScript, JsonLines, Wasm};
    use axum_extra::typed_header::TypedHeaderRejection;
    use futures_util::stream::{self, Iter};
    use std::convert::Infallible;
    use std::vec::IntoIter;

    fn etag() -> TypedHeader<ETag> {
        TypedHeader("\"v1\"".parse().unwrap())
    }

    fn jar() -> CookieJar {
        CookieJar::new().add(Cookie::new("session", "1"))
    }

    fn map() -> HeaderMap {
        HeaderMap::new()
    }

    async fn out_five_parts() -> (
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

    async fn out_sixteen_parts() -> (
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
        Extension<Marker>,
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
            Extension(Marker),
            jar(),
            etag(),
            user(),
        )
    }

    async fn out_option_some() -> (Option<TypedHeader<ETag>>, Json<User>) {
        (Some(etag()), user())
    }

    async fn out_option_none() -> (Option<TypedHeader<ETag>>, Json<User>) {
        (None, user())
    }

    async fn out_cookie_jar() -> (CookieJar, Json<User>) {
        (jar(), user())
    }

    async fn out_typed_header() -> (TypedHeader<ETag>, Json<User>) {
        (etag(), user())
    }

    async fn out_json_lines() -> JsonLines<Iter<IntoIter<Result<User, Infallible>>>, AsResponse> {
        JsonLines::new(stream::iter(vec![Ok(user().0)]))
    }

    async fn out_erased_json() -> ErasedJson {
        ErasedJson::new(user().0)
    }

    async fn out_attachment() -> Attachment<String> {
        Attachment::new("ann".to_string()).filename("ann.txt")
    }

    async fn out_either_first() -> Either<Json<User>, String> {
        Either::E1(user())
    }

    async fn out_either_second() -> Either<Json<User>, String> {
        Either::E2("ann".to_string())
    }

    async fn out_either8_last() -> Either8<
        Json<User>,
        String,
        StatusCode,
        Vec<u8>,
        (StatusCode, Json<User>),
        &'static str,
        HeaderMap,
        axum::response::Html<&'static str>,
    > {
        Either8::E8(axum::response::Html("<p>ann</p>"))
    }

    async fn out_javascript() -> JavaScript<&'static str> {
        JavaScript("console.log(1)")
    }

    async fn out_javascript_created() -> JavaScript<(StatusCode, &'static str)> {
        JavaScript((StatusCode::CREATED, "console.log(1)"))
    }

    async fn out_css() -> Css<String> {
        Css("p {}".to_string())
    }

    async fn out_wasm() -> Wasm<Vec<u8>> {
        Wasm(b"\0asm".to_vec())
    }

    async fn typed_header_returned(
        header: Result<TypedHeader<ETag>, TypedHeaderRejection>,
    ) -> Result<Json<User>, TypedHeaderRejection> {
        header.map(|_| user())
    }

    async fn query_returned(
        query: Result<Query<Search>, QueryRejection>,
    ) -> Result<Json<User>, QueryRejection> {
        query.map(|_| user())
    }

    async fn optional_query_returned(
        query: Result<OptionalQuery<Search>, OptionalQueryRejection>,
    ) -> Result<Json<User>, OptionalQueryRejection> {
        query.map(|_| user())
    }

    async fn form_returned(
        form: Result<Form<User>, FormRejection>,
    ) -> Result<Json<User>, FormRejection> {
        form.map(|Form(form)| Json(form))
    }

    pub(super) const FINDINGS: &[&str] = &["json-lines"];

    #[test]
    fn json_lines_content_type_is_a_known_gap() {
        super::known_gap(
            "json-lines",
            "JsonLines<S> (json-lines): axum sent 200 with no content-type and a body of 15 \
             bytes, the document has [\"application/jsonl\"] under it",
            "D1 keeps the 0.3.2 document: JsonLines is documented application/jsonl",
        );
    }

    pub(super) fn rows() -> Vec<Row> {
        vec![
            Row {
                name: "(Extension<T>, U)",
                case: "five-part-tuple",
                status: 200,
                api: || ApiRouter::new().get("/x", out_five_parts),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(Extension<T>, U)",
                case: "sixteen-part-tuple-extra",
                status: 200,
                api: || ApiRouter::new().get("/x", out_sixteen_parts),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(Extension<T>, U)",
                case: "option-part-some",
                status: 200,
                api: || ApiRouter::new().get("/x", out_option_some),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(Extension<T>, U)",
                case: "option-part-none",
                status: 200,
                api: || ApiRouter::new().get("/x", out_option_none),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(Extension<T>, U)",
                case: "cookie-jar-part",
                status: 200,
                api: || ApiRouter::new().get("/x", out_cookie_jar),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(Extension<T>, U)",
                case: "typed-header-part",
                status: 200,
                api: || ApiRouter::new().get("/x", out_typed_header),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(CookieJar, T)",
                case: "cookie-jar-lead",
                status: 200,
                api: || ApiRouter::new().get("/x", out_cookie_jar),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "(TypedHeader<H>, T)",
                case: "typed-header-lead",
                status: 200,
                api: || ApiRouter::new().get("/x", out_typed_header),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "JsonLines<S>",
                case: "json-lines",
                status: 200,
                api: || ApiRouter::new().get("/x", out_json_lines),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "ErasedJson",
                case: "erased-json",
                status: 200,
                api: || ApiRouter::new().get("/x", out_erased_json),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Attachment<T>",
                case: "attachment",
                status: 200,
                api: || ApiRouter::new().get("/x", out_attachment),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Either",
                case: "either-first",
                status: 200,
                api: || ApiRouter::new().get("/x", out_either_first),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Either",
                case: "either-second",
                status: 200,
                api: || ApiRouter::new().get("/x", out_either_second),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Either8",
                case: "either8-last",
                status: 200,
                api: || ApiRouter::new().get("/x", out_either8_last),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "JavaScript<T>",
                case: "javascript",
                status: 200,
                api: || ApiRouter::new().get("/x", out_javascript),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "JavaScript<T>",
                case: "javascript-inner-status",
                status: 201,
                api: || ApiRouter::new().get("/x", out_javascript_created),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Css<T>",
                case: "css",
                status: 200,
                api: || ApiRouter::new().get("/x", out_css),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "Wasm<T>",
                case: "wasm",
                status: 200,
                api: || ApiRouter::new().get("/x", out_wasm),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::typed_header::TypedHeaderRejection",
                case: "typed-header-rejection",
                status: 400,
                api: || ApiRouter::new().get("/x", typed_header_returned),
                request: || get("/x"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::extract::QueryRejection",
                case: "extra-query-rejection",
                status: 400,
                api: || ApiRouter::new().get("/x", query_returned),
                request: || get("/x?other=1"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::extract::OptionalQueryRejection",
                case: "extra-optional-query-rejection",
                status: 400,
                api: || ApiRouter::new().get("/x", optional_query_returned),
                request: || get("/x?other=1"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::extract::FormRejection",
                case: "extra-form-rejection-content-type",
                status: 415,
                api: || ApiRouter::new().post("/x", form_returned),
                request: || post("/x", None, "name=ann"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::extract::FormRejection",
                case: "extra-form-rejection-body-data",
                status: 422,
                api: || ApiRouter::new().post("/x", form_returned),
                request: || post("/x", Some("application/x-www-form-urlencoded"), "other=1"),
                truth: Truth::Documented,
            },
            Row {
                name: "axum_extra::extract::FormRejection",
                case: "extra-form-rejection-too-large",
                status: 413,
                api: || ApiRouter::new().post("/x", form_returned),
                request: || too_large("/x", "application/x-www-form-urlencoded"),
                truth: Truth::Documented,
            },
        ]
    }
}

#[cfg(feature = "multipart")]
mod multipart {
    #[cfg(any(feature = "sse", feature = "extra"))]
    use super::CONTENT_TYPE;
    use super::{Row, Truth, post};
    #[cfg(any(feature = "sse", feature = "extra"))]
    use axum::body::Body;
    use axum::extract::Multipart;
    use axum::extract::multipart::{MultipartError, MultipartRejection};
    #[cfg(any(feature = "sse", feature = "extra"))]
    use axum::http::Request;
    use axum_autodoc::ApiRouter;

    const MULTIPART: &str = "multipart/form-data; boundary=X";

    async fn multipart_returned(
        multipart: Result<Multipart, MultipartRejection>,
    ) -> Result<String, MultipartRejection> {
        multipart.map(|_| "read".to_string())
    }

    async fn multipart_error(mut multipart: Multipart) -> Result<String, MultipartError> {
        let mut names = Vec::new();
        while let Some(field) = multipart.next_field().await? {
            names.push(field.name().unwrap_or_default().to_string());
            field.bytes().await?;
        }
        Ok(names.join(","))
    }

    #[cfg(any(feature = "sse", feature = "extra"))]
    fn broken_stream() -> Request<Body> {
        let chunks: [Result<&'static [u8], std::io::Error>; 2] = [
            Ok(b"--X\r\nContent-Disposition: form-data; name=\"f\"\r\n\r\nann"),
            Err(std::io::Error::other("connection reset")),
        ];
        let mut request = Request::post("/x");
        request = request.header(CONTENT_TYPE, MULTIPART);
        request
            .body(Body::from_stream(futures_util::stream::iter(chunks)))
            .unwrap()
    }

    pub(super) fn rows() -> Vec<Row> {
        [
            vec![
            Row {
                name: "MultipartRejection",
                case: "multipart-rejection-boundary",
                status: 400,
                api: || ApiRouter::new().post("/x", multipart_returned),
                request: || post("/x", Some("text/plain"), "x"),
                truth: Truth::Documented,
            },
            Row {
                name: "MultipartError",
                case: "multipart-error-malformed",
                status: 400,
                api: || ApiRouter::new().post("/x", multipart_error),
                request: || post("/x", Some(MULTIPART), "--X\r\nbroken"),
                truth: Truth::Documented,
            },
            Row {
                name: "MultipartError",
                case: "multipart-error-too-large",
                status: 413,
                api: || ApiRouter::new().post("/x", multipart_error),
                request: || {
                    let mut body =
                        b"--X\r\nContent-Disposition: form-data; name=\"f\"\r\n\r\n".to_vec();
                    body.extend(vec![b'a'; super::BODY_LIMIT + 1]);
                    body.extend(b"\r\n--X--\r\n");
                    post("/x", Some(MULTIPART), body)
                },
                truth: Truth::Documented,
            },
            Row {
                name: "MultipartError",
                case: "multipart-error-success",
                status: 200,
                api: || ApiRouter::new().post("/x", multipart_error),
                request: || {
                    post(
                        "/x",
                        Some(MULTIPART),
                        "--X\r\nContent-Disposition: form-data; name=\"f\"\r\n\r\nann\r\n--X--\r\n",
                    )
                },
                truth: Truth::Documented,
            },
            ],
            #[cfg(any(feature = "sse", feature = "extra"))]
            vec![Row {
                name: "MultipartError",
                case: "multipart-error-stream-failed",
                status: 500,
                api: || ApiRouter::new().post("/x", multipart_error),
                request: broken_stream,
                truth: Truth::Documented,
            }],
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

fn keys(object: Option<&serde_json::Map<String, Value>>) -> Vec<String> {
    object
        .into_iter()
        .flat_map(|map| map.keys().cloned())
        .collect()
}

fn resolve<'a>(document: &'a Value, value: &'a Value) -> &'a Value {
    value
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|reference| document.pointer(reference.trim_start_matches('#')))
        .unwrap_or(value)
}

fn operation<'a>(document: &'a Value, method: &str) -> Result<&'a Value, String> {
    let paths = document["paths"]
        .as_object()
        .ok_or("the document has no paths")?;
    let [item] = paths.values().collect::<Vec<_>>()[..] else {
        return Err(format!(
            "the document has paths {:?}, not one",
            keys(Some(paths))
        ));
    };
    item.get(method)
        .ok_or_else(|| format!("the path documents no {method} operation"))
}

fn silent(operation: &Value) -> Result<(), String> {
    let responses = operation.get("responses").and_then(Value::as_object);
    if responses.is_none_or(serde_json::Map::is_empty) {
        Ok(())
    } else {
        Err(format!(
            "the operation should document no response, it documents {:?}",
            keys(responses)
        ))
    }
}

fn media_type(reply: &Reply) -> Option<String> {
    let value = reply.headers.get(CONTENT_TYPE)?.to_str().ok()?;
    let essence = value.split(';').next().unwrap_or_default();
    Some(essence.trim().to_ascii_lowercase())
}

fn d10(document: &Value, operation: &Value, reply: &Reply) -> Result<(), String> {
    let responses = operation["responses"]
        .as_object()
        .ok_or("the operation has no responses")?;
    let status = reply.status.as_str();
    let response = responses
        .get(status)
        .or_else(|| responses.get("default"))
        .ok_or_else(|| {
            format!(
                "axum sent {status}, the operation documents {:?} and no default",
                keys(Some(responses))
            )
        })?;
    let response = resolve(document, response);
    let content = response
        .get("content")
        .and_then(Value::as_object)
        .filter(|content| !content.is_empty());
    match (media_type(reply), content) {
        (Some(media), Some(content)) if content.contains_key(&media) => {}
        (Some(media), content) => {
            return Err(format!(
                "axum sent {status} as {media}, the document has {:?} under it",
                keys(content)
            ));
        }
        (None, None) if reply.body.is_empty() => {}
        (None, content) => {
            return Err(format!(
                "axum sent {status} with no content-type and a body of {} bytes, the document has \
                 {:?} under it",
                reply.body.len(),
                keys(content)
            ));
        }
    }
    let headers = response.get("headers").and_then(Value::as_object);
    for (name, header) in headers.into_iter().flatten() {
        let required = resolve(document, header).get("required") == Some(&Value::Bool(true));
        if required && !reply.headers.contains_key(name.as_str()) {
            return Err(format!(
                "axum sent {status} without the header {name} the document marks required"
            ));
        }
    }
    Ok(())
}

fn check(row: &Row) -> Result<(), String> {
    let request = (row.request)();
    let method = request.method().as_str().to_ascii_lowercase();
    let document = serde_json::to_value(common::document(&(row.api)())).unwrap();
    let operation = operation(&document, &method)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let reply = runtime.block_on(common::send(&(row.api)().finish(()), request));
    if reply.status.as_u16() != row.status {
        return Err(format!(
            "the request should reach the {} branch, axum sent {}",
            row.status, reply.status
        ));
    }
    match row.truth {
        Truth::Silent => silent(operation),
        Truth::Documented => d10(&document, operation, &reply),
    }
}

fn run(row: &Row) -> Result<(), String> {
    run_with(row, check)
}

fn run_with(row: &Row, check: fn(&Row) -> Result<(), String>) -> Result<(), String> {
    let outcome = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name(row.case.to_string())
            .spawn_scoped(scope, || check(row))
            .unwrap()
            .join()
    });
    let result = outcome.unwrap_or_else(|panic| {
        let message = panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(ToString::to_string))
            .unwrap_or_else(|| "a panic".to_string());
        Err(message)
    });
    result.map_err(|error| format!("{} ({}): {error}", row.name, row.case))
}

#[cfg(feature = "check-bodies")]
fn check_body(row: &Row) -> Result<(), String> {
    let (parts, body) = (row.request)().into_parts();
    let client = (row.api)().test_client(()).check_bodies();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let reply = runtime.block_on(async {
        let body = axum::body::to_bytes(body, usize::MAX).await.ok()?;
        let mut request = client.request(parts.method, &parts.uri.to_string());
        if !body.is_empty() {
            request = request.bytes(body);
        }
        for (name, value) in &parts.headers {
            request = request.header(name.as_str(), value.to_str().unwrap());
        }
        Some(request.send().await)
    });
    let Some(reply) = reply else {
        assert_eq!(row.case, "multipart-error-stream-failed");
        return Ok(());
    };
    if reply.status().as_u16() == row.status {
        Ok(())
    } else {
        Err(format!("axum sent {}, not {}", reply.status(), row.status))
    }
}

#[cfg(feature = "check-bodies")]
#[test]
fn every_json_body_matches_the_schema_documented_for_it() {
    let failures: Vec<String> = rows()
        .iter()
        .filter(|row| matches!(row.truth, Truth::Documented))
        .filter_map(|row| run_with(row, check_body).err())
        .collect();

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

const FINDINGS: &[&str] = &["body", "response-error", "error-response-error"];

fn known_gap(case: &str, seen: &str, decision: &str) {
    let rows = rows();
    let row = rows.iter().find(|row| row.case == case).unwrap();
    let Err(failure) = run(row) else {
        panic!("the gap in {case} is closed, so drop its known-gap test ({decision})");
    };

    assert_eq!(failure, seen, "{case} changed: {decision}");
}

#[test]
fn body_content_type_is_a_known_gap() {
    known_gap(
        "body",
        "Body (body): axum sent 200 with no content-type and a body of 4 bytes, the document \
         has [\"application/octet-stream\"] under it",
        "D1 keeps the 0.3.2 document: Body is documented application/octet-stream",
    );
}

#[test]
fn response_error_body_is_a_known_gap() {
    known_gap(
        "response-error",
        "Response (response-error): axum sent 502 as text/plain, the document has [] under it",
        "D5 and D6 keep an empty default: the body is not known from the type",
    );
}

#[test]
fn error_response_body_is_a_known_gap() {
    known_gap(
        "error-response-error",
        "ErrorResponse (error-response-error): axum sent 409 as text/plain, the document has [] \
         under it",
        "D5 and D6 keep an empty default: the body is not known from the type",
    );
}

fn findings() -> Vec<&'static str> {
    [
        FINDINGS,
        #[cfg(feature = "extra")]
        extra::FINDINGS,
    ]
    .concat()
}

#[test]
fn every_row_passes_the_d10_rule() {
    let findings = findings();
    let failures: Vec<String> = rows()
        .iter()
        .filter(|row| !findings.contains(&row.case))
        .filter_map(|row| run(row).err())
        .collect();

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_case_is_named_once() {
    let rows = rows();
    let mut cases: Vec<&str> = rows.iter().map(|row| row.case).collect();
    cases.sort_unstable();
    cases.dedup();

    assert_eq!(cases.len(), rows.len());
    for finding in findings() {
        assert!(cases.contains(&finding), "{finding}");
    }
}
