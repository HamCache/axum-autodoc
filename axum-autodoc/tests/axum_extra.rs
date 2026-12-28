#![cfg(feature = "extra")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, DocContext, DocInput};
#[cfg(not(autodoc_disabled))]
use axum_autodoc::{OpenApi, SecurityScheme};
use axum_extra::TypedHeader;
use axum_extra::either::{Either, Either3};
#[allow(deprecated)]
use axum_extra::extract::Host;
use axum_extra::extract::cookie::{Cookie, CookieJar, Key, PrivateCookieJar, SignedCookieJar};
use axum_extra::extract::{Form, JsonLines, OptionalQuery, Query, WithRejection};
use axum_extra::headers::{CacheControl, UserAgent};
use axum_extra::response::{Attachment, ErasedJson};
use common::{Reply, get, send};
#[cfg(not(autodoc_disabled))]
use common::{spec, status_codes};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::future::{Future, ready};

#[derive(Clone)]
struct AppState {
    key: Key,
}

impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.key.clone()
    }
}

struct Teapot;

impl From<axum::extract::rejection::JsonRejection> for Teapot {
    fn from(_: axum::extract::rejection::JsonRejection) -> Self {
        Self
    }
}

impl IntoResponse for Teapot {
    fn into_response(self) -> Response {
        (StatusCode::IM_A_TEAPOT, "custom").into_response()
    }
}

#[derive(Deserialize, JsonSchema)]
struct Filter {
    q: String,
    #[serde(default)]
    tags: Vec<String>,
    limit: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
struct Login {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Notice {
    text: String,
}

struct Gate;

impl<S: Send + Sync> FromRequestParts<S> for Gate {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(if parts.headers.contains_key("x-gate") {
            Ok(Self)
        } else {
            Err(StatusCode::UNAUTHORIZED)
        })
    }
}

impl DocInput for Gate {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(401, "gate closed");
    }
}

#[cfg(not(autodoc_disabled))]
struct Badge;

#[cfg(not(autodoc_disabled))]
impl<S: Send + Sync> FromRequestParts<S> for Badge {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(if parts.headers.contains_key("x-badge") {
            Ok(Self)
        } else {
            Err(StatusCode::UNAUTHORIZED)
        })
    }
}

#[cfg(not(autodoc_disabled))]
impl DocInput for Badge {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme("badge", SecurityScheme::bearer_jwt());
        cx.response(401, "no badge");
    }
}

#[cfg(not(autodoc_disabled))]
async fn either_badge_first(either: Either<Badge, Query<Filter>>) -> String {
    match either {
        Either::E1(Badge) => "badge".to_string(),
        Either::E2(Query(f)) => format!("query {}", f.q),
    }
}

#[cfg(not(autodoc_disabled))]
async fn either_badge_last(either: Either<Query<Filter>, Badge>) -> String {
    match either {
        Either::E1(Query(f)) => format!("query {}", f.q),
        Either::E2(Badge) => "badge".to_string(),
    }
}

#[cfg(not(autodoc_disabled))]
async fn either_badges(either: Either<Badge, Badge>) -> String {
    match either {
        Either::E1(Badge) | Either::E2(Badge) => "badge".to_string(),
    }
}

#[cfg(not(autodoc_disabled))]
async fn either_then_badge(_either: Either<Badge, Query<Filter>>, Badge: Badge) -> &'static str {
    "badge"
}

#[cfg(not(autodoc_disabled))]
async fn badge_then_either(Badge: Badge, _either: Either<Badge, Query<Filter>>) -> &'static str {
    "badge"
}

fn user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

async fn typed(TypedHeader(agent): TypedHeader<UserAgent>) -> String {
    agent.as_str().to_string()
}

async fn optional_typed(agent: Option<TypedHeader<UserAgent>>) -> String {
    agent.map_or_else(
        || "none".to_string(),
        |TypedHeader(a)| a.as_str().to_string(),
    )
}

async fn jar_in(jar: CookieJar) -> String {
    jar.get("sid")
        .map_or_else(String::new, |c| c.value().to_string())
}

async fn jar_out(jar: CookieJar) -> (CookieJar, Json<User>) {
    (jar.add(Cookie::new("sid", "9")), user())
}

async fn jar_alone(jar: CookieJar) -> CookieJar {
    jar.add(Cookie::new("sid", "7"))
}

async fn jar_status(jar: CookieJar) -> (StatusCode, CookieJar, Json<User>) {
    (
        StatusCode::CREATED,
        jar.add(Cookie::new("sid", "5")),
        user(),
    )
}

async fn header_out() -> (TypedHeader<CacheControl>, Json<User>) {
    (TypedHeader(CacheControl::new().with_no_cache()), user())
}

async fn header_alone() -> TypedHeader<CacheControl> {
    TypedHeader(CacheControl::new().with_no_store())
}

async fn header_status() -> (StatusCode, TypedHeader<CacheControl>, Json<User>) {
    (
        StatusCode::ACCEPTED,
        TypedHeader(CacheControl::new().with_no_cache()),
        user(),
    )
}

async fn query(Query(f): Query<Filter>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"q": f.q, "tags": f.tags, "limit": f.limit}))
}

async fn optional_query(OptionalQuery(f): OptionalQuery<Filter>) -> String {
    f.map_or_else(|| "none".to_string(), |f| f.q)
}

async fn form_post(Form(login): Form<Login>) -> Json<User> {
    Json(User { name: login.name })
}

async fn form_get(Form(f): Form<Filter>) -> String {
    f.q
}

#[allow(deprecated)]
async fn host(Host(host): Host) -> String {
    host
}

async fn signed_in(jar: SignedCookieJar) -> String {
    jar.get("sid")
        .map_or_else(String::new, |c| c.value().to_string())
}

async fn signed_out(jar: SignedCookieJar) -> (SignedCookieJar, Json<User>) {
    (jar.add(Cookie::new("sid", "s1")), user())
}

async fn signed_alone(jar: SignedCookieJar) -> SignedCookieJar {
    jar.add(Cookie::new("sid", "s2"))
}

async fn private_in(jar: PrivateCookieJar) -> String {
    jar.get("sid")
        .map_or_else(String::new, |c| c.value().to_string())
}

async fn private_out(jar: PrivateCookieJar) -> (StatusCode, PrivateCookieJar, Json<User>) {
    (
        StatusCode::CREATED,
        jar.add(Cookie::new("sid", "p1")),
        user(),
    )
}

async fn private_alone(jar: PrivateCookieJar) -> PrivateCookieJar {
    jar.add(Cookie::new("sid", "p2"))
}

async fn jar_header_out(jar: CookieJar) -> (CookieJar, TypedHeader<CacheControl>, Json<User>) {
    (
        jar.add(Cookie::new("sid", "3")),
        TypedHeader(CacheControl::new().with_no_cache()),
        user(),
    )
}

async fn status_jar_header_out(
    jar: CookieJar,
) -> (StatusCode, CookieJar, TypedHeader<CacheControl>, Json<User>) {
    (
        StatusCode::CREATED,
        jar.add(Cookie::new("sid", "4")),
        TypedHeader(CacheControl::new().with_no_store()),
        user(),
    )
}

async fn with_rejection(
    WithRejection(Json(login), _): WithRejection<Json<Login>, Teapot>,
) -> String {
    login.name
}

async fn lines_in(_lines: JsonLines<Login>) -> &'static str {
    "ok"
}

async fn lines_out() -> JsonLines<
    futures_util::stream::Iter<std::vec::IntoIter<Result<User, std::convert::Infallible>>>,
    axum_extra::json_lines::AsResponse,
> {
    JsonLines::new(futures_util::stream::iter(vec![
        Ok(User {
            name: "ann".to_string(),
        }),
        Ok(User {
            name: "bob".to_string(),
        }),
    ]))
}

async fn erased() -> ErasedJson {
    ErasedJson::new(User {
        name: "ann".to_string(),
    })
}

async fn attachment_bytes() -> Attachment<Vec<u8>> {
    Attachment::new(vec![1, 2, 3]).filename("a.bin")
}

async fn attachment_text() -> Attachment<String> {
    Attachment::new("hello".to_string())
        .filename("a.toml")
        .content_type("text/x-toml")
}

async fn either_in(either: Either<TypedHeader<UserAgent>, Query<Filter>>) -> String {
    match either {
        Either::E1(TypedHeader(agent)) => format!("agent {}", agent.as_str()),
        Either::E2(Query(f)) => format!("query {}", f.q),
    }
}

async fn either_last(either: Either<Query<Filter>, Gate>) -> String {
    match either {
        Either::E1(Query(f)) => format!("query {}", f.q),
        Either::E2(Gate) => "gate".to_string(),
    }
}

async fn either_json(Query(f): Query<Filter>) -> Either<Json<User>, Json<Notice>> {
    if f.q == "user" {
        Either::E1(user())
    } else {
        Either::E2(Json(Notice { text: f.q }))
    }
}

async fn either_out(Query(f): Query<Filter>) -> Either<Json<User>, (StatusCode, String)> {
    if f.q == "ok" {
        Either::E1(user())
    } else {
        Either::E2((StatusCode::NOT_FOUND, "missing".to_string()))
    }
}

async fn either3_out() -> Either3<Json<User>, &'static str, StatusCode> {
    Either3::E3(StatusCode::GONE)
}

fn app() -> axum::Router {
    let router = ApiRouter::new()
        .get("/typed", typed)
        .get("/optional-typed", optional_typed)
        .get("/jar-in", jar_in)
        .get("/jar-out", jar_out)
        .get("/jar-alone", jar_alone)
        .get("/jar-status", jar_status)
        .get("/header-out", header_out)
        .get("/header-alone", header_alone)
        .get("/header-status", header_status)
        .get("/query", query)
        .get("/optional-query", optional_query)
        .post("/form", form_post)
        .get("/form", form_get)
        .get("/host", host)
        .get("/signed-in", signed_in)
        .get("/signed-out", signed_out)
        .get("/signed-alone", signed_alone)
        .get("/private-in", private_in)
        .get("/private-out", private_out)
        .get("/private-alone", private_alone)
        .get("/jar-header-out", jar_header_out)
        .get("/status-jar-header-out", status_jar_header_out)
        .post("/with-rejection", with_rejection)
        .post("/lines-in", lines_in)
        .get("/erased", erased)
        .get("/attachment-bytes", attachment_bytes)
        .get("/attachment-text", attachment_text)
        .get("/either-in", either_in)
        .get("/either-last", either_last)
        .get("/either-json", either_json)
        .get("/either-out", either_out)
        .get("/either3-out", either3_out);
    let router = router.get("/lines-out", lines_out);
    router.finish(AppState {
        key: Key::from(&[7u8; 64]),
    })
}

async fn call(uri: &str, headers: &[(&str, &str)]) -> Reply {
    let mut builder = Request::get(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    send(&app(), builder.body(Body::empty()).unwrap()).await
}

async fn post_form(body: &str, content_type: &str) -> Reply {
    let request = Request::post("/form")
        .header("content-type", content_type)
        .body(Body::from(body.to_string()))
        .unwrap();
    send(&app(), request).await
}

#[tokio::test]
async fn typed_header_reads_the_header() {
    let reply = call("/typed", &[("user-agent", "probe/1")]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body, "probe/1");
}

#[tokio::test]
async fn typed_header_rejects_a_missing_header_with_400() {
    let reply = call("/typed", &[]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body, "Header of type `user-agent` was missing");
}

#[tokio::test]
async fn optional_typed_header_is_none_when_absent() {
    assert_eq!(call("/optional-typed", &[]).await.body, "none");
    let reply = call("/optional-typed", &[("user-agent", "probe/2")]).await;
    assert_eq!(reply.body, "probe/2");
}

#[tokio::test]
async fn cookie_jar_reads_and_sets_cookies() {
    assert_eq!(call("/jar-in", &[("cookie", "sid=42")]).await.body, "42");
    let reply = call("/jar-out", &[]).await;
    assert_eq!(reply.headers["set-cookie"], "sid=9");
    assert_eq!(reply.json()["name"], "ann");
    assert_eq!(call("/jar-alone", &[]).await.headers["set-cookie"], "sid=7");
    let created = call("/jar-status", &[]).await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.headers["set-cookie"], "sid=5");
}

#[tokio::test]
async fn typed_header_responses_set_the_header() {
    assert_eq!(
        call("/header-out", &[]).await.headers["cache-control"],
        "no-cache"
    );
    assert_eq!(
        call("/header-alone", &[]).await.headers["cache-control"],
        "no-store"
    );
    let accepted = call("/header-status", &[]).await;
    assert_eq!(accepted.status, StatusCode::ACCEPTED);
    assert_eq!(accepted.headers["cache-control"], "no-cache");
}

#[tokio::test]
async fn query_collects_repeated_keys_into_arrays() {
    let reply = call("/query?q=x&tags=a&tags=b&limit=3", &[]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        serde_json::json!({"q": "x", "tags": ["a", "b"], "limit": 3})
    );
}

#[tokio::test]
async fn query_rejects_a_missing_field_with_400() {
    assert_eq!(call("/query", &[]).await.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn optional_query_is_none_without_a_query_string() {
    assert_eq!(call("/optional-query", &[]).await.body, "none");
    assert_eq!(call("/optional-query?q=hit", &[]).await.body, "hit");
    assert_eq!(
        call("/optional-query?limit=1", &[]).await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn form_reads_a_body_on_post_and_the_query_on_get() {
    let ok = post_form("name=bob", "application/x-www-form-urlencoded").await;
    assert_eq!(ok.json()["name"], "bob");
    assert_eq!(call("/form?q=lookup", &[]).await.body, "lookup");
}

#[tokio::test]
async fn form_rejects_the_wrong_content_type_and_a_bad_body() {
    assert_eq!(
        post_form("name=bob", "application/json").await.status,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
    assert_eq!(
        post_form("other=1", "application/x-www-form-urlencoded")
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(call("/form", &[]).await.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn host_reads_the_host_header() {
    assert_eq!(
        call("/host", &[("host", "example.test")]).await.body,
        "example.test"
    );
}

#[tokio::test]
async fn either_extractor_takes_the_first_side_that_succeeds() {
    assert_eq!(
        call("/either-in", &[("user-agent", "probe/3")]).await.body,
        "agent probe/3"
    );
    assert_eq!(call("/either-in?q=hit", &[]).await.body, "query hit");
    assert_eq!(
        call("/either-in", &[]).await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn either_extractor_rejects_with_the_last_sides_rejection() {
    assert_eq!(
        call("/either-last", &[]).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(call("/either-last?q=hit", &[]).await.body, "query hit");
    assert_eq!(
        call("/either-last?limit=x", &[("x-gate", "1")]).await.body,
        "gate"
    );
}

#[tokio::test]
async fn either_responses_follow_the_side_returned() {
    assert_eq!(call("/either-out?q=ok", &[]).await.json()["name"], "ann");
    let missing = call("/either-out?q=no", &[]).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.body, "missing");
    assert_eq!(call("/either3-out", &[]).await.status, StatusCode::GONE);
}

#[tokio::test]
async fn the_router_serves_requests_unchanged() {
    assert_eq!(get(&app(), "/jar-in").await.status, StatusCode::OK);
}

#[cfg(not(autodoc_disabled))]
fn plain(status: &str, op: &serde_json::Value) -> serde_json::Value {
    op["responses"][status]["content"]["text/plain"]["schema"].clone()
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn typed_header_documents_a_required_string_header_and_a_400() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/typed"]["get"];
    assert_eq!(
        op["parameters"],
        serde_json::json!([{
            "name": "user-agent",
            "in": "header",
            "required": true,
            "schema": {"type": "string"}
        }])
    );
    assert_eq!(status_codes(op), vec!["200", "400"]);
    assert_eq!(plain("400", op), serde_json::json!({"type": "string"}));
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn optional_typed_header_is_not_required() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/optional-typed"]["get"];
    assert_eq!(op["parameters"][0]["name"], "user-agent");
    assert_ne!(op["parameters"][0]["required"], true);
    assert_eq!(status_codes(op), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn cookie_jar_documents_no_parameters_and_adds_nothing_to_the_response() {
    let s = spec(&app()).await;
    let input = &s["paths"]["/jar-in"]["get"];
    assert!(input["parameters"].as_array().is_none_or(Vec::is_empty));
    assert_eq!(status_codes(input), vec!["200"]);
    let out = &s["paths"]["/jar-out"]["get"];
    assert_eq!(status_codes(out), vec!["200"]);
    assert_eq!(
        out["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    let alone = &s["paths"]["/jar-alone"]["get"];
    assert_eq!(status_codes(alone), vec!["200"]);
    assert!(alone["responses"]["200"].get("content").is_none());
    let status = &s["paths"]["/jar-status"]["get"];
    assert_eq!(status_codes(status), vec!["default"]);
    assert_eq!(
        status["responses"]["default"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn typed_header_responses_document_the_body_only() {
    let s = spec(&app()).await;
    let out = &s["paths"]["/header-out"]["get"];
    assert_eq!(status_codes(out), vec!["200"]);
    assert_eq!(
        out["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    let alone = &s["paths"]["/header-alone"]["get"];
    assert_eq!(status_codes(alone), vec!["200"]);
    assert!(alone["responses"]["200"].get("content").is_none());
    let status = &s["paths"]["/header-status"]["get"];
    assert_eq!(status_codes(status), vec!["default"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn query_documents_parameters_with_arrays() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/query"]["get"];
    let params = op["parameters"].as_array().unwrap();
    let by_name = |name: &str| params.iter().find(|p| p["name"] == name).unwrap().clone();
    assert!(params.iter().all(|p| p["in"] == "query"));
    assert_eq!(by_name("q")["required"], true);
    assert_ne!(by_name("tags")["required"], true);
    assert_eq!(by_name("tags")["schema"]["type"], "array");
    assert_ne!(by_name("limit")["required"], true);
    assert_eq!(status_codes(op), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn optional_query_documents_every_parameter_as_optional() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/optional-query"]["get"];
    let params = op["parameters"].as_array().unwrap();
    assert_eq!(params.len(), 3);
    assert!(params.iter().all(|p| p["required"] != true));
    assert_eq!(status_codes(op), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn form_documents_a_body_on_post_and_query_parameters_on_get() {
    let s = spec(&app()).await;
    let post = &s["paths"]["/form"]["post"];
    assert_eq!(
        post["requestBody"]["content"]["application/x-www-form-urlencoded"]["schema"]["$ref"],
        "#/components/schemas/Login"
    );
    assert_eq!(status_codes(post), vec!["200", "400", "413", "415", "422"]);
    let read = &s["paths"]["/form"]["get"];
    assert!(read.get("requestBody").is_none());
    assert_eq!(read["parameters"].as_array().unwrap().len(), 3);
    assert_eq!(status_codes(read), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn host_documents_no_parameter_and_its_400() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/host"]["get"];
    assert!(op["parameters"].as_array().is_none_or(Vec::is_empty));
    assert_eq!(status_codes(op), vec!["200", "400"]);
    assert_eq!(
        op["responses"]["400"]["content"]["text/plain"]["schema"],
        serde_json::json!({"type": "string"})
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_extractor_documents_both_sides_as_optional_and_the_last_rejection() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/either-in"]["get"];
    let params = op["parameters"].as_array().unwrap();
    let names: Vec<_> = params.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["user-agent", "limit", "q", "tags"]);
    assert!(params.iter().all(|p| p["required"] != true));
    assert_eq!(status_codes(op), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_responses_document_the_union_of_both_sides() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/either-out"]["get"];
    assert_eq!(status_codes(op), vec!["200", "400", "default"]);
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    assert_eq!(plain("default", op), serde_json::json!({"type": "string"}));
    let three = &s["paths"]["/either3-out"]["get"];
    assert_eq!(status_codes(three), vec!["200", "default"]);
    let contents: Vec<_> = three["responses"]["200"]["content"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(contents, vec!["application/json", "text/plain"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_responses_on_one_content_type_become_a_one_of() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/either-json"]["get"];
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"],
        serde_json::json!({"oneOf": [
            {"$ref": "#/components/schemas/User"},
            {"$ref": "#/components/schemas/Notice"}
        ]})
    );
    assert!(s["components"]["schemas"]["Notice"].is_object());
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_extractor_allows_anonymous_requests_when_one_side_needs_no_security() {
    let app = ApiRouter::new()
        .get("/badge-first", either_badge_first)
        .get("/badge-last", either_badge_last)
        .get("/badges", either_badges)
        .finish(());
    let s = spec(&app).await;
    let anonymous = serde_json::json!([{}, {"badge": []}]);
    assert_eq!(s["paths"]["/badge-first"]["get"]["security"], anonymous);
    assert_eq!(s["paths"]["/badge-last"]["get"]["security"], anonymous);
    assert_eq!(
        s["paths"]["/badges"]["get"]["security"],
        serde_json::json!([{"badge": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_extractor_before_a_required_secured_extractor_allows_no_anonymous_requests() {
    let app = ApiRouter::new()
        .get("/either-then-badge", either_then_badge)
        .finish(());
    let s = spec(&app).await;
    assert_eq!(
        s["paths"]["/either-then-badge"]["get"]["security"],
        serde_json::json!([{"badge": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_extractor_after_a_required_secured_extractor_allows_no_anonymous_requests() {
    let app = ApiRouter::new()
        .get("/badge-then-either", badge_then_either)
        .finish(());
    let s = spec(&app).await;
    assert_eq!(
        s["paths"]["/badge-then-either"]["get"]["security"],
        serde_json::json!([{"badge": []}])
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn either_extractor_documents_only_the_last_sides_rejection() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/either-last"]["get"];
    assert_eq!(status_codes(op), vec!["200", "401"]);
    assert!(
        op["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["required"] != true)
    );
}

#[tokio::test]
async fn host_rejects_a_request_without_a_host_with_400() {
    let request = Request::get("/host").body(Body::empty()).unwrap();
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body, "No host found in request");
    assert!(
        reply.headers["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/plain")
    );
}

fn set_cookie_names(reply: &Reply) -> Vec<String> {
    reply
        .headers
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().split('=').next().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn signed_and_private_jars_set_cookies_without_the_plain_value() {
    for uri in [
        "/signed-out",
        "/signed-alone",
        "/private-out",
        "/private-alone",
    ] {
        let reply = call(uri, &[]).await;
        assert_eq!(set_cookie_names(&reply), vec!["sid"], "{uri}");
        let cookie = reply.headers["set-cookie"].to_str().unwrap();
        assert!(
            !cookie.contains("=s1;") && !cookie.contains("=p1;"),
            "{uri}"
        );
    }
    assert_eq!(call("/private-out", &[]).await.status, StatusCode::CREATED);
}

#[tokio::test]
async fn signed_and_private_jars_never_reject() {
    assert_eq!(call("/signed-in", &[]).await.status, StatusCode::OK);
    assert_eq!(
        call("/private-in", &[("cookie", "sid=forged")]).await.body,
        ""
    );
}

#[tokio::test]
async fn with_rejection_replaces_the_inner_rejection() {
    let request = Request::post("/with-rejection")
        .header("content-type", "application/json")
        .body(Body::from("{"))
        .unwrap();
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::IM_A_TEAPOT);
    assert_eq!(reply.body, "custom");
    let request = Request::post("/with-rejection")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":"ann"}"#))
        .unwrap();
    assert_eq!(send(&app(), request).await.body, "ann");
}

#[tokio::test]
async fn json_lines_extractor_never_rejects_a_body() {
    let request = Request::post("/lines-in")
        .body(Body::from("{\"name\":\"a\"}\nnot json\n"))
        .unwrap();
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::OK);
}

#[tokio::test]
async fn json_lines_response_streams_one_object_per_line_and_sets_no_content_type() {
    let reply = call("/lines-out", &[]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body, "{\"name\":\"ann\"}\n{\"name\":\"bob\"}\n");
    assert!(reply.headers.get("content-type").is_none());
}

#[tokio::test]
async fn erased_json_serves_json() {
    let reply = call("/erased", &[]).await;
    assert_eq!(reply.headers["content-type"], "application/json");
    assert_eq!(reply.json()["name"], "ann");
}

#[tokio::test]
async fn attachments_set_content_disposition_and_the_chosen_content_type() {
    let bytes = call("/attachment-bytes", &[]).await;
    assert_eq!(
        bytes.headers["content-disposition"],
        "attachment; filename=\"a.bin\""
    );
    let text = call("/attachment-text", &[]).await;
    assert_eq!(text.headers["content-type"], "text/x-toml");
    assert_eq!(text.body, "hello");
}

#[tokio::test]
async fn longer_part_tuples_with_cookies_and_headers_respond() {
    let reply = call("/jar-header-out", &[]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.headers["cache-control"], "no-cache");
    assert_eq!(set_cookie_names(&reply), vec!["sid"]);
    let reply = call("/status-jar-header-out", &[]).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.headers["cache-control"], "no-store");
    assert_eq!(reply.json()["name"], "ann");
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn signed_and_private_jars_document_nothing_in_and_an_empty_200_out() {
    let s = spec(&app()).await;
    for path in ["/signed-in", "/private-in"] {
        let op = &s["paths"][path]["get"];
        assert!(
            op["parameters"].as_array().is_none_or(Vec::is_empty),
            "{path}"
        );
        assert_eq!(status_codes(op), vec!["200"], "{path}");
    }
    for path in ["/signed-alone", "/private-alone"] {
        let op = &s["paths"][path]["get"];
        assert_eq!(status_codes(op), vec!["200"], "{path}");
        assert!(op["responses"]["200"].get("content").is_none(), "{path}");
    }
    let signed = &s["paths"]["/signed-out"]["get"];
    assert_eq!(status_codes(signed), vec!["200"]);
    assert_eq!(
        signed["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    let private = &s["paths"]["/private-out"]["get"];
    assert_eq!(status_codes(private), vec!["default"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn longer_part_tuples_document_the_body_alone() {
    let s = spec(&app()).await;
    let plain = &s["paths"]["/jar-header-out"]["get"];
    assert_eq!(status_codes(plain), vec!["200"]);
    assert_eq!(
        plain["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    let status = &s["paths"]["/status-jar-header-out"]["get"];
    assert_eq!(status_codes(status), vec!["default"]);
    assert_eq!(
        status["responses"]["default"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn with_rejection_documents_the_inner_input_and_a_default_for_its_own_rejection() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/with-rejection"]["post"];
    assert_eq!(
        op["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Login"
    );
    assert_eq!(status_codes(op), vec!["200", "default"]);
}

#[cfg(feature = "test-client")]
#[tokio::test]
async fn the_test_client_accepts_the_custom_rejection_of_with_rejection() {
    let client = ApiRouter::new()
        .post("/with-rejection", with_rejection)
        .test_client(());
    let response = client
        .post("/with-rejection")
        .header("content-type", "application/json")
        .text("{")
        .send()
        .await;
    assert_eq!(response.status(), StatusCode::IM_A_TEAPOT);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn json_lines_input_is_a_sequence_of_json_values_under_3_2_and_no_rejection() {
    let s = spec(&app()).await;
    assert_eq!(s["openapi"], "3.2.0");
    let op = &s["paths"]["/lines-in"]["post"];
    assert_eq!(
        op["requestBody"]["content"]["application/jsonl"],
        serde_json::json!({"itemSchema": {"$ref": "#/components/schemas/Login"}})
    );
    assert_eq!(status_codes(op), vec!["200"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn json_lines_output_is_a_sequence_of_json_values_under_3_2() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/lines-out"]["get"];
    assert_eq!(
        op["responses"]["200"]["content"]["application/jsonl"],
        serde_json::json!({"itemSchema": {"$ref": "#/components/schemas/User"}})
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn json_lines_keep_a_jsonl_string_under_3_1() {
    let app = ApiRouter::new()
        .openapi(OpenApi::new().spec_version(axum_autodoc::OpenApiVersion::V3_1))
        .post("/lines-in", lines_in)
        .finish(());
    let s = spec(&app).await;
    assert_eq!(
        s["paths"]["/lines-in"]["post"]["requestBody"]["content"]["application/jsonl"],
        serde_json::json!({"schema": {"type": "string"}, "x-autodoc-item-schema": {"$ref": "#/components/schemas/Login"}})
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn erased_json_documents_an_open_json_schema_and_a_500() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/erased"]["get"];
    assert_eq!(status_codes(op), vec!["200", "500"]);
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"],
        serde_json::json!({})
    );
    assert_eq!(
        op["responses"]["500"]["content"]["text/plain"]["schema"],
        serde_json::json!({"type": "string"})
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn attachment_documents_the_wrapped_responses_content() {
    let s = spec(&app()).await;
    let bytes = &s["paths"]["/attachment-bytes"]["get"];
    assert_eq!(status_codes(bytes), vec!["200"]);
    assert!(bytes["responses"]["200"]["content"]["application/octet-stream"].is_object());
    let text = &s["paths"]["/attachment-text"]["get"];
    assert!(text["responses"]["200"]["content"]["text/plain"].is_object());
}

#[cfg(not(autodoc_disabled))]
mod form_method_and_either_headers {
    use super::*;
    use axum_autodoc::routing::options;

    #[derive(Deserialize, JsonSchema)]
    struct Probe {
        name: String,
    }

    async fn probe(Form(probe): Form<Probe>) -> String {
        probe.name
    }

    fn download(json: bool) -> Either<Attachment<String>, Json<u8>> {
        if json {
            Either::E2(Json(1))
        } else {
            Either::E1(Attachment::new("x".to_string()).filename("x.txt"))
        }
    }

    async fn attachment_first() -> Either<Attachment<String>, Json<u8>> {
        download(true)
    }

    async fn json_first() -> Either<Json<u8>, Attachment<String>> {
        match download(false) {
            Either::E1(a) => Either::E2(a),
            Either::E2(j) => Either::E1(j),
        }
    }

    #[tokio::test]
    async fn extra_form_on_options_is_documented_where_axum_extra_reads_it() {
        let app = ApiRouter::new().route("/probe", options(probe)).finish(());
        let request = Request::builder()
            .method("OPTIONS")
            .uri("/probe")
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::from("name=body"))
            .unwrap();
        let reply = send(&app, request).await;
        assert_eq!(
            reply.status,
            StatusCode::OK,
            "axum-extra reads the form from the OPTIONS body"
        );

        let operation = &spec(&app).await["paths"]["/probe"]["options"];
        assert!(
            operation["requestBody"]["content"]["application/x-www-form-urlencoded"].is_object(),
            "documented as {operation}"
        );
        assert!(
            operation.get("parameters").is_none(),
            "documented as {operation}"
        );
    }

    #[tokio::test]
    async fn a_header_only_one_side_sends_is_not_required_when_the_attachment_side_is_first() {
        let app = ApiRouter::new().get("/dl", attachment_first).finish(());
        let reply = get(&app, "/dl").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert!(
            reply.headers.get("content-disposition").is_none(),
            "the Json side sends none"
        );

        let response = &spec(&app).await["paths"]["/dl"]["get"]["responses"]["200"];
        let header = &response["headers"]["Content-Disposition"];
        assert!(header.is_object(), "documented as {response}");
        assert_ne!(header["required"], true, "documented as {response}");
    }

    #[tokio::test]
    async fn a_header_only_one_side_sends_is_documented_when_the_attachment_side_is_last() {
        let app = ApiRouter::new().get("/dl", json_first).finish(());
        let reply = get(&app, "/dl").await;
        assert!(reply.headers.get("content-disposition").is_some());

        let response = &spec(&app).await["paths"]["/dl"]["get"]["responses"]["200"];
        let header = &response["headers"]["Content-Disposition"];
        assert!(header.is_object(), "documented as {response}");
        assert_ne!(header["required"], true, "documented as {response}");
    }
}

#[cfg(not(autodoc_disabled))]
mod merged_status_and_empty_sides {
    use super::*;
    use axum_autodoc::Status;
    use axum_extra::headers::{ETag, RetryAfter};

    #[derive(Serialize, JsonSchema)]
    struct ApiError {
        message: String,
    }

    async fn throttled(
        Json(_login): Json<Login>,
    ) -> Either<Json<User>, Status<422, (TypedHeader<RetryAfter>, Json<ApiError>)>> {
        Either::E1(Json(User {
            name: "ann".to_string(),
        }))
    }

    async fn tagged_then_empty() -> Either<(TypedHeader<ETag>, Json<User>), ()> {
        Either::E2(())
    }

    async fn empty_then_tagged() -> Either<(), (TypedHeader<ETag>, Json<User>)> {
        Either::E1(())
    }

    #[tokio::test]
    async fn merged_422_keeps_its_reason_phrase() {
        let app = ApiRouter::new().post("/throttled", throttled).finish(());
        let response = &spec(&app).await["paths"]["/throttled"]["post"]["responses"]["422"];
        assert_eq!(
            response["description"], "Unprocessable Entity",
            "documented as {response}"
        );
        assert!(
            response["content"]["application/json"].is_object(),
            "documented as {response}"
        );
        assert!(
            response["headers"]["retry-after"].is_object(),
            "documented as {response}"
        );
    }

    #[tokio::test]
    async fn either_with_an_empty_side_keeps_headers_optional() {
        let app = ApiRouter::new()
            .get("/tagged-first", tagged_then_empty)
            .get("/empty-first", empty_then_tagged)
            .finish(());
        let document = spec(&app).await;
        for path in ["/tagged-first", "/empty-first"] {
            let response = &document["paths"][path]["get"]["responses"]["200"];
            let header = &response["headers"]["etag"];
            assert!(header.is_object(), "{path} documented as {response}");
            assert_ne!(header["required"], true, "{path} documented as {response}");
        }
    }
}
