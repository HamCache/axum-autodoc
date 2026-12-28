#![cfg(autodoc_disabled)]

mod common;

use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum_autodoc::{
    ApiRouter, Created, Detail, DocContext, DocError, DocsPage, DocsRenderer, OpenApi,
    OpenApiVersion, Provider, ScalarRenderer, SwaggerRenderer,
};
use common::get;

struct Missing;

impl axum::response::IntoResponse for Missing {
    fn into_response(self) -> axum::response::Response {
        StatusCode::NOT_FOUND.into_response()
    }
}

impl DocError for Missing {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "missing")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<String>(&Self::responses());
    }
}

async fn find(Path(id): Path<u32>) -> Result<Json<u32>, Missing> {
    if id == 0 {
        return Err(Missing);
    }
    Ok(Json(id))
}

async fn create() -> Created<u32> {
    Created(1)
}

fn app() -> axum::Router {
    ApiRouter::new()
        .openapi(
            OpenApi::new()
                .title("Off")
                .provider(Provider::swagger_ui())
                .export_ts("never/api.ts"),
        )
        .group("/items", |g| {
            g.tag("Items")
                .post("/", create)
                .get("/{id}", find)
                .detail(&Detail::new().summary("Find"))
        })
        .finish(())
}

#[test]
fn reports_disabled_at_compile_time() {
    const { assert!(!axum_autodoc::ENABLED) };
}

#[tokio::test]
async fn routes_keep_working() {
    let app = app();
    assert_eq!(get(&app, "/items/7").await.json(), 7);
    assert_eq!(get(&app, "/items/0").await.status, StatusCode::NOT_FOUND);
}

#[allow(deprecated)]
async fn remove() -> axum_autodoc::NoContent {
    documented(axum_autodoc::NoContent)
}

fn documented<T: axum_autodoc::DocOutput>(value: T) -> T {
    value
}

#[tokio::test]
async fn the_deprecated_no_content_still_answers_204() {
    let app = ApiRouter::new().get("/gone", remove).finish(());

    assert_eq!(get(&app, "/gone").await.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn serves_no_documentation() {
    let app = app();
    for path in ["/openapi", "/openapi/json", "/client.ts"] {
        assert_eq!(
            get(&app, path).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    assert!(!std::path::Path::new("never/api.ts").exists());
}

#[cfg(feature = "macros")]
#[tokio::test]
async fn api_macro_expands_to_the_plain_function() {
    #[axum_autodoc::api(tag = "Items", summary = "Ping")]
    async fn ping() -> &'static str {
        "pong"
    }

    let app = ApiRouter::new().get("/ping", ping).finish(());
    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[tokio::test]
async fn every_builder_compiles_as_a_no_op() {
    #[allow(dead_code)]
    struct Wrapper;

    impl axum_autodoc::DocInput for Wrapper {
        fn describe(cx: &mut DocContext<'_>) {
            <Json<u32> as axum_autodoc::DocInput>::describe(cx);
        }
    }

    let _openapi = OpenApi::new()
        .spec_version(OpenApiVersion::V3_1)
        .license_url("MIT", "https://example.com")
        .terms_of_service("https://example.com/terms")
        .contact("Team", None, None)
        .external_docs("https://example.com", None)
        .extension("logo", "logo.svg")
        .embed_spec(true)
        .provider(Provider::SwaggerUi(
            SwaggerRenderer::default()
                .theme("a.css")
                .dark_theme("b.css"),
        ));
    let _detail = Detail::new().response(429, "Slow down");
}

#[test]
#[allow(clippy::no_effect_underscore_binding)]
fn raw_schema_builders_have_disabled_twins() {
    let _body = |cx: &mut DocContext<'_>| cx.raw_body("application/json", ());
    let _response = |cx: &mut DocContext<'_>| cx.raw_response(200, "application/json", ());
}

struct Branded(ScalarRenderer);

impl DocsRenderer for Branded {
    fn render(&self, page: &DocsPage) -> String {
        format!("<!-- brand -->{}", self.0.render(page))
    }
}

#[test]
fn a_built_in_renderer_serves_as_a_custom_renderer_in_both_builds() {
    let _ = OpenApi::new()
        .provider(Provider::custom(Branded(ScalarRenderer::default())))
        .provider(Provider::custom(
            SwaggerRenderer::default().version("5.0.0"),
        ));
}
