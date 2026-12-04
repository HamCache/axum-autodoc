// Run: `cargo run -p axum-autodoc --example responses --features extra`, then open http://127.0.0.1:3006/openapi
use axum::Form;
use axum::Json;
use axum::body::Bytes;
use axum::extract::Extension;
use axum::http::header::SET_COOKIE;
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderMap, HeaderName, HeaderValue, Response as HttpResponse};
use axum::http::{StatusCode, header};
use axum::response::{
    AppendHeaders, Html, IntoResponse, IntoResponseParts, NoContent, Redirect, Response,
    ResponseParts,
};
use axum_autodoc::{ApiRouter, DocContext, DocOutput, Documented, OpenApi, api};
use axum_extra::TypedHeader;
use axum_extra::either::Either;
use axum_extra::extract::cookie::{Cookie, CookieJar};
use axum_extra::headers::CacheControl;
use axum_extra::json_lines::{AsResponse, JsonLines};
use axum_extra::response::{Attachment, Css, ErasedJson, JavaScript, Wasm};
use bytes::buf::Chain;
use bytes::{Buf, BytesMut};
use http_body_util::Full;
use schemars::JsonSchema;
use serde::Serialize;
use std::borrow::Cow;
use std::convert::Infallible;

#[derive(Clone, Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Notice {
    message: String,
}

#[derive(Clone)]
struct RequestId;

fn ann() -> User {
    User {
        id: 1,
        name: "Ann".to_string(),
    }
}

#[api(
    tag = "Parts",
    summary = "Headers and an optional header before the body"
)]
async fn optional_header() -> (Option<TypedHeader<CacheControl>>, Json<User>) {
    (
        Some(TypedHeader(CacheControl::new().with_no_cache())),
        Json(ann()),
    )
}

#[api(tag = "Parts", summary = "An extension before the body")]
async fn with_extension() -> (Extension<RequestId>, Json<User>) {
    (Extension(RequestId), Json(ann()))
}

#[api(tag = "Parts", summary = "Many parts, one of them a nested tuple")]
async fn many_parts() -> (
    (),
    Extensions,
    Extension<RequestId>,
    (HeaderMap, [(HeaderName, &'static str); 1]),
    Json<User>,
) {
    (
        (),
        Extensions::new(),
        Extension(RequestId),
        (
            HeaderMap::new(),
            [(HeaderName::from_static("x-region"), "eu")],
        ),
        Json(ann()),
    )
}

#[api(tag = "Parts", summary = "A status, then parts, then the body")]
async fn status_lead() -> (StatusCode, [(HeaderName, &'static str); 1], Json<User>) {
    (
        StatusCode::CREATED,
        [(HeaderName::from_static("x-region"), "eu")],
        Json(ann()),
    )
}

#[api(tag = "Parts", summary = "A Parts lead")]
async fn parts_lead() -> (Parts, Extension<RequestId>, Json<User>) {
    let mut parts = HttpResponse::new(()).into_parts().0;
    parts.status = StatusCode::ACCEPTED;
    (parts, Extension(RequestId), Json(ann()))
}

#[api(tag = "Parts", summary = "A Response<()> lead")]
async fn template_lead() -> (HttpResponse<()>, Extension<RequestId>, Json<User>) {
    let mut template = HttpResponse::new(());
    *template.status_mut() = StatusCode::ACCEPTED;
    (template, Extension(RequestId), Json(ann()))
}

#[api(tag = "Parts", summary = "A one-element tuple")]
async fn one_element() -> (Json<User>,) {
    (Json(ann()),)
}

#[api(tag = "Parts", summary = "Extensions alone")]
async fn bare_extensions() -> Extensions {
    Extensions::new()
}

#[api(tag = "Parts", summary = "An extension alone")]
async fn bare_extension() -> Extension<RequestId> {
    Extension(RequestId)
}

#[api(tag = "Parts", summary = "Headers appended before the body")]
async fn append_headers() -> (AppendHeaders<[(HeaderName, &'static str); 2]>, Json<User>) {
    (
        AppendHeaders([(SET_COOKIE, "a=1"), (SET_COOKIE, "b=2")]),
        Json(ann()),
    )
}

#[api(tag = "Parts", summary = "A header map alone")]
async fn bare_header_map() -> HeaderMap {
    HeaderMap::new()
}

#[api(tag = "Parts", summary = "A header array alone")]
async fn bare_header_array() -> [(HeaderName, &'static str); 1] {
    [(HeaderName::from_static("x-region"), "eu")]
}

#[api(tag = "Parts", summary = "Appended headers alone")]
async fn bare_append_headers() -> AppendHeaders<[(HeaderName, &'static str); 1]> {
    AppendHeaders([(SET_COOKIE, "a=1")])
}

#[api(tag = "Bodies", summary = "Bytes in a growable buffer")]
async fn bytes_mut() -> BytesMut {
    BytesMut::from(&b"user-api"[..])
}

#[api(tag = "Bodies", summary = "Bytes in a vector")]
async fn byte_vec() -> Vec<u8> {
    b"user-api".to_vec()
}

#[api(tag = "Bodies", summary = "Bytes in a boxed slice")]
async fn boxed_bytes() -> Box<[u8]> {
    Box::from(&b"user-api"[..])
}

#[api(tag = "Bodies", summary = "Bytes that are borrowed or owned")]
async fn cow_bytes() -> Cow<'static, [u8]> {
    Cow::Borrowed(b"user-api")
}

#[api(tag = "Bodies", summary = "Bytes in an array")]
async fn byte_array() -> [u8; 4] {
    *b"user"
}

#[api(tag = "Bodies", summary = "No content, axum's own")]
async fn axum_no_content() -> NoContent {
    NoContent
}

#[api(tag = "Bodies", summary = "A script")]
async fn script() -> JavaScript<&'static str> {
    JavaScript("console.log('ready');")
}

#[api(tag = "Bodies", summary = "A style sheet")]
async fn style() -> Css<&'static str> {
    Css("body { margin: 0 }")
}

#[api(tag = "Bodies", summary = "A WebAssembly module")]
async fn module() -> Wasm<&'static [u8]> {
    Wasm(b"\0asm\x01\0\0\0")
}

#[api(tag = "Bodies", summary = "Two buffers read as one")]
async fn chained() -> Chain<Bytes, Bytes> {
    Bytes::from_static(b"head").chain(Bytes::from_static(b"tail"))
}

#[api(tag = "Bodies", summary = "A page")]
async fn page() -> Html<&'static str> {
    Html("<h1>Users</h1>")
}

#[api(tag = "Bodies", summary = "A form response")]
async fn form() -> Form<User> {
    Form(ann())
}

#[api(tag = "Bodies", summary = "JSON of any shape")]
async fn erased() -> ErasedJson {
    ErasedJson::new(ann())
}

#[api(tag = "Bodies", summary = "A download")]
async fn download() -> Attachment<String> {
    Attachment::new("id,name\n1,Ann\n".to_string())
        .filename("users.csv")
        .content_type("text/csv")
}

#[api(tag = "Bodies", summary = "A stream of JSON lines")]
async fn lines()
-> JsonLines<futures_util::stream::Iter<std::vec::IntoIter<Result<User, Infallible>>>, AsResponse> {
    JsonLines::new(futures_util::stream::iter(vec![Ok(ann())]))
}

#[api(tag = "Bodies", summary = "One of two bodies")]
async fn either() -> Either<Json<User>, Html<String>> {
    Either::E1(Json(ann()))
}

#[api(tag = "Headers", summary = "A cookie")]
async fn cookie(jar: CookieJar) -> (CookieJar, Json<User>) {
    (jar.add(Cookie::new("session", "abc")), Json(ann()))
}

#[api(tag = "Headers", summary = "A typed header")]
async fn cache_control() -> (TypedHeader<CacheControl>, Json<User>) {
    (
        TypedHeader(CacheControl::new().with_no_store()),
        Json(ann()),
    )
}

#[api(tag = "Redirects", summary = "Send the caller elsewhere")]
async fn moved() -> Redirect {
    Redirect::permanent("/users/1")
}

#[api(tag = "Plain errors", summary = "A status as the error")]
async fn status_error() -> Result<Json<User>, StatusCode> {
    Err(StatusCode::NOT_FOUND)
}

#[api(tag = "Plain errors", summary = "A status and a text as the error")]
async fn text_error() -> Result<Json<User>, (StatusCode, String)> {
    Err((StatusCode::BAD_REQUEST, "no such user".to_string()))
}

#[api(tag = "Plain errors", summary = "A redirect as the error")]
async fn redirect_error() -> Result<Json<User>, Redirect> {
    Err(Redirect::to("/login"))
}

#[api(tag = "Plain errors", summary = "An error that cannot happen")]
async fn never_fails() -> Result<Json<User>, Infallible> {
    Ok(Json(ann()))
}

#[api(
    tag = "By hand",
    summary = "A response built by hand",
    response(200, "The service banner")
)]
async fn banner() -> Response {
    (StatusCode::OK, "user-api").into_response()
}

#[api(
    tag = "By hand",
    summary = "A response with another body type",
    response(200, "The service banner")
)]
async fn banner_body() -> HttpResponse<Full<Bytes>> {
    HttpResponse::new(Full::new(Bytes::from_static(b"user-api")))
}

#[api(
    tag = "By hand",
    summary = "Parts returned alone",
    response(202, "Accepted for processing")
)]
async fn accepted() -> Parts {
    let mut parts = HttpResponse::new(()).into_parts().0;
    parts.status = StatusCode::ACCEPTED;
    parts
}

struct ServedBy(&'static str);

impl IntoResponseParts for ServedBy {
    type Error = Infallible;

    fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        res.headers_mut().insert(
            HeaderName::from_static("x-served-by"),
            HeaderValue::from_static(self.0),
        );
        Ok(res)
    }
}

#[api(tag = "By hand", summary = "A part of your own")]
async fn served_by() -> Documented<(ServedBy, Json<User>), Json<User>> {
    Documented::new((ServedBy("api-1"), Json(ann())))
}

struct Maintenance {
    retry_after_seconds: u32,
}

impl IntoResponse for Maintenance {
    fn into_response(self) -> Response {
        let notice = Notice {
            message: "Down for maintenance".to_string(),
        };
        (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::RETRY_AFTER, self.retry_after_seconds.to_string())],
            Json(notice),
        )
            .into_response()
    }
}

impl DocOutput for Maintenance {
    fn describe(cx: &mut DocContext<'_>) {
        cx.json_response::<Notice>(503, "Down for maintenance");
    }
}

#[api(tag = "By hand", summary = "A response type of your own")]
async fn maintenance() -> Maintenance {
    Maintenance {
        retry_after_seconds: 120,
    }
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Responses").version("1.0.0"))
        .get("/parts/optional-header", optional_header)
        .get("/parts/extension", with_extension)
        .get("/parts/many", many_parts)
        .get("/parts/status-lead", status_lead)
        .get("/parts/parts-lead", parts_lead)
        .get("/parts/template-lead", template_lead)
        .get("/parts/one-element", one_element)
        .get("/parts/extensions", bare_extensions)
        .get("/parts/extension-alone", bare_extension)
        .get("/parts/append-headers", append_headers)
        .get("/parts/header-map", bare_header_map)
        .get("/parts/header-array", bare_header_array)
        .get("/parts/append-headers-alone", bare_append_headers)
        .get("/bodies/no-content", axum_no_content)
        .get("/bodies/bytes-mut", bytes_mut)
        .get("/bodies/byte-vec", byte_vec)
        .get("/bodies/boxed-bytes", boxed_bytes)
        .get("/bodies/cow-bytes", cow_bytes)
        .get("/bodies/byte-array", byte_array)
        .get("/bodies/script.js", script)
        .get("/bodies/style.css", style)
        .get("/bodies/module.wasm", module)
        .get("/bodies/chain", chained)
        .get("/bodies/page", page)
        .get("/bodies/form", form)
        .get("/bodies/erased", erased)
        .get("/bodies/download", download)
        .get("/bodies/lines", lines)
        .get("/bodies/either", either)
        .get("/headers/cookie", cookie)
        .get("/headers/cache-control", cache_control)
        .get("/redirects/moved", moved)
        .get("/plain-errors/status", status_error)
        .get("/plain-errors/text", text_error)
        .get("/plain-errors/redirect", redirect_error)
        .get("/plain-errors/never", never_fails)
        .get("/by-hand/banner", banner)
        .get("/by-hand/banner-body", banner_body)
        .get("/by-hand/accepted", accepted)
        .get("/by-hand/served-by", served_by)
        .get("/by-hand/maintenance", maintenance)
        .try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3006").await?;
    println!("docs page: http://127.0.0.1:3006/openapi");
    println!("document: http://127.0.0.1:3006/openapi/json");
    axum::serve(listener, app).await?;
    Ok(())
}
