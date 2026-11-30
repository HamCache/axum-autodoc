#![cfg(autodoc_disabled)]

mod common;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use axum_autodoc::{ApiRouter, Created, Detail, DocContext, DocError, OpenApi, Provider};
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
        .openapi_version("3.1.0")
        .license_url("MIT", "https://example.com")
        .terms_of_service("https://example.com/terms")
        .contact("Team", None, None)
        .external_docs("https://example.com", None)
        .extension("logo", "logo.svg")
        .embed_spec(true)
        .provider(Provider::SwaggerUi(
            axum_autodoc::SwaggerRenderer::default()
                .theme("a.css")
                .dark_theme("b.css"),
        ));
    let _detail = Detail::new().response(429, "Slow down");
}
