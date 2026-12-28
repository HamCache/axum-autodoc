#![cfg(not(autodoc_disabled))]

mod common;

use axum::Json;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::NoContent;
use axum_autodoc::{
    ApiRouter, Detail, OpenApi, OpenApiVersion, Provider, ScalarRenderer, SwaggerRenderer,
};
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
        .spec_version(OpenApiVersion::V3_1)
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

const PALETTE_MARKER: &str = "--scalar-color-accent";

async fn scalar_page(renderer: ScalarRenderer) -> String {
    get(
        &app(OpenApi::new().provider(Provider::Scalar(renderer))),
        "/openapi",
    )
    .await
    .body
}

#[tokio::test]
async fn scalar_default_page_carries_the_soft_palette() {
    let body = scalar_page(ScalarRenderer::default()).await;
    assert!(body.contains(r#""theme":"none""#));
    assert!(body.contains(r#""customCss":"#));
    assert!(body.contains(PALETTE_MARKER));
    assert!(body.contains(".light-mode"));
    assert!(body.contains(".dark-mode"));
}

async fn scalar_configuration(renderer: ScalarRenderer) -> Result<serde_json::Value, String> {
    let body = scalar_page(renderer).await;
    let argument = body
        .split("Scalar.createApiReference('#app', ")
        .nth(1)
        .and_then(|rest| rest.split("</script>").next())
        .and_then(|rest| rest.strip_suffix(')'))
        .ok_or("the page does not call Scalar.createApiReference")?;
    serde_json::from_str(argument).map_err(|e| format!("the argument is not JSON: {e}"))
}

#[tokio::test]
async fn scalar_default_page_carries_a_background_gradient_in_both_modes() -> Result<(), String> {
    let configuration = scalar_configuration(ScalarRenderer::default()).await?;
    let css = configuration["customCss"]
        .as_str()
        .ok_or("the default page carries no customCss")?
        .replace(char::is_whitespace, "");
    for mode in [".light-mode{", ".dark-mode{"] {
        let block = css
            .split(mode)
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .ok_or_else(|| format!("customCss has no {mode} block"))?;
        assert!(
            block.contains("--axum-page-gradient:linear-gradient("),
            "{mode} block sets no page gradient: {block}"
        );
    }
    assert!(css.contains("var(--axum-page-gradient)"));
    Ok(())
}

#[tokio::test]
async fn scalar_default_page_hands_the_palette_to_scalar_unchanged() -> Result<(), String> {
    let configuration = scalar_configuration(ScalarRenderer::default()).await?;
    assert_eq!(
        configuration["customCss"],
        include_str!("../src/adapters/outbound/scalar-theme.css")
    );
    assert_eq!(configuration["theme"], "none");
    Ok(())
}

#[tokio::test]
async fn scalar_user_theme_replaces_the_palette() {
    let body = scalar_page(ScalarRenderer::default().config("theme", "purple")).await;
    assert!(body.contains(r#""theme":"purple""#));
    assert!(!body.contains(r#""theme":"none""#));
    assert!(!body.contains(PALETTE_MARKER));
    assert!(!body.contains(r#""customCss""#));
}

#[tokio::test]
async fn scalar_user_css_replaces_the_palette() {
    let body =
        scalar_page(ScalarRenderer::default().config("customCss", "body { margin: 0 }")).await;
    assert!(body.contains(r#""customCss":"body { margin: 0 }""#));
    assert!(!body.contains(PALETTE_MARKER));
    assert!(!body.contains(r#""theme":"none""#));
}
