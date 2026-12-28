#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Request};
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn, map_response};
use axum::response::{IntoResponse, Response};
use axum_autodoc::routing::{MethodFilter, any, any_service, get, get_service, on, on_service};
use axum_autodoc::{ApiRouter, Detail, Method};
use common::{get as get_reply, send};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::convert::Infallible;
use tower::service_fn;

#[derive(Serialize, JsonSchema)]
struct Note {
    text: String,
}

#[derive(Deserialize, JsonSchema)]
struct NewNote {
    text: String,
}

fn note(text: &str) -> Json<Note> {
    Json(Note {
        text: text.to_string(),
    })
}

async fn read_note() -> Json<Note> {
    note("first")
}

async fn list_notes() -> Json<Note> {
    note("all")
}

async fn create_note(Json(new): Json<NewNote>) -> Json<Note> {
    note(&new.text)
}

async fn update_note(Json(new): Json<NewNote>) -> Json<Note> {
    note(&new.text)
}

async fn find_note(Path(id): Path<u32>) -> Json<Note> {
    note(&id.to_string())
}

async fn proxy() -> String {
    "proxied".to_string()
}

async fn missing() -> StatusCode {
    StatusCode::IM_A_TEAPOT
}

async fn me() -> &'static str {
    "me"
}

async fn served_by(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert("x-served-by", HeaderValue::from_static("layer"));
    response
}

async fn require_token(request: Request, next: Next) -> Response {
    if request.headers().contains_key(AUTHORIZATION) {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

fn document(router: &ApiRouter) -> Value {
    serde_json::to_value(common::document(router)).unwrap()
}

fn methods(item: &Value) -> Vec<String> {
    let mut methods: Vec<String> = item
        .as_object()
        .into_iter()
        .flatten()
        .map(|(method, _)| method.clone())
        .collect();
    methods.sort();
    methods
}

fn operation_ids(item: &Value) -> Value {
    item.as_object()
        .into_iter()
        .flatten()
        .map(|(method, operation)| (method.clone(), operation["operationId"].clone()))
        .collect()
}

fn note_ref() -> Value {
    json!({ "$ref": "#/components/schemas/Note" })
}

#[test]
fn chained_method_router_documents_each_method() {
    let router = ApiRouter::new().route("/x", get(read_note).post(create_note));

    let item = &document(&router)["paths"]["/x"];

    assert_eq!(methods(item), ["get", "post"]);
    assert_eq!(item["get"]["operationId"], "read_note");
    assert_eq!(
        item["get"]["responses"]["200"]["content"]["application/json"]["schema"],
        note_ref()
    );
    assert_eq!(item["post"]["operationId"], "create_note");
    assert_eq!(
        item["post"]["requestBody"]["content"]["application/json"]["schema"],
        json!({ "$ref": "#/components/schemas/NewNote" })
    );
    assert_eq!(
        item["post"]["responses"]["200"]["content"]["application/json"]["schema"],
        note_ref()
    );
}

#[test]
#[should_panic(
    expected = "Overlapping method route. Cannot add two method routes that both handle `GET`"
)]
fn duplicate_method_in_one_method_router_panics_as_axum_does() {
    drop::<ApiRouter>(ApiRouter::new().route("/x", get(read_note).get(list_notes)));
}

#[tokio::test]
async fn any_documents_five_methods_with_suffixed_ids() {
    let router = ApiRouter::new().route("/p", any(proxy));
    let document = document(&router);
    let app = router.finish(());

    let head = send(&app, Request::head("/p").body(Body::empty()).unwrap()).await;

    assert_eq!(
        operation_ids(&document["paths"]["/p"]),
        json!({
            "get": "proxy_get",
            "post": "proxy_post",
            "put": "proxy_put",
            "patch": "proxy_patch",
            "delete": "proxy_delete",
        })
    );
    assert_eq!(head.status, StatusCode::OK);
}

#[test]
fn on_documents_exactly_the_filters_methods() {
    let router = ApiRouter::new().route(
        "/n",
        on(MethodFilter::PUT.or(MethodFilter::PATCH), update_note),
    );

    let item = &document(&router)["paths"]["/n"];

    assert_eq!(methods(item), ["patch", "put"]);
    assert_eq!(
        item["patch"]["requestBody"]["content"]["application/json"]["schema"],
        item["put"]["requestBody"]["content"]["application/json"]["schema"]
    );
}

#[tokio::test]
async fn a_method_chosen_at_run_time_is_served_and_documented_alone() {
    for method in Method::ALL {
        let router = ApiRouter::new().route("/chosen", on(method.into(), proxy));

        let document = router.document();
        assert!(document.paths["/chosen"].keys().eq([&method]));

        let app = router.finish(());
        for asked in Method::ALL {
            let request = Request::builder()
                .method(asked.as_str().to_uppercase().as_str())
                .uri("/chosen")
                .body(Body::empty())
                .unwrap();
            let served = asked == method || (asked == Method::Head && method == Method::Get);
            let expected = if served {
                StatusCode::OK
            } else {
                StatusCode::METHOD_NOT_ALLOWED
            };
            assert_eq!(
                send(&app, request).await.status,
                expected,
                "{asked:?} on a route for {method:?}"
            );
        }
    }
}

#[test]
#[allow(deprecated)]
fn route_method_keeps_the_0_2_behaviour() {
    let router = ApiRouter::new().route_method(Method::Get, "/notes/{id}", find_note);

    let document = document(&router);

    assert_eq!(
        document["paths"],
        json!({
            "/notes/{id}": {
                "get": {
                    "operationId": "find_note",
                    "summary": "Find note",
                    "parameters": [{
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "schema": { "type": "integer", "format": "uint32", "minimum": 0 }
                    }],
                    "responses": {
                        "200": {
                            "description": "OK",
                            "content": { "application/json": { "schema": note_ref() } }
                        },
                        "400": {
                            "description": "Bad Request",
                            "content": { "text/plain": { "schema": { "type": "string" } } }
                        }
                    }
                }
            }
        })
    );
}

#[test]
fn detail_after_route_applies_to_every_method_it_added() {
    let router = ApiRouter::new()
        .route("/x", get(read_note).post(create_note))
        .detail(&Detail::new().tag("T"));

    let item = &document(&router)["paths"]["/x"];

    assert_eq!(item["get"]["tags"], json!(["T"]));
    assert_eq!(item["post"]["tags"], json!(["T"]));
}

#[tokio::test]
async fn served_only_calls_add_nothing_to_the_document() {
    let router = ApiRouter::new()
        .route(
            "/notes",
            get(list_notes).post_service(service_fn(|_: Request| async {
                Ok::<_, Infallible>("posted")
            })),
        )
        .route_service(
            "/health",
            service_fn(|_: Request| async { Ok::<_, Infallible>("healthy") }),
        )
        .nest_service(
            "/static",
            service_fn(|_: Request| async { Ok::<_, Infallible>("static file") }),
        )
        .fallback(missing)
        .layer(map_response(served_by));
    let document = document(&router);
    let app = router.finish(());

    let posted = send(&app, Request::post("/notes").body(Body::empty()).unwrap()).await;
    let health = get_reply(&app, "/health").await;
    let file = get_reply(&app, "/static/app.css").await;
    let nowhere = get_reply(&app, "/nowhere").await;
    let notes = get_reply(&app, "/notes").await;

    assert_eq!(methods(&document["paths"]), ["/notes"]);
    assert_eq!(methods(&document["paths"]["/notes"]), ["get"]);
    assert_eq!(posted.body, "posted");
    assert_eq!(health.body, "healthy");
    assert_eq!(file.body, "static file");
    assert_eq!(nowhere.status, StatusCode::IM_A_TEAPOT);
    assert_eq!(notes.headers["x-served-by"], "layer");
}

#[test]
#[should_panic(
    expected = "Adding a route_layer before any routes is a no-op. Add the routes you want the layer to apply to first."
)]
fn route_layer_before_routes_panics_as_axum_does() {
    drop::<ApiRouter>(ApiRouter::new().route_layer(map_response(served_by)));
}

#[tokio::test]
async fn guard_documents_a_layers_auth() {
    let router = ApiRouter::new()
        .guard(Detail::new().security("bearerAuth"))
        .get("/me", me)
        .layer(from_fn(require_token));
    let document = document(&router);
    let app = router.finish(());

    let anonymous = get_reply(&app, "/me").await;
    let signed_in = send(
        &app,
        Request::get("/me")
            .header(AUTHORIZATION, "Bearer token")
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(
        document["paths"]["/me"]["get"]["security"],
        json!([{ "bearerAuth": [] }])
    );
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    assert_eq!(signed_in.status, StatusCode::OK);
}

fn other() -> impl tower::Service<
    Request,
    Response = &'static str,
    Error = Infallible,
    Future = impl Send + 'static,
> + Clone
+ Send
+ Sync
+ 'static {
    service_fn(|_: Request| async { Ok::<_, Infallible>("other") })
}

#[tokio::test]
async fn method_router_has_axums_fallback_service() {
    let router = ApiRouter::new().route("/notes", get(list_notes).fallback_service(other()));
    let document = document(&router);
    let app = router.finish(());

    let listed = get_reply(&app, "/notes").await;
    let posted = send(&app, Request::post("/notes").body(Body::empty()).unwrap()).await;

    assert_eq!(methods(&document["paths"]["/notes"]), ["get"]);
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(posted.body, "other");
}

#[tokio::test]
async fn fallback_service_after_any_drops_the_any_documentation() {
    let router = ApiRouter::new().route("/proxy", any(proxy).fallback_service(other()));
    let document = document(&router);
    let app = router.finish(());

    let reply = get_reply(&app, "/proxy").await;

    assert_eq!(document["paths"].get("/proxy"), None);
    assert_eq!(reply.body, "other");
}

#[tokio::test]
async fn free_service_functions_serve_without_documenting() {
    let router = ApiRouter::new()
        .route("/got", get_service(other()))
        .route("/on", on_service(MethodFilter::POST, other()))
        .route("/any", any_service(other()));
    let document = document(&router);
    let app = router.finish(());

    let got = get_reply(&app, "/got").await;
    let on = send(&app, Request::post("/on").body(Body::empty()).unwrap()).await;
    let anything = send(&app, Request::put("/any").body(Body::empty()).unwrap()).await;

    assert_eq!(
        document["paths"].as_object().map(serde_json::Map::len),
        Some(0)
    );
    assert_eq!(got.body, "other");
    assert_eq!(on.body, "other");
    assert_eq!(anything.body, "other");
}
