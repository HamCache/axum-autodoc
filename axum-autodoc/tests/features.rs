#![cfg(not(autodoc_disabled))]

mod common;

use axum::Json;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum_autodoc::{ApiRouter, Detail, NoContent, OpenApi, Provider, SwaggerRenderer};
use common::{get, spec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    body: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Paging {
    page: Option<u32>,
    size: u32,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Search {
    q: String,
    #[serde(flatten)]
    paging: Paging,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Scope {
    org: String,
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct RepoPath {
    #[serde(flatten)]
    scope: Scope,
    repo: String,
}

async fn echo(Json(note): Json<Note>) -> Json<Note> {
    Json(note)
}

async fn search(Query(_): Query<Search>) -> NoContent {
    NoContent
}

async fn repo(Path(_): Path<RepoPath>) -> NoContent {
    NoContent
}

fn app(openapi: OpenApi) -> axum::Router {
    ApiRouter::new()
        .openapi(openapi)
        .post("/notes", echo)
        .detail(
            &Detail::new()
                .response(200, "The same note")
                .response(429, "Slow down"),
        )
        .get("/search", search)
        .get("/{org}/{repo}", repo)
        .finish(())
}

#[tokio::test]
async fn splits_request_and_response_schemas_when_they_differ() {
    let s = spec(&app(OpenApi::new())).await;
    let op = &s["paths"]["/notes"]["post"];
    assert_eq!(
        op["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/NoteInput"
    );
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Note"
    );
    let schemas = &s["components"]["schemas"];
    assert_eq!(
        schemas["Note"]["required"],
        serde_json::json!(["title", "body"])
    );
    assert_eq!(
        schemas["NoteInput"]["required"],
        serde_json::json!(["title"])
    );
}

#[tokio::test]
async fn overrides_and_adds_response_descriptions() {
    let s = spec(&app(OpenApi::new())).await;
    let responses = &s["paths"]["/notes"]["post"]["responses"];
    assert_eq!(responses["200"]["description"], "The same note");
    assert_eq!(responses["429"]["description"], "Slow down");
}

#[tokio::test]
async fn flattens_query_and_path_structs() {
    let s = spec(&app(OpenApi::new())).await;
    let names = |path: &str| -> Vec<String> {
        s["paths"][path]["get"]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| format!("{}:{}", p["name"].as_str().unwrap(), p["required"]))
            .collect()
    };
    assert_eq!(names("/search"), vec!["page:false", "q:true", "size:true"]);
    assert_eq!(names("/{org}/{repo}"), vec!["org:true", "repo:true"]);
    let org = &s["paths"]["/{org}/{repo}"]["get"]["parameters"][0];
    assert_eq!(org["schema"]["type"], "string");
}

#[tokio::test]
async fn writes_document_metadata() {
    let s = spec(&app(OpenApi::new()
        .openapi_version("3.1.0")
        .terms_of_service("https://example.com/terms")
        .contact(
            "Team",
            Some("https://example.com"),
            Some("team@example.com"),
        )
        .license_url("Proprietary", "https://example.com/license")
        .external_docs("https://docs.example.com", Some("Guides"))
        .extension("logo", serde_json::json!({ "url": "/logo.svg" }))))
    .await;
    assert_eq!(s["openapi"], "3.1.0");
    assert_eq!(s["info"]["termsOfService"], "https://example.com/terms");
    assert_eq!(s["info"]["contact"]["email"], "team@example.com");
    assert_eq!(s["info"]["license"]["url"], "https://example.com/license");
    assert_eq!(s["externalDocs"]["description"], "Guides");
    assert_eq!(s["x-logo"]["url"], "/logo.svg");
}

#[tokio::test]
async fn embeds_the_spec_in_the_page() {
    let scalar = get(&app(OpenApi::new().embed_spec(true)), "/openapi").await;
    assert!(scalar.body.contains(r#""content":{"#));
    let swagger = get(
        &app(OpenApi::new()
            .embed_spec(true)
            .provider(Provider::SwaggerUi(
                SwaggerRenderer::default()
                    .theme("/light.css")
                    .dark_theme("/dark.css"),
            ))),
        "/openapi",
    )
    .await;
    assert_eq!(swagger.status, StatusCode::OK);
    assert!(swagger.body.contains(r#""spec":{"#));
    assert!(swagger.body.contains("/dark.css"));
}
