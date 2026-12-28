#![allow(clippy::unwrap_used)]

mod common;

use axum::Router;
use axum::body::Body;
use axum::extract::FromRef;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, api_key_matches};
use common::send;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone)]
struct AppState {
    keys: Keys,
}

#[derive(Clone)]
struct Keys {
    expected: String,
    calls: Arc<AtomicU32>,
}

impl FromRef<AppState> for Keys {
    fn from_ref(state: &AppState) -> Self {
        state.keys.clone()
    }
}

#[allow(clippy::unused_async)]
async fn check(key: &str, keys: &Keys) -> axum::response::Result<bool> {
    keys.calls.fetch_add(1, Ordering::Relaxed);
    if key == "store is down" {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "try again later").into());
    }
    Ok(api_key_matches(key, &keys.expected))
}

macro_rules! caller {
    ($name:ident, $scheme:literal, $key:literal, $location:ident) => {
        struct $name;

        impl ApiKeyAuth for $name {
            type State = Keys;
            const SCHEME: &'static str = $scheme;
            const NAME: &'static str = $key;
            const LOCATION: ApiKeyLocation = ApiKeyLocation::$location;

            async fn verify(key: &str, keys: &Keys) -> axum::response::Result<Option<Self>> {
                Ok(check(key, keys).await?.then_some(Self))
            }
        }
    };
}

caller!(InHeader, "headerKey", "X-Api-Key", Header);
caller!(InQuery, "queryKey", "api_key", Query);
caller!(InCookie, "cookieKey", "key", Cookie);

async fn required<T: ApiKeyAuth>(_: ApiKey<T>) -> &'static str {
    "in"
}

async fn optional<T: ApiKeyAuth>(key: Option<ApiKey<T>>) -> &'static str {
    if key.is_some() { "known" } else { "anonymous" }
}

async fn both(_: ApiKey<InHeader>, _: ApiKey<InQuery>) -> &'static str {
    "both"
}

fn api() -> ApiRouter<AppState> {
    ApiRouter::new()
        .get("/header", required::<InHeader>)
        .get("/query", required::<InQuery>)
        .get("/cookie", required::<InCookie>)
        .get("/header/optional", optional::<InHeader>)
        .get("/query/optional", optional::<InQuery>)
        .get("/cookie/optional", optional::<InCookie>)
        .get("/both", both)
}

fn app(expected: &str) -> (Router, Arc<AtomicU32>) {
    let calls = Arc::new(AtomicU32::new(0));
    let keys = Keys {
        expected: expected.to_string(),
        calls: calls.clone(),
    };
    (api().finish(AppState { keys }), calls)
}

async fn ask(app: &Router, path: &str, headers: &[(&str, &[u8])]) -> common::Reply {
    let mut request = Request::get(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    send(app, request.body(Body::empty()).unwrap()).await
}

type Sent = (&'static str, &'static [(&'static str, &'static [u8])]);

const RIGHT: [Sent; 8] = [
    ("/header", &[("x-api-key", b"k 1+2")]),
    ("/query?api_key=k%201%2B2", &[]),
    ("/query?other=1&api_key=k+1%2B2", &[]),
    ("/query?api%5Fkey=k%201%2B2", &[]),
    ("/cookie", &[("cookie", b"theme=dark; key=k 1+2")]),
    ("/cookie", &[("cookie", b"theme=\xff; key=k 1+2")]),
    (
        "/cookie",
        &[("cookie", b"theme=dark"), ("cookie", b"key=\"k 1+2\"")],
    ),
    ("/both?api_key=k%201%2B2", &[("x-api-key", b"k 1+2")]),
];

#[tokio::test]
async fn the_right_key_lets_the_caller_in() {
    let (app, _) = app("k 1+2");
    for (path, headers) in RIGHT {
        let reply = ask(&app, path, headers).await;
        assert_eq!(reply.status, StatusCode::OK, "{path} {headers:?}");
    }
}

#[tokio::test]
async fn a_request_without_a_key_is_refused_and_verify_is_not_called() {
    let (app, calls) = app("k");
    for (path, headers) in [
        ("/header", &[][..]),
        ("/header?X-Api-Key=k", &[("cookie", &b"X-Api-Key=k"[..])]),
        ("/query", &[("api_key", b"k")]),
        ("/query?API_KEY=k", &[]),
        ("/cookie", &[("key", b"k")]),
        ("/cookie", &[("cookie", b"keys=k; Key=k; key")]),
        ("/both", &[("x-api-key", b"k")]),
        ("/both?api_key=k", &[]),
    ] {
        let reply = ask(&app, path, headers).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{path} {headers:?}");
        assert_eq!(
            reply.json(),
            json!({ "error": "unauthorized", "issues": [{ "path": "", "message": "missing credentials" }] })
        );
        assert!(!reply.headers.contains_key("www-authenticate"));
    }
    assert_eq!(
        calls.load(Ordering::Relaxed),
        1,
        "only the first key of /both"
    );
}

const WRONG: [Sent; 11] = [
    ("/header", &[("x-api-key", b"wrong")]),
    ("/header", &[("x-api-key", b"")]),
    ("/header", &[("x-api-key", b"\xff")]),
    ("/header", &[("x-api-key", b"wrong"), ("x-api-key", b"k")]),
    ("/query?api_key=wrong", &[]),
    ("/query?api_key=", &[]),
    ("/query?api_key=wrong&api_key=k", &[]),
    ("/cookie", &[("cookie", b"key=")]),
    ("/cookie", &[("cookie", b"key=\"\"")]),
    ("/cookie", &[("cookie", b"key=\xff")]),
    ("/cookie", &[("cookie", b"key=wrong; key=k")]),
];

#[tokio::test]
async fn a_wrong_key_is_refused_and_is_not_repeated_in_the_answer() {
    let (app, _) = app("k");
    for (path, headers) in WRONG {
        let optional = path.replacen('?', "/optional?", 1);
        let optional = if optional == path {
            format!("{path}/optional")
        } else {
            optional
        };
        for path in [path, &optional] {
            let reply = ask(&app, path, headers).await;
            assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{path} {headers:?}");
            assert_eq!(
                reply.json(),
                json!({ "error": "unauthorized", "issues": [{ "path": "", "message": "invalid API key" }] })
            );
            assert!(!reply.headers.contains_key("www-authenticate"));
        }
    }
}

#[tokio::test]
async fn an_optional_key_is_none_only_when_no_key_is_sent() {
    let (app, _) = app("k");
    for (path, headers, body) in [
        ("/header/optional", &[][..], "anonymous"),
        ("/query/optional", &[], "anonymous"),
        (
            "/cookie/optional",
            &[("cookie", &b"theme=dark"[..])],
            "anonymous",
        ),
        ("/header/optional", &[("x-api-key", b"k")], "known"),
        ("/query/optional?api_key=k", &[], "known"),
        ("/cookie/optional", &[("cookie", b"key=k")], "known"),
    ] {
        let reply = ask(&app, path, headers).await;
        assert_eq!(
            (reply.status, reply.body),
            (StatusCode::OK, body.to_string()),
            "{path}"
        );
    }
}

#[tokio::test]
async fn an_error_from_verify_is_the_answer() {
    let (app, _) = app("k");
    for path in ["/header", "/header/optional"] {
        let reply = ask(&app, path, &[("x-api-key", b"store is down")]).await;
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(reply.body, "try again later");
    }
}

#[tokio::test]
async fn a_key_that_was_never_configured_lets_nobody_in() {
    let (app, calls) = app("");
    for key in [&b""[..], b"k"] {
        let reply = ask(&app, "/header", &[("x-api-key", key)]).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    }
    for (path, headers) in [
        ("/query?api_key=", &[][..]),
        ("/cookie", &[("cookie", &b"key="[..])]),
        ("/cookie", &[("cookie", b"key=\"\"")]),
    ] {
        let reply = ask(&app, path, headers).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{path} {headers:?}");
    }
    assert_eq!(
        calls.load(Ordering::Relaxed),
        1,
        "verify never sees an empty key"
    );
}

#[test]
fn api_key_matches_compares_the_whole_key() {
    assert!(api_key_matches("k-123", "k-123"));
    for (given, expected) in [
        ("k-124", "k-123"),
        ("k-12", "k-123"),
        ("k-1234", "k-123"),
        ("K-123", "k-123"),
        ("", "k-123"),
        ("k-123", ""),
        ("", ""),
    ] {
        assert!(!api_key_matches(given, expected), "{given:?} {expected:?}");
    }
}

#[cfg(not(autodoc_disabled))]
mod documented {
    use super::*;

    #[test]
    fn every_scheme_is_in_the_document_at_its_own_place() {
        let document = serde_json::to_value(api().document()).unwrap();

        assert_eq!(
            document["components"]["securitySchemes"],
            json!({
                "headerKey": { "type": "apiKey", "name": "X-Api-Key", "in": "header" },
                "queryKey": { "type": "apiKey", "name": "api_key", "in": "query" },
                "cookieKey": { "type": "apiKey", "name": "key", "in": "cookie" },
            })
        );
        for (path, security) in [
            ("/header", json!([{ "headerKey": [] }])),
            ("/query", json!([{ "queryKey": [] }])),
            ("/cookie", json!([{ "cookieKey": [] }])),
            ("/header/optional", json!([{}, { "headerKey": [] }])),
            ("/both", json!([{ "headerKey": [], "queryKey": [] }])),
        ] {
            let operation = &document["paths"][path]["get"];
            assert_eq!(operation["security"], security, "{path}");
            assert_eq!(
                operation["responses"]["401"]["content"]["application/json"]["schema"]["$ref"],
                "#/components/schemas/RequestRejection",
                "{path}"
            );
            assert_eq!(operation["parameters"], json!(null), "{path}");
        }
    }
}
