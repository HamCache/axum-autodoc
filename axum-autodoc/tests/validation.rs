#![cfg(feature = "garde")]

mod common;

use axum::Json;
use axum::body::Body as HttpBody;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, Body, Params, Query};
use common::{get, post_json, send};
#[cfg(not(autodoc_disabled))]
use common::{spec, status_codes};
use garde::Validate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Validate, JsonSchema)]
struct Signup {
    #[garde(length(min = 3, max = 20))]
    name: String,
    #[garde(email)]
    email: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[garde(range(min = 1, max = 50))]
    limit: u32,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Tags {
    #[garde(length(min = 1))]
    tag: Vec<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Slug {
    #[garde(length(min = 2))]
    slug: String,
}

async fn signup(Body(body): Body<Signup>) -> Json<Signup> {
    Json(body)
}

async fn search(Query(query): Query<Search>) -> Json<u32> {
    Json(query.limit)
}

async fn by_tags(Query(query): Query<Tags>) -> Json<Vec<String>> {
    Json(query.tag)
}

async fn by_slug(Params(path): Params<Slug>) -> Json<String> {
    Json(path.slug)
}

fn app() -> axum::Router {
    ApiRouter::new()
        .post("/signup", signup)
        .get("/search", search)
        .get("/posts/{slug}", by_slug)
        .get("/tags", by_tags)
        .finish(())
}

#[tokio::test]
async fn accepts_valid_body() {
    let reply = post_json(&app(), "/signup", r#"{"name":"ann","email":"a@x.com"}"#).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json()["name"], "ann");
}

#[tokio::test]
async fn rejects_invalid_body_with_issues() {
    let reply = post_json(&app(), "/signup", r#"{"name":"a","email":"nope"}"#).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let body = reply.json();
    assert_eq!(body["error"], "validation");
    let paths: Vec<_> = body["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["path"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(paths, vec!["email", "name"]);
    assert!(body["issues"][0]["message"].is_string());
}

#[tokio::test]
async fn a_field_named_after_a_keyword_has_its_plain_name() {
    #[derive(Deserialize, Validate, JsonSchema)]
    struct Rule {
        #[garde(length(min = 1))]
        r#match: String,
        #[garde(length(min = 1))]
        order: String,
    }
    #[derive(Deserialize, Validate, JsonSchema)]
    struct Event {
        #[garde(length(min = 1))]
        r#type: String,
        #[garde(dive)]
        r#where: Rule,
        #[garde(dive)]
        rules: Vec<Rule>,
    }
    async fn record(Body(event): Body<Event>) -> String {
        let rules = event.rules.iter().chain([&event.r#where]);
        rules.fold(event.r#type.clone(), |all, rule| {
            all + &rule.r#match + &rule.order
        })
    }
    let app = ApiRouter::<()>::new().post("/events", record).finish(());
    let rule = r#"{"match":"","order":""}"#;
    let body = format!(r#"{{"type":"","where":{rule},"rules":[{rule}]}}"#);
    let reply = post_json(&app, "/events", &body).await;
    let issues = reply.json()["issues"].clone();
    let paths: Vec<_> = issues
        .as_array()
        .unwrap()
        .iter()
        .map(|i| &i["path"])
        .collect();
    assert_eq!(
        paths,
        [
            "type",
            "where.order",
            "where.match",
            "rules[0].order",
            "rules[0].match"
        ]
    );
}

#[tokio::test]
async fn rejects_malformed_json() {
    let reply = post_json(&app(), "/signup", "{").await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["error"], "malformed");
}

#[tokio::test]
async fn rejects_missing_content_type() {
    let request = Request::post("/signup")
        .body(HttpBody::from(r#"{"name":"ann","email":"a@x.com"}"#))
        .unwrap();
    let reply = send(&app(), request).await;
    assert_eq!(reply.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(reply.json()["error"], "unsupported_media_type");
}

#[tokio::test]
async fn reads_repeated_query_keys_as_arrays() {
    let reply = get(&app(), "/tags?tag=a&tag=b").await;
    assert_eq!(reply.json(), serde_json::json!(["a", "b"]));
    assert_eq!(get(&app(), "/tags").await.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_oversized_bodies_with_413() {
    let limited = app().layer(axum::extract::DefaultBodyLimit::max(8));
    let reply = post_json(&limited, "/signup", r#"{"name":"ann","email":"a@x.com"}"#).await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(reply.json()["error"], "payload_too_large");
}

#[tokio::test]
async fn validates_query_and_path() {
    let app = app();
    assert_eq!(get(&app, "/search?limit=10").await.json(), 10);
    let reply = get(&app, "/search?limit=99").await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["issues"][0]["path"], "limit");
    assert_eq!(
        get(&app, "/search?limit=x").await.json()["error"],
        "malformed"
    );
    assert_eq!(get(&app, "/posts/ok").await.status, StatusCode::OK);
    assert_eq!(get(&app, "/posts/x").await.status, StatusCode::BAD_REQUEST);
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn documents_rejections_and_constraints_from_one_schema() {
    let s = spec(&app()).await;
    let op = &s["paths"]["/signup"]["post"];
    assert_eq!(status_codes(op), vec!["200", "400", "413", "415"]);
    assert_eq!(
        op["responses"]["400"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/RequestRejection"
    );
    let signup = &s["components"]["schemas"]["Signup"]["properties"];
    assert_eq!(signup["name"]["minLength"], 3);
    assert_eq!(signup["name"]["maxLength"], 20);
    assert_eq!(signup["email"]["format"], "email");
    let search = &s["paths"]["/search"]["get"];
    assert_eq!(search["parameters"][0]["schema"]["maximum"], 50);
    assert_eq!(status_codes(search), vec!["200", "400"]);
    let slug = &s["paths"]["/posts/{slug}"]["get"]["parameters"][0];
    assert_eq!(slug["schema"]["minLength"], 2);
}
