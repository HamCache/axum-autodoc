#![cfg(feature = "garde")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body as HttpBody;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderValue, Request, StatusCode};
use axum_autodoc::{ApiRouter, Cookies, DocContext, DocInput, Headers, SecurityScheme};
use common::{Reply, send};
#[cfg(not(autodoc_disabled))]
use common::{spec, status_codes};
use garde::Validate;
use schemars::JsonSchema;
use serde::Deserialize;
use std::convert::Infallible;
use std::future::{Future, ready};

#[derive(Deserialize, Validate, JsonSchema)]
struct Client {
    #[serde(rename = "X-Request-Id")]
    #[garde(length(min = 3))]
    request_id: String,
    #[serde(rename = "x-retries")]
    #[garde(range(max = 5))]
    retries: Option<u8>,
    #[serde(rename = "x-debug", default)]
    #[garde(skip)]
    debug: bool,
    #[serde(rename = "x-tag", default)]
    #[garde(skip)]
    tags: Vec<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Session {
    #[garde(length(min = 2))]
    sid: String,
    #[garde(range(min = 1))]
    theme: Option<u32>,
}

async fn client(Headers(h): Headers<Client>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "id": h.request_id,
        "retries": h.retries,
        "debug": h.debug,
        "tags": h.tags,
    }))
}

async fn session(Cookies(c): Cookies<Session>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"sid": c.sid, "theme": c.theme}))
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Inner {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 3))]
    request_id: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Flat {
    #[serde(flatten)]
    #[garde(dive)]
    inner: Inner,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct MixedInner {
    #[serde(rename = "X-Request-Id")]
    #[garde(length(min = 3))]
    request_id: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct MixedFlat {
    #[serde(flatten)]
    #[garde(dive)]
    inner: MixedInner,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct OptionalInner {
    #[serde(rename = "X-Trace")]
    #[garde(skip)]
    trace: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct OptionalFlat {
    #[serde(flatten)]
    #[garde(dive)]
    inner: OptionalInner,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct DefaultedInner {
    #[serde(rename = "X-Trace", default)]
    #[garde(skip)]
    trace: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct DefaultedFlat {
    #[serde(flatten)]
    #[garde(dive)]
    inner: DefaultedInner,
}

fn number_from_text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let text = String::deserialize(deserializer)?;
    text.parse().map_err(serde::de::Error::custom)
}

#[derive(Deserialize, Validate, JsonSchema)]
struct CountedInner {
    #[serde(rename = "X-Retries", deserialize_with = "number_from_text")]
    #[garde(skip)]
    retries: u32,
    #[serde(rename = "X-Trace")]
    #[garde(skip)]
    trace: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct CountedFlat {
    #[serde(flatten)]
    #[garde(dive)]
    inner: CountedInner,
}

#[derive(Deserialize, Validate, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Strict {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 3))]
    request_id: String,
}

async fn flat(Headers(h): Headers<Flat>) -> String {
    h.inner.request_id
}

async fn mixed_flat(Headers(h): Headers<MixedFlat>) -> String {
    h.inner.request_id
}

async fn optional_flat(Headers(h): Headers<OptionalFlat>) -> String {
    h.inner.trace.unwrap_or_else(|| "none".to_string())
}

async fn defaulted_flat(Headers(h): Headers<DefaultedFlat>) -> String {
    format!("[{}]", h.inner.trace)
}

async fn counted_flat(Headers(h): Headers<CountedFlat>) -> String {
    format!(
        "{}:{}",
        h.inner.retries,
        h.inner.trace.unwrap_or_else(|| "none".to_string())
    )
}

async fn strict(Headers(h): Headers<Strict>) -> String {
    h.request_id
}

struct ApiKey;

impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
    type Rejection = Infallible;

    fn from_request_parts(
        _parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(Ok(Self))
    }
}

impl DocInput for ApiKey {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme(
            "apiKeyAuth",
            SecurityScheme::ApiKey {
                name: "x-api-key".to_string(),
                location: axum_autodoc::openapi::ParameterLocation::Header,
            },
        );
    }
}

async fn keyed(_key: ApiKey) -> &'static str {
    "ok"
}

fn app() -> axum::Router {
    ApiRouter::new()
        .get("/client", client)
        .get("/session", session)
        .get("/flat", flat)
        .get("/mixed-flat", mixed_flat)
        .get("/optional-flat", optional_flat)
        .get("/defaulted-flat", defaulted_flat)
        .get("/counted-flat", counted_flat)
        .get("/strict", strict)
        .get("/keyed", keyed)
        .finish(())
}

async fn call(uri: &str, headers: &[(&str, &str)]) -> Reply {
    let mut builder = Request::get(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    send(&app(), builder.body(HttpBody::empty()).unwrap()).await
}

#[tokio::test]
async fn reads_headers_case_insensitively_and_coerces() {
    let reply = call(
        "/client",
        &[
            ("x-request-id", "abc"),
            ("X-Retries", "3"),
            ("x-debug", "true"),
            ("x-tag", "a"),
            ("x-tag", "b"),
        ],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        serde_json::json!({"id": "abc", "retries": 3, "debug": true, "tags": ["a", "b"]})
    );
}

#[tokio::test]
async fn leaves_absent_optional_headers_to_defaults() {
    let reply = call("/client", &[("x-request-id", "abc")]).await;
    assert_eq!(
        reply.json(),
        serde_json::json!({"id": "abc", "retries": null, "debug": false, "tags": []})
    );
}

#[tokio::test]
async fn rejects_a_missing_required_header() {
    let reply = call("/client", &[]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["error"], "malformed");
}

#[tokio::test]
async fn rejects_an_uncoercible_header() {
    let reply = call("/client", &[("x-request-id", "abc"), ("x-retries", "many")]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["error"], "malformed");
}

#[tokio::test]
async fn rejects_a_non_utf8_header() {
    let mut request = Request::get("/client")
        .header("x-request-id", "abc")
        .body(HttpBody::empty())
        .unwrap();
    request
        .headers_mut()
        .insert("x-tag", HeaderValue::from_bytes(&[0xff, 0xfe]).unwrap());
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["error"], "malformed");
}

#[tokio::test]
async fn validates_headers_with_garde() {
    let reply = call("/client", &[("x-request-id", "ab"), ("x-retries", "9")]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let body = reply.json();
    assert_eq!(body["error"], "validation");
    assert_eq!(body["issues"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn reads_cookies_from_one_or_many_cookie_headers() {
    let reply = call("/session", &[("cookie", "sid=abc; theme=2; other=x")]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), serde_json::json!({"sid": "abc", "theme": 2}));
    let split = call("/session", &[("cookie", "sid=zz"), ("cookie", "theme=7")]).await;
    assert_eq!(split.json(), serde_json::json!({"sid": "zz", "theme": 7}));
}

#[tokio::test]
async fn cookie_names_are_case_sensitive_and_values_stay_raw() {
    let reply = call("/session", &[("cookie", "SID=abc")]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let raw = call("/session", &[("cookie", "sid=a%2Bb+c&d=e")]).await;
    assert_eq!(raw.json()["sid"], "a%2Bb+c&d=e");
}

#[tokio::test]
async fn rejects_missing_invalid_and_unvalidated_cookies() {
    let missing = call("/session", &[]).await;
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
    assert_eq!(missing.json()["error"], "malformed");
    let invalid = call("/session", &[("cookie", "sid=abc; theme=none")]).await;
    assert_eq!(invalid.json()["error"], "malformed");
    let short = call("/session", &[("cookie", "sid=a; theme=0")]).await;
    assert_eq!(short.status, StatusCode::BAD_REQUEST);
    assert_eq!(short.json()["error"], "validation");
    assert_eq!(short.json()["issues"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn ignores_unrelated_headers_even_non_ascii_ones() {
    let mut request = Request::get("/client")
        .header("x-request-id", "abc")
        .body(HttpBody::empty())
        .unwrap();
    request.headers_mut().insert(
        "x-forwarded-user",
        HeaderValue::from_bytes("Jos\u{e9}".as_bytes()).unwrap(),
    );
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.json()["id"], "abc");
}

#[tokio::test]
async fn reads_a_non_ascii_utf8_header_value_of_a_field() {
    let mut request = Request::get("/client").body(HttpBody::empty()).unwrap();
    request.headers_mut().insert(
        "x-request-id",
        HeaderValue::from_bytes("Jos\u{e9}".as_bytes()).unwrap(),
    );
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.json()["id"], "Jos\u{e9}");
}

#[tokio::test]
async fn deny_unknown_fields_still_reads_its_own_header() {
    let reply = call(
        "/strict",
        &[("host", "api.example.com"), ("x-request-id", "abc")],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "abc");
}

#[tokio::test]
async fn flattened_headers_match_by_their_lowercase_names() {
    let reply = call("/flat", &[("x-request-id", "abc")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "abc");
}

#[tokio::test]
async fn flattened_mixed_case_names_are_matched() {
    let reply = call("/mixed-flat", &[("x-request-id", "abc")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "abc");
}

#[tokio::test]
async fn flattened_optional_mixed_case_field_is_matched() {
    let reply = call("/optional-flat", &[("x-trace", "abc")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "abc");
}

#[tokio::test]
async fn flattened_optional_field_stays_none_without_its_header() {
    let reply = call("/optional-flat", &[]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "none");
}

#[tokio::test]
async fn flattened_defaulted_mixed_case_field_is_matched() {
    let reply = call("/defaulted-flat", &[("x-trace", "abc")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "[abc]");
}

#[tokio::test]
async fn flattened_discovery_continues_past_a_required_non_string_field() {
    let reply = call("/counted-flat", &[("x-retries", "3"), ("x-trace", "abc")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "3:abc");
}

#[tokio::test]
async fn the_first_cookie_of_a_name_wins() {
    let reply = call("/session", &[("cookie", "sid=abc; sid=xyz")]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.json()["sid"], "abc");
    let split = call("/session", &[("cookie", "sid=one"), ("cookie", "sid=two")]).await;
    assert_eq!(split.json()["sid"], "one");
}

#[tokio::test]
async fn strips_one_pair_of_quotes_from_a_cookie_value() {
    let reply = call("/session", &[("cookie", "sid=\"abc\"")]).await;
    assert_eq!(reply.json()["sid"], "abc");
    let nested = call("/session", &[("cookie", "sid=\"\"abc\"\"")]).await;
    assert_eq!(nested.json()["sid"], "\"abc\"");
}

#[tokio::test]
async fn ignores_unrelated_cookies_with_any_bytes() {
    let mut request = Request::get("/session").body(HttpBody::empty()).unwrap();
    request.headers_mut().insert(
        "cookie",
        HeaderValue::from_bytes("sid=abc; name=Jos\u{e9}".as_bytes()).unwrap(),
    );
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.json()["sid"], "abc");
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_header_and_cookie_parameters() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/client"]["get"];
    let params: Vec<_> = op["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["in"].as_str().unwrap().to_string(),
                p["name"].as_str().unwrap().to_string(),
                p["required"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    assert_eq!(
        params,
        vec![
            ("header".to_string(), "X-Request-Id".to_string(), true),
            ("header".to_string(), "x-debug".to_string(), false),
            ("header".to_string(), "x-retries".to_string(), false),
            ("header".to_string(), "x-tag".to_string(), false),
        ]
    );
    assert_eq!(op["parameters"][0]["schema"]["minLength"], 3);
    assert_eq!(status_codes(op), vec!["200", "400"]);
    assert_eq!(
        op["responses"]["400"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/RequestRejection"
    );
    let cookie_op = &s["paths"]["/session"]["get"];
    let cookies = cookie_op["parameters"].as_array().unwrap();
    assert_eq!(cookies.len(), 2);
    assert_eq!(cookies[0]["in"], "cookie");
    assert_eq!(cookies[0]["name"], "sid");
    assert_eq!(cookies[0]["required"], true);
    assert_eq!(cookies[1]["name"], "theme");
    assert_ne!(cookies[1]["required"], true);
    assert_eq!(status_codes(cookie_op), vec!["200", "400"]);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn a_custom_extractor_can_declare_an_api_key_scheme() {
    let s = spec(&app()).await;
    assert_eq!(
        s["components"]["securitySchemes"]["apiKeyAuth"],
        serde_json::json!({"type": "apiKey", "name": "x-api-key", "in": "header"})
    );
    assert_eq!(
        s["paths"]["/keyed"]["get"]["security"],
        serde_json::json!([{"apiKeyAuth": []}])
    );
    assert_eq!(call("/keyed", &[]).await.status, StatusCode::OK);
}

#[tokio::test]
async fn repeated_flattened_requests_read_the_same_names_for_each_type() {
    let first = call("/flat", &[("x-request-id", "abc")]).await;
    let other_type = call("/counted-flat", &[("x-retries", "3"), ("x-trace", "t")]).await;
    let second = call("/flat", &[("x-request-id", "abc")]).await;
    let other_again = call("/counted-flat", &[("x-retries", "3"), ("x-trace", "t")]).await;
    let ignored_by_flat = call("/flat", &[("x-retries", "3")]).await;

    assert_eq!((first.status, first.body.as_str()), (StatusCode::OK, "abc"));
    assert_eq!(
        (second.status, second.body.as_str()),
        (StatusCode::OK, "abc")
    );
    assert_eq!(other_type.body, "3:t");
    assert_eq!(other_again.body, "3:t");
    assert_eq!(ignored_by_flat.status, StatusCode::BAD_REQUEST);
}

#[cfg(feature = "test-client")]
mod through_the_test_client {
    use super::*;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Aliased {
        #[serde(alias = "X-Alt")]
        #[garde(skip)]
        alt: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct MixedAliasInner {
        #[serde(alias = "X-Alt")]
        #[garde(skip)]
        alt: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct MixedAliasFlat {
        #[serde(flatten)]
        #[garde(dive)]
        inner: MixedAliasInner,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct LowercaseAliasInner {
        #[serde(alias = "x-alt")]
        #[garde(skip)]
        alt: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct LowercaseAliasFlat {
        #[serde(flatten)]
        #[garde(dive)]
        inner: LowercaseAliasInner,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct PlainCountInner {
        #[serde(rename = "x-retries")]
        #[garde(skip)]
        retries: u32,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct PlainCountFlat {
        #[serde(flatten)]
        #[garde(dive)]
        inner: PlainCountInner,
    }

    async fn aliased(Headers(h): Headers<Aliased>) -> String {
        h.alt
    }

    async fn mixed_alias_flat(Headers(h): Headers<MixedAliasFlat>) -> String {
        h.inner.alt
    }

    async fn lowercase_alias_flat(Headers(h): Headers<LowercaseAliasFlat>) -> String {
        h.inner.alt
    }

    async fn plain_count_flat(Headers(h): Headers<PlainCountFlat>) -> String {
        h.inner.retries.to_string()
    }

    fn client() -> axum_autodoc::TestClient {
        ApiRouter::new()
            .get("/aliased", aliased)
            .get("/mixed-alias-flat", mixed_alias_flat)
            .get("/lowercase-alias-flat", lowercase_alias_flat)
            .get("/plain-count-flat", plain_count_flat)
            .test_client(())
    }

    #[tokio::test]
    async fn mixed_case_alias_matches_without_flatten() {
        let response = client().get("/aliased").header("X-Alt", "v").send().await;

        assert_eq!(response.status(), StatusCode::OK, "{}", response.text());
        assert_eq!(response.text(), "v");
    }

    #[tokio::test]
    async fn mixed_case_alias_under_flatten_is_not_matched() {
        let response = client()
            .get("/mixed-alias-flat")
            .header("X-Alt", "v")
            .send()
            .await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(response.json::<serde_json::Value>()["error"], "malformed");
    }

    #[tokio::test]
    async fn lowercase_alias_under_flatten_matches() {
        let response = client()
            .get("/lowercase-alias-flat")
            .header("X-Alt", "v")
            .send()
            .await;

        assert_eq!(response.status(), StatusCode::OK, "{}", response.text());
        assert_eq!(response.text(), "v");
    }

    #[tokio::test]
    async fn flattened_u32_without_deserialize_with_is_rejected() {
        let response = client()
            .get("/plain-count-flat")
            .header("x-retries", "3")
            .send()
            .await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = response.json::<serde_json::Value>();
        assert_eq!(body["error"], "malformed");
        assert!(body.to_string().contains("expected u32"), "{body}");
    }
}
