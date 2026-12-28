#![cfg(not(autodoc_disabled))]

mod common;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, NoContent};
use axum_autodoc::{ApiRouter, Created, Detail, DocError, OpenApi, Provider};
use common::{get, spec, status_codes};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

#[derive(Deserialize, JsonSchema)]
struct NewUser {
    name: String,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Page {
    page: Option<u32>,
    limit: u32,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct PostPath {
    user_id: u32,
    slug: String,
}

struct NotFound;

impl IntoResponse for NotFound {
    fn into_response(self) -> axum::response::Response {
        StatusCode::NOT_FOUND.into_response()
    }
}

impl DocError for NotFound {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "not found")]
    }
}

async fn list(Query(_): Query<Page>) -> Json<Vec<User>> {
    Json(vec![])
}

async fn find(Path(id): Path<u32>) -> Result<Json<User>, NotFound> {
    if id == 0 {
        return Err(NotFound);
    }
    Ok(Json(User {
        id,
        name: "a".into(),
    }))
}

async fn create(Json(body): Json<NewUser>) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
    })
}

async fn post_by_struct(Path(_): Path<PostPath>) -> NoContent {
    NoContent
}

async fn post_by_tuple(Path(_): Path<(u32, String)>) -> NoContent {
    NoContent
}

async fn untyped_path() -> &'static str {
    "ok"
}

#[allow(clippy::too_many_arguments)]
async fn sixteen(
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: HeaderMap,
    _: State<()>,
    _: Json<NewUser>,
) -> NoContent {
    NoContent
}

fn app() -> axum::Router {
    ApiRouter::new()
        .openapi(OpenApi::new().title("Test").version("2.0.0"))
        .get("/users", list)
        .get("/users/{id}", find)
        .post("/users", create)
        .get("/users/{user_id}/posts/{slug}", post_by_struct)
        .get("/tuples/{a}/{b}", post_by_tuple)
        .get("/files/{*rest}", untyped_path)
        .post("/sixteen", sixteen)
        .finish(())
}

#[tokio::test]
async fn serves_info_and_version() {
    let s = spec(&app()).await;
    assert_eq!(s["openapi"], "3.2.0");
    assert_eq!(s["info"]["title"], "Test");
    assert_eq!(s["info"]["version"], "2.0.0");
}

#[tokio::test]
async fn infers_query_params_with_required_flags() {
    let s = spec(&app()).await;
    let params = &s["paths"]["/users"]["get"]["parameters"];
    assert_eq!(params[0]["name"], "limit");
    assert_eq!(params[0]["in"], "query");
    assert_eq!(params[0]["required"], true);
    assert_eq!(params[1]["name"], "page");
    assert_eq!(params[1]["required"], false);
}

#[tokio::test]
async fn infers_path_params_and_error_statuses() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/users/{id}"]["get"];
    assert_eq!(op["parameters"][0]["name"], "id");
    assert_eq!(op["parameters"][0]["in"], "path");
    assert_eq!(op["parameters"][0]["schema"]["type"], "integer");
    assert_eq!(status_codes(op), vec!["200", "400", "404"]);
    assert_eq!(op["responses"]["404"]["description"], "not found");
    assert_eq!(
        op["responses"]["400"]["content"]["text/plain"]["schema"]["type"],
        "string"
    );
    assert_eq!(op["responses"]["200"]["description"], "OK");
}

#[tokio::test]
async fn uses_component_refs() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/users"]["post"];
    assert_eq!(
        op["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/NewUser"
    );
    assert_eq!(
        op["responses"]["201"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
    assert!(s["components"]["schemas"]["User"]["properties"]["id"].is_object());
    assert!(s["components"]["schemas"]["User"].get("$schema").is_none());
}

#[tokio::test]
async fn matches_struct_path_params_by_name() {
    let s = spec(&app()).await;
    let params = &s["paths"]["/users/{user_id}/posts/{slug}"]["get"]["parameters"];
    assert_eq!(params[0]["name"], "user_id");
    assert_eq!(params[0]["schema"]["type"], "integer");
    assert_eq!(params[1]["name"], "slug");
    assert_eq!(params[1]["schema"]["type"], "string");
}

#[tokio::test]
async fn matches_tuple_path_params_by_position() {
    let s = spec(&app()).await;
    let params = &s["paths"]["/tuples/{a}/{b}"]["get"]["parameters"];
    assert_eq!(params[0]["name"], "a");
    assert_eq!(params[0]["schema"]["type"], "integer");
    assert_eq!(params[1]["name"], "b");
    assert_eq!(params[1]["schema"]["type"], "string");
}

#[tokio::test]
async fn documents_wildcards_and_untyped_params() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/files/{rest}"]["get"];
    assert_eq!(op["parameters"][0]["name"], "rest");
    assert_eq!(op["parameters"][0]["schema"]["type"], "string");
    assert_eq!(
        op["responses"]["200"]["content"]["text/plain"]["schema"]["type"],
        "string"
    );
}

#[tokio::test]
async fn supports_sixteen_arguments() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/sixteen"]["post"];
    assert!(op["requestBody"].is_object());
    assert_eq!(status_codes(op), vec!["204", "400", "413", "415", "422"]);
}

#[tokio::test]
async fn documents_every_status_axum_extractors_can_return() {
    let app = app();
    let s = spec(&app).await;
    let create = &s["paths"]["/users"]["post"];
    assert_eq!(
        status_codes(create),
        vec!["201", "400", "413", "415", "422"]
    );
    let unprocessable = common::post_json(&app, "/users", r#"{"nope":1}"#).await;
    assert_eq!(unprocessable.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        create["responses"]
            .as_object()
            .unwrap()
            .contains_key(unprocessable.status.as_str())
    );
    let list = &s["paths"]["/users"]["get"];
    assert_eq!(status_codes(list), vec!["200", "400"]);
    assert_eq!(
        get(&app, "/users?limit=x").await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn uses_function_names_as_operation_ids() {
    let s = spec(&app()).await;
    assert_eq!(s["paths"]["/users"]["get"]["operationId"], "list");
    assert_eq!(s["paths"]["/users/{id}"]["get"]["operationId"], "find");
}

#[tokio::test]
async fn routes_still_work() {
    let app = app();
    assert_eq!(get(&app, "/users/0").await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/users/3").await.json()["id"], 3);
}

#[tokio::test]
async fn serves_scalar_by_default() {
    let reply = get(&app(), "/openapi").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(reply.body.contains("@scalar/api-reference"));
    assert!(reply.body.contains(r#""url":"openapi/json""#));
}

#[tokio::test]
async fn supports_swagger_and_custom_paths() {
    let app = ApiRouter::new()
        .openapi(
            OpenApi::new()
                .path("/docs")
                .spec_path("/spec.json")
                .provider(Provider::swagger_ui()),
        )
        .get("/users", list)
        .finish(());
    let page = get(&app, "/docs").await;
    assert!(page.body.contains("swagger-ui-dist@5.35.0"));
    assert!(page.body.contains(r#""url":"spec.json""#));
    assert_eq!(get(&app, "/spec.json").await.status, StatusCode::OK);
    assert_eq!(
        get(&app, "/openapi/json").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn can_disable_ui_or_everything() {
    let no_ui = ApiRouter::new()
        .openapi(OpenApi::new().provider(Provider::None))
        .get("/users", list)
        .finish(());
    assert_eq!(get(&no_ui, "/openapi").await.status, StatusCode::NOT_FOUND);
    assert_eq!(get(&no_ui, "/openapi/json").await.status, StatusCode::OK);

    let disabled = ApiRouter::new()
        .openapi(OpenApi::new().enabled(false))
        .get("/users", list)
        .finish(());
    assert_eq!(
        get(&disabled, "/openapi/json").await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(&disabled, "/users").await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn groups_prefix_paths_and_tag_routes() {
    let app = ApiRouter::new()
        .openapi(OpenApi::new().tag("Users", "people"))
        .group("/users", |g| {
            g.tag("Users")
                .get("/", list)
                .post("/", create)
                .group("/{id}", |g| g.get("/", find))
        })
        .get("/health", untyped_path)
        .finish(());
    let s = spec(&app).await;
    assert_eq!(s["paths"]["/users"]["get"]["tags"][0], "Users");
    assert_eq!(s["paths"]["/users/{id}"]["get"]["tags"][0], "Users");
    assert!(s["paths"]["/health"]["get"].get("tags").is_none());
    assert_eq!(s["tags"][0]["description"], "people");
    assert_eq!(get(&app, "/users/5").await.status, StatusCode::OK);
}

#[tokio::test]
async fn applies_detail_and_exclusions() {
    let app = ApiRouter::new()
        .openapi(
            OpenApi::new()
                .exclude_paths(["/internal/*"])
                .exclude_methods(["delete"])
                .exclude_tags(["Secret"]),
        )
        .get("/users", list)
        .detail(
            &Detail::new()
                .summary("List users")
                .description("All of them")
                .operation_id("listUsers")
                .tag("Users")
                .deprecated(),
        )
        .get("/hidden", untyped_path)
        .detail(&Detail::new().hide())
        .get("/internal/metrics", untyped_path)
        .delete("/users/{id}", untyped_path)
        .get("/secret", untyped_path)
        .detail(&Detail::new().tag("Secret"))
        .finish(());
    let s = spec(&app).await;
    let op = &s["paths"]["/users"]["get"];
    assert_eq!(op["summary"], "List users");
    assert_eq!(op["description"], "All of them");
    assert_eq!(op["operationId"], "listUsers");
    assert_eq!(op["deprecated"], true);
    let paths: Vec<_> = s["paths"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(paths, vec!["/users"]);
    assert_eq!(get(&app, "/hidden").await.status, StatusCode::OK);
}

#[tokio::test]
async fn document_is_available_without_serving() {
    let router = ApiRouter::<()>::new().get("/users", list);
    let document = common::document(&router);
    assert!(document.paths.contains_key("/users"));
}
