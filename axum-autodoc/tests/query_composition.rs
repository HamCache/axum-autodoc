#![cfg(not(autodoc_disabled))]
#![allow(dead_code, clippy::unwrap_used, clippy::unused_async)]

mod common;

use axum::extract::Query;
use axum::Json;
use axum_autodoc::ApiRouter;
use common::spec;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Mode {
    Page { number: u32 },
    Cursor { after: String },
}

#[derive(Deserialize, JsonSchema)]
struct Listing {
    #[serde(flatten)]
    mode: Mode,
    q: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Paging {
    page: Option<u32>,
    size: u32,
}

async fn listing(Query(_): Query<Listing>) -> Json<u8> {
    Json(0)
}

async fn paging(Query(_): Query<Option<Paging>>) -> Json<u8> {
    Json(0)
}

fn parameter<'a>(operation: &'a Value, name: &str) -> &'a Value {
    operation["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == name)
        .unwrap()
}

fn names(operation: &Value) -> Vec<String> {
    let mut names: Vec<String> = operation["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn flattened_enum_fields_become_query_parameters() {
    let app = ApiRouter::new().get("/listing", listing).finish(());
    let operation = &spec(&app).await["paths"]["/listing"]["get"];
    assert_eq!(names(operation), vec!["after", "kind", "number", "q"]);
    assert_eq!(parameter(operation, "kind")["required"], true);
    assert_eq!(
        parameter(operation, "kind")["schema"]["enum"],
        serde_json::json!(["page", "cursor"])
    );
    assert_eq!(parameter(operation, "number")["required"], false);
    assert_eq!(parameter(operation, "after")["required"], false);
    assert_eq!(parameter(operation, "q")["required"], false);
}

#[tokio::test]
async fn option_struct_in_query_documents_its_fields() {
    let app = ApiRouter::new().get("/paging", paging).finish(());
    let operation = &spec(&app).await["paths"]["/paging"]["get"];
    assert_eq!(names(operation), vec!["page", "size"]);
    assert_eq!(parameter(operation, "page")["required"], false);
    assert_eq!(parameter(operation, "size")["required"], false);
}

#[cfg(feature = "garde")]
mod validated {
    use super::{names, parameter};
    use axum::Json;
    use axum_autodoc::{ApiRouter, Query};
    use garde::Validate;
    use schemars::JsonSchema;
    use serde::Deserialize;

    use super::spec;

    #[derive(Deserialize, JsonSchema, Validate)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum Mode {
        Page {
            #[garde(skip)]
            number: u32,
        },
        Cursor {
            #[garde(skip)]
            after: String,
        },
    }

    #[derive(Deserialize, JsonSchema, Validate)]
    struct Listing {
        #[serde(flatten)]
        #[garde(dive)]
        mode: Mode,
        #[garde(skip)]
        q: Option<String>,
    }

    #[derive(Deserialize, JsonSchema, Validate)]
    struct Paging {
        #[garde(skip)]
        page: Option<u32>,
        #[garde(skip)]
        size: u32,
    }

    async fn listing(Query(_): Query<Listing>) -> Json<u8> {
        Json(0)
    }

    async fn paging(Query(_): Query<Option<Paging>>) -> Json<u8> {
        Json(0)
    }

    #[tokio::test]
    async fn flattened_enum_fields_become_query_parameters() {
        let app = ApiRouter::new().get("/listing", listing).finish(());
        let operation = &spec(&app).await["paths"]["/listing"]["get"];
        assert_eq!(names(operation), vec!["after", "kind", "number", "q"]);
        assert_eq!(parameter(operation, "kind")["required"], true);
        assert_eq!(parameter(operation, "number")["required"], false);
    }

    #[tokio::test]
    async fn option_struct_in_query_documents_its_fields() {
        let app = ApiRouter::new().get("/paging", paging).finish(());
        let operation = &spec(&app).await["paths"]["/paging"]["get"];
        assert_eq!(names(operation), vec!["page", "size"]);
        assert_eq!(parameter(operation, "size")["required"], false);
    }
}
