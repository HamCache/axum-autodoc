#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Router;
use axum::http::StatusCode;
use axum_autodoc::{ApiRouter, DocsPage, DocsRenderer, OpenApi, Provider};
use common::get;

const PREFIX: &str = "/api";

async fn ping() -> &'static str {
    "pong"
}

fn app(config: OpenApi) -> Router {
    ApiRouter::new()
        .openapi(config)
        .get("/ping", ping)
        .finish(())
}

fn at(path: &str, spec_path: &str) -> OpenApi {
    OpenApi::new().path(path).spec_path(spec_path)
}

fn linked_url(page: &str) -> &str {
    let (_, rest) = page.split_once(r#""url":""#).unwrap();
    rest.split_once('"').unwrap().0
}

fn followed_from(page_path: &str, link: &str) -> String {
    if link.starts_with('/') {
        return link.to_string();
    }
    let first_segment = link.split('/').next().unwrap();
    assert!(
        !first_segment.contains(':'),
        "a browser reads {link} as a URL with a scheme"
    );
    let mut segments: Vec<&str> = page_path.split('/').collect();
    segments.pop();
    for segment in link.split('/') {
        match segment {
            "." => {}
            ".." => {
                segments.pop();
            }
            name => segments.push(name),
        }
    }
    segments.join("/")
}

async fn status_of_linked_document(app: &Router, page_path: &str) -> StatusCode {
    let page = get(app, page_path).await;
    assert_eq!(page.status, StatusCode::OK, "{page_path}");
    let document_path = followed_from(page_path, linked_url(&page.body));
    let reply = get(app, &document_path).await;
    if reply.status == StatusCode::OK {
        assert_eq!(
            reply.headers["content-type"], "application/json",
            "{page_path} links to {document_path}, which is not the document"
        );
    }
    reply.status
}

#[tokio::test]
async fn page_finds_the_document_with_and_without_a_prefix() {
    let layouts = [
        ("/openapi", "/openapi/json"),
        ("/docs", "/spec.json"),
        ("/a/docs", "/spec.json"),
        ("/docs/", "/docs/openapi.json"),
        ("/docs", "/v1:spec.json"),
    ];
    for provider in [Provider::scalar(), Provider::swagger_ui()] {
        for (path, spec_path) in layouts {
            let app = app(at(path, spec_path).provider(provider.clone()));
            let mounted = Router::new().nest(PREFIX, app.clone());

            assert_eq!(
                status_of_linked_document(&app, path).await,
                StatusCode::OK,
                "{path} -> {spec_path}"
            );
            assert_eq!(
                status_of_linked_document(&mounted, &format!("{PREFIX}{path}")).await,
                StatusCode::OK,
                "{PREFIX}{path} -> {spec_path}"
            );
        }
    }
}

#[tokio::test]
async fn page_or_document_at_the_root_is_found_only_without_a_prefix() {
    for (path, spec_path, mounted_path) in [("/", "/json", "/api"), ("/docs", "/", "/api/docs")] {
        let app = app(at(path, spec_path));
        let mounted = Router::new().nest(PREFIX, app.clone());

        assert_eq!(status_of_linked_document(&app, path).await, StatusCode::OK);
        assert_eq!(
            status_of_linked_document(&mounted, mounted_path).await,
            StatusCode::NOT_FOUND
        );
    }
}

#[tokio::test]
async fn page_on_a_wildcard_path_finds_the_document_at_any_depth() {
    let app = app(at("/docs/{*page}", "/spec.json"));

    for page_path in ["/docs/users", "/docs/tag/users"] {
        assert_eq!(
            status_of_linked_document(&app, page_path).await,
            StatusCode::OK,
            "{page_path}"
        );
    }
}

#[tokio::test]
async fn embedded_document_needs_no_link_under_a_prefix() {
    let app = app(OpenApi::new().embed_spec(true));
    let mounted = Router::new().nest(PREFIX, app);

    let page = get(&mounted, "/api/openapi").await;

    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains(r#""content":{"#));
    assert!(!page.body.contains(r#""url":"#));
}

struct BothLinks;

impl DocsRenderer for BothLinks {
    fn render(&self, page: &DocsPage) -> String {
        format!("{} {}", page.spec_url, page.spec_href)
    }
}

#[tokio::test]
async fn custom_renderer_gets_the_configured_path_and_the_relative_link() {
    let app = app(OpenApi::new().provider(Provider::custom(BothLinks)));

    let page = get(&app, "/openapi").await;

    assert_eq!(page.body, "/openapi/json openapi/json");
}
