#![cfg(all(feature = "macros", not(autodoc_disabled)))]

mod common;

use axum_autodoc::{ApiRouter, Detail, api};
use common::spec;

/// List every pet
///
/// Pets are returned in insertion order.
/// Second line of the description.
#[api(tags(Pets))]
async fn list_pets() -> &'static str {
    "[]"
}

#[api(tag = "Pets", operation_id = "adoptPet", summary = "Adopt")]
async fn adopt() -> &'static str {
    "ok"
}

/// Old endpoint
#[deprecated(since = "1.0.0")]
#[api]
async fn legacy() -> &'static str {
    "old"
}

#[api(hide)]
async fn internal() -> &'static str {
    "secret"
}

mod nested {
    use axum_autodoc::api;

    /// Nested handler
    #[api]
    pub async fn handler() -> &'static str {
        "nested"
    }
}

async fn plain() -> &'static str {
    "plain"
}

trait Greeting {
    fn text() -> &'static str;
}

struct English;

impl Greeting for English {
    fn text() -> &'static str {
        "hello"
    }
}

#[api(
    summary = "Greet",
    response(200, "A greeting"),
    response(429, "Too many requests")
)]
async fn greet<G: Greeting>() -> &'static str {
    G::text()
}

#[tokio::test]
#[allow(deprecated)]
async fn reads_doc_comments_and_options() {
    /// Local handler
    #[api]
    async fn local() -> &'static str {
        "local"
    }

    let app = ApiRouter::new()
        .get("/pets", list_pets)
        .post("/pets", adopt)
        .get("/legacy", legacy)
        .get("/internal", internal)
        .get("/nested", nested::handler)
        .get("/local", local)
        .get("/plain", plain)
        .detail(&Detail::new().summary("Plain"))
        .get("/greet", greet::<English>)
        .finish(());
    let s = spec(&app).await;

    let list = &s["paths"]["/pets"]["get"];
    assert_eq!(list["summary"], "List every pet");
    assert_eq!(
        list["description"],
        "Pets are returned in insertion order.\nSecond line of the description."
    );
    assert_eq!(list["tags"][0], "Pets");

    let adopt = &s["paths"]["/pets"]["post"];
    assert_eq!(adopt["summary"], "Adopt");
    assert_eq!(adopt["operationId"], "adoptPet");

    assert_eq!(s["paths"]["/legacy"]["get"]["deprecated"], true);
    assert_eq!(s["paths"]["/legacy"]["get"]["summary"], "Old endpoint");
    assert!(s["paths"].get("/internal").is_none());
    assert_eq!(s["paths"]["/nested"]["get"]["summary"], "Nested handler");
    assert_eq!(s["paths"]["/local"]["get"]["summary"], "Local handler");
    assert_eq!(s["paths"]["/plain"]["get"]["summary"], "Plain");

    let greet = &s["paths"]["/greet"]["get"];
    assert_eq!(greet["summary"], "Greet");
    assert_eq!(greet["responses"]["200"]["description"], "A greeting");
    assert_eq!(
        greet["responses"]["429"]["description"],
        "Too many requests"
    );
}
