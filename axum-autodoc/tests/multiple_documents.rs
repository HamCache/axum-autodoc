#![cfg(any(autodoc_disabled, feature = "ts"))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use axum_autodoc::{ApiRouter, Detail, OpenApi, SecurityScheme};
use common::get;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Product {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Margin {
    percent: u32,
}

#[derive(Serialize, JsonSchema)]
struct MarginChanged {
    margin: Margin,
}

async fn products() -> Json<Vec<Product>> {
    Json(vec![Product {
        name: "tea".to_string(),
    }])
}

async fn margins() -> Json<Margin> {
    Json(Margin { percent: 40 })
}

async fn staff_only(request: Request, next: Next) -> Response {
    if request.headers().contains_key("x-staff") {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

fn protect(docs: Router) -> Router {
    docs.layer(from_fn(staff_only))
}

fn public() -> OpenApi {
    OpenApi::new()
        .title("Public API")
        .exclude_tags(["Internal"])
}

fn internal() -> OpenApi {
    OpenApi::new()
        .title("Internal API")
        .path("/internal/openapi")
        .client_path(Some("/internal/client.ts"))
        .security_scheme("staff", SecurityScheme::bearer_jwt())
}

fn routes() -> ApiRouter {
    ApiRouter::new()
        .get("/products", products)
        .group("/margins", |group| {
            group
                .tag("Internal")
                .get("/", margins)
                .webhook::<MarginChanged>("margin.changed", Detail::new())
        })
}

const PUBLIC: [&str; 3] = ["/openapi", "/openapi/json", "/client.ts"];
const INTERNAL: [&str; 3] = [
    "/internal/openapi",
    "/internal/openapi/json",
    "/internal/client.ts",
];

#[tokio::test]
async fn the_routes_are_served_whatever_the_documents_leave_out() {
    let app = routes()
        .openapi(public())
        .add_openapi(internal(), protect)
        .try_finish(())
        .unwrap();

    assert_eq!(get(&app, "/products").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/margins").await.status, StatusCode::OK);
}

#[cfg(autodoc_disabled)]
#[tokio::test]
async fn the_disabled_build_serves_no_document() {
    let app = routes()
        .openapi(public())
        .add_openapi(internal(), protect)
        .finish(());
    for path in PUBLIC.into_iter().chain(INTERNAL) {
        assert_eq!(
            get(&app, path).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[cfg(all(not(autodoc_disabled), feature = "ts"))]
mod documented {
    use super::*;
    use axum::body::Body;
    use axum_autodoc::error::FinishError;
    use common::{Reply, send};
    use serde_json::Value;

    async fn as_staff(app: &Router, path: &str) -> Reply {
        let request = Request::get(path)
            .header("x-staff", "1")
            .body(Body::empty())
            .unwrap();
        send(app, request).await
    }

    async fn statuses(app: &Router, paths: [&str; 3]) -> [u16; 3] {
        let mut statuses = [0; 3];
        for (status, path) in statuses.iter_mut().zip(paths) {
            *status = get(app, path).await.status.as_u16();
        }
        statuses
    }

    fn paths(document: &Value) -> Vec<&String> {
        document["paths"].as_object().unwrap().keys().collect()
    }

    fn conflict(router: ApiRouter) -> String {
        match router.try_finish(()).unwrap_err() {
            FinishError::RouteConflict { path } => path,
            other => format!("another error: {other}"),
        }
    }

    #[tokio::test]
    async fn the_public_document_says_nothing_about_the_internal_routes() {
        let app = routes()
            .openapi(public().embed_spec(true))
            .add_openapi(internal(), protect)
            .try_finish(())
            .unwrap();

        for path in PUBLIC {
            let reply = get(&app, path).await;
            assert_eq!(reply.status, StatusCode::OK, "{path}");
            let body = reply.body.to_lowercase();
            for word in ["margin", "internal", "staff"] {
                assert!(!body.contains(word), "{path} has {word}");
            }
            assert!(body.contains("product"), "{path}");
        }
    }

    #[tokio::test]
    async fn the_internal_document_has_everything_and_is_protected() {
        let app = routes()
            .openapi(public())
            .add_openapi(internal(), protect)
            .try_finish(())
            .unwrap();

        assert_eq!(statuses(&app, INTERNAL).await, [401; 3]);
        let document = as_staff(&app, "/internal/openapi/json").await.json();
        assert_eq!(document["info"]["title"], "Internal API");
        assert_eq!(paths(&document), ["/margins", "/products"]);
        assert!(document["webhooks"]["margin.changed"].is_object());
        assert!(document["components"]["schemas"]["Margin"].is_object());
        assert!(document["components"]["securitySchemes"]["staff"].is_object());
        let page = as_staff(&app, "/internal/openapi").await.body;
        assert!(page.contains("Internal API"), "{page}");
        let client = as_staff(&app, "/internal/client.ts").await.body;
        assert!(client.contains("export type Margin = "), "{client}");
    }

    #[tokio::test]
    async fn map_docs_wraps_every_document_and_the_closure_only_its_own() {
        let everywhere = routes()
            .openapi(public())
            .add_openapi(internal(), |docs| docs)
            .map_docs(protect)
            .finish(());
        assert_eq!(statuses(&everywhere, PUBLIC).await, [401; 3]);
        assert_eq!(statuses(&everywhere, INTERNAL).await, [401; 3]);

        let own = routes()
            .openapi(public())
            .add_openapi(internal(), protect)
            .finish(());
        assert_eq!(statuses(&own, PUBLIC).await, [200; 3]);
        assert_eq!(statuses(&own, INTERNAL).await, [401; 3]);
        assert_eq!(get(&own, "/margins").await.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn an_unknown_path_is_a_404_whatever_layers_the_docs_have() {
        let closure = routes()
            .openapi(public())
            .add_openapi(internal(), protect)
            .finish(());
        let map_docs = routes().map_docs(protect).finish(());
        let without_docs = routes().openapi(OpenApi::new().enabled(false)).finish(());

        for app in [closure, map_docs, without_docs] {
            for path in ["/nope", "/products/9", "/internal/nope"] {
                assert_eq!(
                    get(&app, path).await.status,
                    StatusCode::NOT_FOUND,
                    "{path}"
                );
            }
        }
    }

    #[tokio::test]
    async fn the_apps_own_layer_and_fallback_answer_an_unknown_path() {
        async fn not_found() -> (StatusCode, &'static str) {
            (StatusCode::NOT_FOUND, "no such page")
        }
        async fn stamp(mut response: Response) -> Response {
            let value = axum::http::HeaderValue::from_static("1");
            response.headers_mut().insert("x-stamp", value);
            response
        }
        let router = || {
            routes()
                .openapi(public())
                .add_openapi(internal(), protect)
                .map_docs(|docs| docs)
        };
        let layered = router()
            .layer(axum::middleware::map_response(stamp))
            .finish(());
        assert!(
            get(&layered, "/products")
                .await
                .headers
                .contains_key("x-stamp")
        );
        assert!(
            !get(&layered, "/openapi")
                .await
                .headers
                .contains_key("x-stamp")
        );
        let private = ApiRouter::new().get("/private", products).layer(from_fn(
            async |_: Request, _: Next| StatusCode::UNAUTHORIZED,
        ));
        let merged = router().merge(private).finish(());
        assert_eq!(
            get(&merged, "/private").await.status,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(get(&merged, "/nope").await.status, StatusCode::NOT_FOUND);

        let own = router().fallback(not_found).finish(());
        assert_eq!(get(&own, "/nope").await.body, "no such page");
        let own_layered = router()
            .fallback(not_found)
            .layer(axum::middleware::map_response(stamp))
            .finish(());
        let reply = get(&own_layered, "/nope").await;
        assert_eq!(reply.body, "no such page");
        assert!(reply.headers.contains_key("x-stamp"));
        let from_the_hook = routes()
            .map_docs(|docs| docs.fallback(not_found))
            .finish(());
        assert_eq!(get(&from_the_hook, "/nope").await.body, "no such page");
    }

    #[tokio::test]
    async fn a_router_without_the_v07_checks_keeps_its_paths() {
        let app = ApiRouter::<()>::new()
            .map_router(|router| {
                router
                    .without_v07_checks()
                    .route("/:literal", axum::routing::get(|| async { "literal" }))
            })
            .merge(ApiRouter::new().get("/products", products))
            .try_finish(())
            .unwrap();
        assert_eq!(get(&app, "/:literal").await.body, "literal");
        assert_eq!(statuses(&app, PUBLIC).await, [200; 3]);
    }

    #[tokio::test]
    async fn the_docs_without_the_v07_checks_keep_their_paths() {
        let literal = || axum::routing::get(|| async { "literal" });
        let app = ApiRouter::<()>::new()
            .get("/products", products)
            .map_router(Router::without_v07_checks)
            .map_docs(move |docs| docs.without_v07_checks().route("/:help", literal()))
            .try_finish(())
            .unwrap()
            .route("/:later", literal());
        assert_eq!(get(&app, "/:help").await.body, "literal");
        assert_eq!(get(&app, "/:later").await.body, "literal");
    }

    #[tokio::test]
    async fn a_layer_answers_an_unknown_path_only_where_no_docs_are_served() {
        for (served, status) in [(true, 404), (false, 401)] {
            let app = ApiRouter::<()>::new()
                .get("/products", products)
                .openapi(OpenApi::new().enabled(served))
                .layer(from_fn(|_: Request, _: Next| async {
                    StatusCode::UNAUTHORIZED
                }))
                .finish(());
            assert_eq!(get(&app, "/nope").await.status, status, "served: {served}");
        }
    }

    #[tokio::test]
    async fn nothing_is_exported_when_a_hook_panics() {
        let target = std::env::temp_dir().join(format!(
            "axum-autodoc-many-panic-{}.json",
            std::process::id()
        ));
        let path = target.display().to_string();
        let outcome = std::panic::catch_unwind(|| {
            let _ = routes()
                .openapi(public().export_spec(&path).export_in_release(true))
                .map_docs(|docs| {
                    docs.route("/a", axum::routing::get(products))
                        .route("/a", axum::routing::get(products))
                })
                .finish(());
        });
        assert!(outcome.is_err());
        assert!(!target.exists());
    }

    #[test]
    fn exclude_tags_reads_the_tags_an_extractor_adds() {
        struct Staff;
        impl<S: Sync> axum::extract::FromRequestParts<S> for Staff {
            type Rejection = StatusCode;
            fn from_request_parts(
                _: &mut axum::http::request::Parts,
                _: &S,
            ) -> impl Future<Output = Result<Self, StatusCode>> + Send {
                std::future::ready(Ok(Self))
            }
        }
        impl axum_autodoc::DocInput for Staff {
            fn describe(cx: &mut axum_autodoc::DocContext<'_>) {
                cx.operation().add_tag("Internal");
            }
        }
        async fn report(_: Staff) -> Json<Margin> {
            margins().await
        }
        let document = ApiRouter::<()>::new()
            .openapi(public())
            .get("/report", report)
            .document();
        assert!(document.paths.is_empty());
        assert!(document.components.schemas.is_empty());
    }

    #[tokio::test]
    async fn one_document_switched_off_leaves_the_other_on() {
        let main_off = routes()
            .openapi(public().enabled(false))
            .add_openapi(internal(), |docs| docs)
            .try_finish(())
            .unwrap();
        assert_eq!(statuses(&main_off, PUBLIC).await, [404; 3]);
        assert_eq!(statuses(&main_off, INTERNAL).await, [200; 3]);

        let extra_off = routes()
            .openapi(public())
            .add_openapi(OpenApi::new().enabled(false), |docs| {
                docs.route_layer(from_fn(staff_only))
            })
            .try_finish(())
            .unwrap();
        assert_eq!(statuses(&extra_off, PUBLIC).await, [200; 3]);

        let all_off = routes()
            .openapi(public().enabled(false))
            .add_openapi(internal().enabled(false), protect)
            .map_docs(|docs| docs.route_layer(from_fn(staff_only)))
            .try_finish(())
            .unwrap();
        assert_eq!(statuses(&all_off, PUBLIC).await, [404; 3]);
        assert_eq!(statuses(&all_off, INTERNAL).await, [404; 3]);
    }

    #[tokio::test]
    async fn a_shared_path_is_a_route_conflict() {
        let with = |openapi: OpenApi| routes().openapi(public()).add_openapi(openapi, |docs| docs);

        assert_eq!(conflict(with(OpenApi::new())), "/openapi/json");
        assert_eq!(
            conflict(with(OpenApi::new().path("/internal/openapi"))),
            "/client.ts"
        );
        assert_eq!(conflict(with(internal().path("/products"))), "/products");
        assert_eq!(
            conflict(with(internal()).add_openapi(internal(), |docs| docs)),
            "/internal/openapi/json"
        );

        let app = with(OpenApi::new().title("Second").path("/internal/openapi")).finish(());
        assert_eq!(statuses(&app, PUBLIC).await, [200; 3]);
        assert_eq!(statuses(&app, INTERNAL).await, [200, 200, 404]);
        let first = get(&app, "/openapi/json").await.json();
        assert_eq!(first["info"]["title"], "Public API");
        assert!(!get(&app, "/client.ts").await.body.contains("Margin"));

        let all_taken = routes()
            .openapi(public())
            .add_openapi(OpenApi::new(), |docs| docs.route_layer(from_fn(staff_only)))
            .finish(());
        assert_eq!(statuses(&all_taken, PUBLIC).await, [200; 3]);
    }

    #[tokio::test]
    async fn a_nested_or_merged_routers_documents_are_ignored() {
        let inner = || routes().add_openapi(internal(), |docs| docs);
        for router in [
            ApiRouter::new().merge(inner()),
            ApiRouter::new().nest("/v1", inner()),
        ] {
            let app = router.openapi(public()).try_finish(()).unwrap();
            assert_eq!(statuses(&app, PUBLIC).await, [200; 3]);
            assert_eq!(statuses(&app, INTERNAL).await, [404; 3]);
        }

        let grouped = ApiRouter::<()>::new()
            .group("/v1", |group| {
                group
                    .get("/products", products)
                    .add_openapi(internal(), |docs| docs)
            })
            .try_finish(())
            .unwrap();
        assert_eq!(statuses(&grouped, INTERNAL).await, [200; 3]);
    }

    #[tokio::test]
    async fn document_is_the_main_one() {
        let router = routes()
            .openapi(public())
            .add_openapi(internal(), |docs| docs);
        let document = common::document(&router);

        assert_eq!(document.info.title, "Public API");
        assert_eq!(document.paths.len(), 1);
    }

    #[tokio::test]
    async fn exports_transforms_and_versions_are_each_documents_own() {
        let dir = std::env::temp_dir().join(format!("axum-autodoc-many-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str| dir.join(name).display().to_string();
        let app = routes()
            .openapi(
                public()
                    .export_ts(&file("public.ts"))
                    .export_in_release(true)
                    .transform(|document| document["x-audience"] = "public".into()),
            )
            .add_openapi(
                internal()
                    .spec_version(axum_autodoc::OpenApiVersion::V3_1)
                    .export_ts(&file("internal.ts"))
                    .export_spec(&file("internal.json"))
                    .export_in_release(true),
                |docs| docs,
            )
            .try_finish(())
            .unwrap();
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        let written = [
            read("public.ts"),
            read("internal.ts"),
            read("internal.json"),
        ];
        std::fs::remove_dir_all(&dir).unwrap();

        assert_eq!(written[0], get(&app, "/client.ts").await.body);
        assert_eq!(written[1], get(&app, "/internal/client.ts").await.body);
        assert_eq!(written[2], get(&app, "/internal/openapi/json").await.body);
        assert!(!written[0].contains("Margin"));
        let public = get(&app, "/openapi/json").await.json();
        let internal = get(&app, "/internal/openapi/json").await.json();
        assert_eq!(
            (&public["openapi"], &public["x-audience"]),
            (&"3.2.0".into(), &"public".into())
        );
        assert_eq!(
            (&internal["openapi"], &internal["x-audience"]),
            (&"3.1.0".into(), &Value::Null)
        );
    }

    #[tokio::test]
    async fn a_failed_export_of_any_document_is_returned() {
        let blocker =
            std::env::temp_dir().join(format!("axum-autodoc-many-blocker-{}", std::process::id()));
        std::fs::write(&blocker, "a file, not a directory").unwrap();
        let target = blocker.join("internal.json").display().to_string();
        let result = routes()
            .openapi(public())
            .add_openapi(
                internal().export_spec(&target).export_in_release(true),
                |docs| docs,
            )
            .try_finish(());
        std::fs::remove_file(&blocker).unwrap();

        assert!(matches!(result, Err(FinishError::Export(_))));
    }

    #[cfg(feature = "test-client")]
    #[tokio::test]
    async fn the_test_client_checks_a_route_only_the_second_document_has() {
        async fn teapot(mut response: Response) -> Response {
            *response.status_mut() = StatusCode::IM_A_TEAPOT;
            response
        }
        let router = || {
            ApiRouter::<()>::new()
                .tag("Internal")
                .get("/margins", margins)
                .layer(axum::middleware::map_response(teapot))
                .openapi(public())
        };
        let panics = |router: ApiRouter| async {
            let client = router.test_client(());
            let call = async move { client.get("/margins").send().await };
            tokio::spawn(call).await.is_err()
        };

        assert!(!panics(router()).await);
        assert!(panics(router().add_openapi(internal(), |docs| docs)).await);
        let off = internal().enabled(false);
        assert!(panics(router().add_openapi(off, |docs| docs)).await);
    }
    #[cfg(feature = "test-client")]
    #[tokio::test]
    async fn the_test_client_serves_no_document_that_is_off() {
        let client = routes()
            .openapi(public().enabled(false))
            .add_openapi(internal(), |docs| docs)
            .test_client(());

        assert_eq!(
            client.get("/openapi").send().await.status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            client.get("/internal/openapi").send().await.status(),
            StatusCode::OK
        );
    }
}
