#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

use axum::Router;
use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum_autodoc::ApiRouter;
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn ping() -> &'static str {
    "pong"
}

fn app() -> Router {
    ApiRouter::new().get("/ping", ping).finish(())
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Reply {
        status,
        headers,
        body: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

async fn conditional(app: &Router, uri: &str, method: Method, none_match: Option<&str>) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(value) = none_match {
        request = request.header(IF_NONE_MATCH, value);
    }
    send(app, request.body(Body::empty()).unwrap()).await
}

#[cfg(feature = "ts")]
const DOCS_ROUTES: &[&str] = &["/openapi/json", "/openapi", "/client.ts"];
#[cfg(not(feature = "ts"))]
const DOCS_ROUTES: &[&str] = &["/openapi/json", "/openapi"];

#[tokio::test]
async fn first_get_carries_a_quoted_etag_and_no_cache() {
    let app = app();
    for uri in DOCS_ROUTES.iter().copied() {
        let reply = conditional(&app, uri, Method::GET, None).await;
        assert_eq!(reply.status, StatusCode::OK, "{uri}");
        let etag = reply.headers.get(ETAG).unwrap().to_str().unwrap();
        assert!(
            etag.len() > 2 && etag.starts_with('"') && etag.ends_with('"'),
            "{uri}: {etag}"
        );
        assert_eq!(
            reply.headers.get(CACHE_CONTROL).unwrap(),
            "no-cache",
            "{uri}"
        );
        assert!(!reply.body.is_empty(), "{uri}");
    }
}

#[tokio::test]
async fn matching_if_none_match_answers_304_without_a_body() {
    let app = app();
    for uri in DOCS_ROUTES.iter().copied() {
        let first = conditional(&app, uri, Method::GET, None).await;
        let etag = first
            .headers
            .get(ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let reply = conditional(&app, uri, Method::GET, Some(&etag)).await;
        assert_eq!(reply.status, StatusCode::NOT_MODIFIED, "{uri}");
        assert_eq!(reply.body, "", "{uri}");
        assert_eq!(
            reply.headers.get(ETAG).unwrap().to_str().unwrap(),
            etag,
            "{uri}"
        );
        assert_eq!(
            reply.headers.get(CACHE_CONTROL).unwrap(),
            "no-cache",
            "{uri}"
        );
    }
}

#[tokio::test]
async fn list_weak_and_star_validators_match() {
    let app = app();
    let first = conditional(&app, "/openapi/json", Method::GET, None).await;
    let etag = first
        .headers
        .get(ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    for value in [
        format!("\"other\", {etag}"),
        format!("W/{etag}"),
        "*".to_string(),
    ] {
        let reply = conditional(&app, "/openapi/json", Method::GET, Some(&value)).await;
        assert_eq!(reply.status, StatusCode::NOT_MODIFIED, "{value}");
    }
}

#[tokio::test]
async fn a_different_etag_answers_200_with_the_body() {
    let app = app();
    for uri in DOCS_ROUTES.iter().copied() {
        let first = conditional(&app, uri, Method::GET, None).await;
        let reply = conditional(&app, uri, Method::GET, Some("\"stale\"")).await;
        assert_eq!(reply.status, StatusCode::OK, "{uri}");
        assert_eq!(reply.body, first.body, "{uri}");
        assert_eq!(reply.headers.get(ETAG), first.headers.get(ETAG), "{uri}");
    }
}

#[tokio::test]
async fn etag_changes_with_the_content_and_is_stable_across_builds() {
    let other = ApiRouter::new().get("/other", ping).finish(());
    let a = conditional(&app(), "/openapi/json", Method::GET, None).await;
    let b = conditional(&app(), "/openapi/json", Method::GET, None).await;
    let c = conditional(&other, "/openapi/json", Method::GET, None).await;
    assert_eq!(a.headers.get(ETAG), b.headers.get(ETAG));
    assert_ne!(a.headers.get(ETAG), c.headers.get(ETAG));
}

#[tokio::test]
async fn head_keeps_working() {
    let app = app();
    for uri in DOCS_ROUTES.iter().copied() {
        let get = conditional(&app, uri, Method::GET, None).await;
        let head = conditional(&app, uri, Method::HEAD, None).await;
        assert_eq!(head.status, StatusCode::OK, "{uri}");
        assert_eq!(head.body, "", "{uri}");
        assert_eq!(head.headers.get(ETAG), get.headers.get(ETAG), "{uri}");
        let head = conditional(
            &app,
            uri,
            Method::HEAD,
            get.headers.get(ETAG).and_then(|v| v.to_str().ok()),
        )
        .await;
        assert_eq!(head.status, StatusCode::NOT_MODIFIED, "{uri}");
    }
}
