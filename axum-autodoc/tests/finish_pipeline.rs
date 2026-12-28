#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum_autodoc::error::FinishError;
use axum_autodoc::openapi::Document;
use axum_autodoc::routing::{MethodFilter, any, get_service, on_service};
use axum_autodoc::{ApiRouter, DocsPage, DocsRenderer, Method, OpenApi, Provider};
use common::{PinDocument, get};
use serde_json::{Value, json};
use std::convert::Infallible;
use std::path::PathBuf;
use tower::service_fn;

async fn ping() -> &'static str {
    "pong"
}

async fn mine() -> &'static str {
    "mine"
}

async fn deny(_request: Request, _next: Next) -> Response {
    StatusCode::UNAUTHORIZED.into_response()
}

fn served() -> impl tower::Service<
    Request,
    Response = &'static str,
    Error = Infallible,
    Future = impl Send + 'static,
> + Clone
+ Send
+ Sync
+ 'static {
    service_fn(|_: Request| async { Ok::<_, Infallible>("mine") })
}

fn conflict_path(error: &FinishError) -> Option<&str> {
    match error {
        FinishError::RouteConflict { path } => Some(path),
        _ => None,
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("axum-autodoc-finish-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn pinged(openapi: OpenApi) -> ApiRouter {
    ApiRouter::new().openapi(openapi).get("/ping", ping)
}

#[tokio::test]
async fn transform_runs_before_serve_export_and_client() {
    let scratch = Scratch::new("transform");
    let target = scratch.file("openapi.json");
    let router = pinged(
        OpenApi::new()
            .export_spec(&target)
            .export_in_release(true)
            .transform(|spec| {
                spec["webhooks"] = json!({ "pinged": { "post": { "summary": "Pinged" } } });
            }),
    );
    #[cfg(feature = "ts")]
    let client = axum_autodoc::typescript_client(&common::document(&router));
    let app = router.try_finish(()).unwrap();

    let served = get(&app, "/openapi/json").await.json();
    let exported: Value = serde_json::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();

    assert_eq!(served["webhooks"]["pinged"]["post"]["summary"], "Pinged");
    assert_eq!(exported, served);
    #[cfg(feature = "ts")]
    assert_eq!(get(&app, "/client.ts").await.body, client);
}

#[tokio::test]
async fn transform_runs_in_order_and_reaches_the_embedded_spec() {
    let app = pinged(
        OpenApi::new()
            .embed_spec(true)
            .transform(|spec| spec["x-first"] = json!(1))
            .transform(|spec| spec["x-second"] = json!(spec["x-first"].as_i64().unwrap_or(0) + 1)),
    )
    .finish(());

    let served = get(&app, "/openapi/json").await.json();
    let page = get(&app, "/openapi").await.body;

    assert_eq!(served["x-second"], 2);
    assert!(page.contains("x-second"));
}

#[tokio::test]
async fn export_spec_writes_the_served_json() {
    let scratch = Scratch::new("export");
    let target = scratch.file("nested/openapi.json");
    let app = pinged(OpenApi::new().export_spec(&target))
        .try_finish(())
        .unwrap();

    let served = get(&app, "/openapi/json").await.body;

    if cfg!(debug_assertions) {
        assert_eq!(std::fs::read_to_string(&target).unwrap(), served);
    } else {
        assert!(!std::path::Path::new(&target).exists());
    }
}

#[tokio::test]
async fn export_spec_failure_is_returned_or_printed() {
    let scratch = Scratch::new("failure");
    let blocker = scratch.file("blocker");
    std::fs::write(&blocker, "a file, not a directory").unwrap();
    let target = format!("{blocker}/openapi.json");
    let openapi = || OpenApi::new().export_spec(&target).export_in_release(true);

    let error = pinged(openapi()).pinned().try_finish(()).unwrap_err();
    let app = pinged(openapi()).finish(());

    assert!(matches!(error, FinishError::Export(_)), "{error}");
    assert_eq!(get(&app, "/ping").await.body, "pong");
    assert_eq!(get(&app, "/openapi/json").await.status, StatusCode::OK);
}

#[tokio::test]
async fn map_docs_layers_only_the_docs_routes() {
    let app = pinged(OpenApi::new())
        .map_docs(|docs| docs.layer(from_fn(deny)))
        .pinned()
        .finish(());

    assert_eq!(get(&app, "/openapi").await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        get(&app, "/openapi/json").await.status,
        StatusCode::UNAUTHORIZED
    );
    let client = get(&app, "/client.ts").await.status;
    if cfg!(feature = "ts") {
        assert_eq!(client, StatusCode::UNAUTHORIZED);
    } else {
        assert_eq!(client, StatusCode::NOT_FOUND);
    }
    let api = get(&app, "/ping").await;
    assert_eq!((api.status, api.body.as_str()), (StatusCode::OK, "pong"));
}

#[tokio::test]
async fn docs_route_conflict_returns_route_conflict() {
    let conflicting = || {
        ApiRouter::new()
            .get("/openapi/json", mine)
            .get("/ping", ping)
            .pinned()
    };

    let error = conflicting().try_finish(()).unwrap_err();
    let app = conflicting().finish(());
    let nested = ApiRouter::new()
        .nest("/openapi", ApiRouter::new().get("/json", mine))
        .pinned()
        .try_finish(())
        .unwrap_err();

    assert!(
        matches!(&error, FinishError::RouteConflict { path } if path == "/openapi/json"),
        "{error}"
    );
    assert!(
        matches!(&nested, FinishError::RouteConflict { path } if path == "/openapi/json"),
        "{nested}"
    );
    assert_eq!(get(&app, "/openapi/json").await.body, "mine");
    assert_eq!(get(&app, "/openapi").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[cfg(feature = "extra")]
#[tokio::test]
async fn trailing_slash_twin_on_a_docs_path_returns_route_conflict() {
    let conflicting = || {
        ApiRouter::new()
            .route_with_tsr("/openapi/json/", axum_autodoc::routing::get(mine))
            .get("/ping", ping)
            .pinned()
    };

    let error = conflicting().try_finish(()).unwrap_err();
    let app = conflicting().finish(());
    let nested = ApiRouter::new()
        .nest(
            "/openapi",
            ApiRouter::new().route_with_tsr("/json/", axum_autodoc::routing::get(mine)),
        )
        .pinned()
        .try_finish(())
        .unwrap_err();

    assert!(
        matches!(&error, FinishError::RouteConflict { path } if path == "/openapi/json"),
        "{error}"
    );
    assert!(
        matches!(&nested, FinishError::RouteConflict { path } if path == "/openapi/json"),
        "{nested}"
    );
    assert_eq!(get(&app, "/openapi/json/").await.body, "mine");
    assert_eq!(get(&app, "/openapi").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[tokio::test]
async fn a_service_route_on_a_docs_path_returns_route_conflict() {
    let conflicting = || {
        ApiRouter::new()
            .route_service("/openapi/json", served())
            .get("/ping", ping)
            .pinned()
    };

    let error = conflicting().try_finish(()).unwrap_err();
    let nested = ApiRouter::new()
        .nest(
            "/openapi",
            ApiRouter::new().route_service("/json", served()),
        )
        .pinned()
        .try_finish(())
        .unwrap_err();
    let merged = ApiRouter::new()
        .merge(ApiRouter::new().route_service("/openapi/json", served()))
        .pinned()
        .try_finish(())
        .unwrap_err();
    let app = conflicting().finish(());

    assert_eq!(conflict_path(&error), Some("/openapi/json"));
    assert_eq!(conflict_path(&nested), Some("/openapi/json"));
    assert_eq!(conflict_path(&merged), Some("/openapi/json"));
    assert_eq!(get(&app, "/openapi/json").await.body, "mine");
    assert_eq!(get(&app, "/openapi").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[tokio::test]
async fn a_method_service_on_a_docs_path_returns_route_conflict() {
    let error = ApiRouter::new()
        .route("/openapi/json", get_service(served()))
        .pinned()
        .try_finish(())
        .unwrap_err();
    let nested = ApiRouter::new()
        .nest(
            "/openapi",
            ApiRouter::new().route("/json", get_service(served())),
        )
        .pinned()
        .try_finish(())
        .unwrap_err();

    assert_eq!(conflict_path(&error), Some("/openapi/json"));
    assert_eq!(conflict_path(&nested), Some("/openapi/json"));
}

#[tokio::test]
async fn a_fallback_service_only_method_router_on_a_docs_path_returns_route_conflict() {
    let error = ApiRouter::new()
        .route("/openapi/json", any(mine).fallback_service(served()))
        .pinned()
        .try_finish(())
        .unwrap_err();
    let nested = ApiRouter::new()
        .nest(
            "/openapi",
            ApiRouter::new().route("/json", any(mine).fallback_service(served())),
        )
        .pinned()
        .try_finish(())
        .unwrap_err();

    assert_eq!(conflict_path(&error), Some("/openapi/json"));
    assert_eq!(conflict_path(&nested), Some("/openapi/json"));
}

#[tokio::test]
async fn a_served_only_on_route_on_a_docs_path_returns_route_conflict() {
    let error = ApiRouter::new()
        .route("/openapi", on_service(MethodFilter::POST, served()))
        .pinned()
        .try_finish(())
        .unwrap_err();
    let nested = ApiRouter::new()
        .nest(
            "/api",
            ApiRouter::new().route("/", on_service(MethodFilter::POST, served())),
        )
        .openapi(OpenApi::new().path("/api"))
        .pinned()
        .try_finish(())
        .unwrap_err();

    assert_eq!(conflict_path(&error), Some("/openapi"));
    assert_eq!(conflict_path(&nested), Some("/api"));
}

#[tokio::test]
async fn a_nested_service_claims_every_docs_path_under_its_prefix() {
    let at_docs_root = ApiRouter::new()
        .nest_service("/openapi", served())
        .pinned()
        .try_finish(())
        .unwrap_err();
    let through_nest = ApiRouter::new()
        .nest("/openapi", ApiRouter::new().nest_service("/json", served()))
        .pinned()
        .try_finish(())
        .unwrap_err();
    let beside = ApiRouter::new()
        .nest_service("/static", served())
        .get("/ping", ping)
        .pinned()
        .try_finish(())
        .unwrap();

    assert_eq!(conflict_path(&at_docs_root), Some("/openapi/json"));
    assert_eq!(conflict_path(&through_nest), Some("/openapi/json"));
    assert_eq!(get(&beside, "/openapi").await.status, StatusCode::OK);
    assert_eq!(get(&beside, "/static/app.css").await.body, "mine");
}

#[tokio::test]
async fn a_nested_service_on_a_longer_name_leaves_the_docs_paths_alone() {
    let app = ApiRouter::new()
        .nest_service("/openapi-assets", served())
        .try_finish(())
        .unwrap();

    assert_eq!(get(&app, "/openapi/json").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/openapi-assets/x").await.body, "mine");
}

#[tokio::test]
async fn docs_routes_of_a_disabled_openapi_never_conflict() {
    let app = ApiRouter::new()
        .openapi(OpenApi::new().enabled(false))
        .get("/openapi/json", mine)
        .pinned()
        .try_finish(())
        .unwrap();

    assert_eq!(get(&app, "/openapi/json").await.body, "mine");
}

#[tokio::test]
async fn export_in_release_enables_exports_in_release_builds() {
    let scratch = Scratch::new("release");
    let forced = scratch.file("forced.json");
    let plain = scratch.file("plain.json");
    let _forced = pinged(OpenApi::new().export_spec(&forced).export_in_release(true))
        .pinned()
        .try_finish(())
        .unwrap();
    let _plain = pinged(OpenApi::new().export_spec(&plain))
        .pinned()
        .try_finish(())
        .unwrap();

    assert!(std::path::Path::new(&forced).exists());
    assert_eq!(
        std::path::Path::new(&plain).exists(),
        cfg!(debug_assertions)
    );
}

struct MyRedoc;

impl DocsRenderer for MyRedoc {
    fn render(&self, page: &DocsPage) -> String {
        format!(
            "<redoc spec-url=\"{}\">{}</redoc>",
            page.spec_url, page.title
        )
    }
}

#[tokio::test]
async fn custom_renderer_serves_its_page() {
    let app = pinged(
        OpenApi::new()
            .title("Shop")
            .provider(Provider::custom(MyRedoc)),
    )
    .pinned()
    .finish(());

    let page = get(&app, "/openapi").await;

    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.body, "<redoc spec-url=\"/openapi/json\">Shop</redoc>");
}

fn as_version(document: &Document, version: &str) -> Value {
    let mut document = document.clone();
    document.openapi = version.to_string();
    serde_json::to_value(&document).unwrap()
}

#[test]
fn version_3_2_fields_written_under_3_2_and_dropped_below() {
    let router = ApiRouter::<()>::new()
        .openapi(
            OpenApi::new()
                .server("https://api.example.com")
                .tag("Pets", "Pets"),
        )
        .get("/ping", ping);
    let mut document = common::document(&router);
    document.self_url = Some("https://api.example.com/openapi.json".to_string());
    document.servers[0].name = Some("production".to_string());
    let tag = &mut document.tags[0];
    tag.summary = Some("Pet routes".to_string());
    tag.parent = Some("Animals".to_string());
    tag.kind = Some("nav".to_string());
    let operation = document
        .paths
        .get_mut("/ping")
        .and_then(|item| item.get_mut(&Method::Get))
        .unwrap();
    operation.responses.get_mut(&200).unwrap().summary = Some("Pong".to_string());

    let current = as_version(&document, "3.2.0");
    assert_eq!(current["$self"], "https://api.example.com/openapi.json");
    assert_eq!(current["servers"][0]["name"], "production");
    assert_eq!(current["tags"][0]["summary"], "Pet routes");
    assert_eq!(current["tags"][0]["parent"], "Animals");
    assert_eq!(current["tags"][0]["kind"], "nav");
    assert_eq!(
        current["paths"]["/ping"]["get"]["responses"]["200"]["summary"],
        "Pong"
    );

    for version in ["3.1.1", "3.0.3"] {
        let older = as_version(&document, version);
        assert_eq!(older["openapi"], version);
        assert!(older.get("$self").is_none(), "{version}");
        assert!(older["servers"][0].get("name").is_none(), "{version}");
        for field in ["summary", "parent", "kind"] {
            assert!(older["tags"][0].get(field).is_none(), "{version} {field}");
        }
        assert!(
            older["paths"]["/ping"]["get"]["responses"]["200"]
                .get("summary")
                .is_none(),
            "{version}"
        );
        assert_eq!(older["servers"][0]["url"], "https://api.example.com");
        assert_eq!(older["tags"][0]["name"], "Pets");
    }
}
