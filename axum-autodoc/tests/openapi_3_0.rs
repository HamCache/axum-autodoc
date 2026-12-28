#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json as JsonBody;
use axum::extract::Query;
use axum_autodoc::openapi::{Json, MediaType, Method, Parameter, Response};
use axum_autodoc::{ApiRouter, OpenApi};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

async fn ping() -> &'static str {
    "pong"
}

async fn moved() -> axum::response::Redirect {
    axum::response::Redirect::to("/ping")
}

fn base(version: &str) -> axum_autodoc::openapi::Document {
    common::document_written_as(
        &ApiRouter::<()>::new()
            .openapi(
                OpenApi::new()
                    .title("Versions")
                    .spec_version(version.parse().unwrap())
                    .license("MIT"),
            )
            .get("/ping", ping)
            .get("/moved", moved),
        version,
    )
}

fn json_of(value: &Value) -> Json {
    serde_json::from_value(value.clone()).unwrap()
}

fn component(version: &str, schema: &Value) -> Value {
    let mut document = base(version);
    document
        .components
        .schemas
        .insert("Subject".to_string(), json_of(schema));
    serde_json::to_value(&document).unwrap()["components"]["schemas"]["Subject"].clone()
}

fn down(schema: &Value) -> Value {
    component("3.0.3", schema)
}

#[test]
fn license_identifier_is_replaced_by_its_url_under_3_0_only() {
    let under_3_0 = serde_json::to_value(base("3.0.3")).unwrap();
    let under_3_1 = serde_json::to_value(base("3.1.0")).unwrap();

    assert_eq!(
        under_3_0["info"]["license"],
        json!({"name": "MIT", "url": "https://spdx.org/licenses/MIT.html"})
    );
    assert_eq!(
        under_3_1["info"]["license"],
        json!({"name": "MIT", "identifier": "MIT"})
    );
}

fn license_of(version: &str, license: OpenApi) -> Value {
    let document = common::document_written_as(
        &ApiRouter::<()>::new()
            .openapi(
                license
                    .title("Versions")
                    .spec_version(version.parse().unwrap()),
            )
            .get("/ping", ping),
        version,
    );
    serde_json::to_value(document).unwrap()["info"]["license"].clone()
}

#[test]
fn spdx_identifier_becomes_url_under_3_0() {
    assert_eq!(
        license_of("3.0.3", OpenApi::new().license("MIT")),
        json!({"name": "MIT", "url": "https://spdx.org/licenses/MIT.html"})
    );
    for version in ["3.1.1", "3.2.0"] {
        assert_eq!(
            license_of(version, OpenApi::new().license("MIT")),
            json!({"name": "MIT", "identifier": "MIT"})
        );
    }
}

#[test]
fn compound_or_custom_license_gets_no_url() {
    for expression in [
        "MIT OR Apache-2.0",
        "LicenseRef-Acme",
        "DocumentRef-x:LicenseRef-y",
    ] {
        assert_eq!(
            license_of("3.0.3", OpenApi::new().license(expression)),
            json!({"name": expression})
        );
    }
}

#[test]
fn explicit_license_url_wins_under_3_0() {
    assert_eq!(
        license_of(
            "3.0.3",
            OpenApi::new().license_url("Acme", "https://acme.example/license")
        ),
        json!({"name": "Acme", "url": "https://acme.example/license"})
    );
}

#[test]
fn a_nullable_type_array_becomes_the_single_type_with_nullable() {
    assert_eq!(
        down(&json!({"type": ["integer", "null"], "minimum": 0})),
        json!({"type": "integer", "nullable": true, "minimum": 0})
    );
}

#[test]
fn a_null_only_type_becomes_nullable_with_an_enum_of_null() {
    assert_eq!(
        down(&json!({"type": "null"})),
        json!({"nullable": true, "enum": [null]})
    );
    assert_eq!(
        down(&json!({"type": ["null"]})),
        json!({"nullable": true, "enum": [null]})
    );
}

#[test]
fn a_multi_type_array_becomes_an_any_of_of_single_types() {
    assert_eq!(
        down(&json!({"type": ["string", "integer", "null"], "description": "id"})),
        json!({
            "description": "id",
            "anyOf": [
                {"type": "string", "nullable": true},
                {"type": "integer", "nullable": true}
            ]
        })
    );
}

#[test]
fn a_multi_type_array_beside_an_any_of_joins_an_all_of() {
    assert_eq!(
        down(&json!({"type": ["string", "integer"], "anyOf": [{"minLength": 1}]})),
        json!({
            "anyOf": [{"minLength": 1}],
            "allOf": [{"anyOf": [{"type": "string"}, {"type": "integer"}]}]
        })
    );
}

#[test]
fn const_becomes_a_one_value_enum() {
    assert_eq!(
        down(&json!({"type": "string", "const": "created"})),
        json!({"type": "string", "enum": ["created"]})
    );
}

#[test]
fn content_encoding_base64_becomes_format_byte() {
    assert_eq!(
        down(&json!({"type": "string", "contentEncoding": "base64"})),
        json!({"type": "string", "format": "byte"})
    );
}

#[test]
fn an_octet_stream_content_media_type_becomes_format_binary() {
    assert_eq!(
        down(&json!({"type": "string", "contentMediaType": "application/octet-stream"})),
        json!({"type": "string", "format": "binary"})
    );
}

#[test]
fn other_content_keywords_are_dropped() {
    assert_eq!(
        down(&json!({
            "type": "string",
            "contentMediaType": "application/json",
            "contentSchema": {"type": "object"}
        })),
        json!({"type": "string"})
    );
}

#[test]
fn an_examples_array_becomes_the_first_example() {
    assert_eq!(
        down(&json!({"type": "string", "examples": ["a", "b"]})),
        json!({"type": "string", "example": "a"})
    );
    assert_eq!(
        down(&json!({"type": "string", "example": "kept", "examples": ["a"]})),
        json!({"type": "string", "example": "kept"})
    );
}

#[test]
fn numeric_exclusive_bounds_become_the_boolean_form() {
    assert_eq!(
        down(&json!({"type": "number", "exclusiveMinimum": 0, "exclusiveMaximum": 10.5})),
        json!({
            "type": "number",
            "minimum": 0,
            "exclusiveMinimum": true,
            "maximum": 10.5,
            "exclusiveMaximum": true
        })
    );
}

#[test]
fn a_stricter_inclusive_bound_beats_the_exclusive_one() {
    assert_eq!(
        down(
            &json!({"type": "integer", "minimum": 5, "exclusiveMinimum": 3, "maximum": 1, "exclusiveMaximum": 9})
        ),
        json!({"type": "integer", "minimum": 5, "maximum": 1})
    );
}

#[test]
fn an_inclusive_bound_equal_to_the_exclusive_one_stays_exclusive() {
    assert_eq!(
        down(
            &json!({"type": "integer", "minimum": 5, "exclusiveMinimum": 5, "maximum": 9, "exclusiveMaximum": 9})
        ),
        json!({"type": "integer", "minimum": 5, "exclusiveMinimum": true, "maximum": 9, "exclusiveMaximum": true})
    );
}

#[test]
fn ref_siblings_move_the_ref_into_an_all_of() {
    assert_eq!(
        down(&json!({"$ref": "#/components/schemas/User", "description": "the owner"})),
        json!({
            "description": "the owner",
            "allOf": [{"$ref": "#/components/schemas/User"}]
        })
    );
    assert_eq!(
        down(&json!({"$ref": "#/components/schemas/User"})),
        json!({"$ref": "#/components/schemas/User"})
    );
}

#[test]
fn a_null_branch_of_an_any_of_becomes_nullable() {
    assert_eq!(
        down(&json!({"anyOf": [{"$ref": "#/components/schemas/User"}, {"type": "null"}]})),
        json!({"anyOf": [{"$ref": "#/components/schemas/User"}], "nullable": true})
    );
}

#[test]
fn keywords_nested_anywhere_are_downgraded() {
    let nested = json!({
        "type": "object",
        "properties": {
            "const": {"type": ["string", "null"]},
            "examples": {"const": 1},
            "list": {"type": "array", "items": {"type": ["integer", "null"]}}
        },
        "additionalProperties": {"const": "x"},
        "allOf": [{"type": ["boolean", "null"]}],
        "oneOf": [{"const": 1}, {"const": 2}],
        "not": {"const": 3}
    });

    assert_eq!(
        down(&nested),
        json!({
            "type": "object",
            "properties": {
                "const": {"type": "string", "nullable": true},
                "examples": {"enum": [1]},
                "list": {"type": "array", "items": {"type": "integer", "nullable": true}}
            },
            "additionalProperties": {"enum": ["x"]},
            "allOf": [{"type": "boolean", "nullable": true}],
            "oneOf": [{"enum": [1]}, {"enum": [2]}],
            "not": {"enum": [3]}
        })
    );
}

#[test]
fn values_inside_enum_default_and_example_are_left_alone() {
    let data = json!({
        "type": "object",
        "enum": [{"type": ["a", "null"], "const": 1}],
        "default": {"const": 2},
        "example": {"examples": [3]}
    });

    assert_eq!(down(&data), data);
}

#[test]
fn three_one_only_keywords_are_dropped() {
    assert_eq!(
        down(&json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$defs": {"X": {"type": "string"}},
            "$comment": "note",
            "type": "array",
            "prefixItems": [{"type": "string"}],
            "items": {"type": "integer"},
            "contains": {"type": "string"},
            "patternProperties": {"^a": {"type": "string"}},
            "propertyNames": {"pattern": "^a"},
            "unevaluatedProperties": false,
            "dependentRequired": {"a": ["b"]},
            "if": {"type": "string"},
            "then": {"minLength": 1},
            "else": {"maxLength": 1}
        })),
        json!({"type": "array", "items": {"type": "integer"}})
    );
}

#[test]
fn boolean_schemas_become_object_schemas() {
    assert_eq!(
        down(&json!({
            "type": "object",
            "properties": {"any": true, "none": false},
            "additionalProperties": false
        })),
        json!({
            "type": "object",
            "properties": {"any": {}, "none": {"not": {}}},
            "additionalProperties": false
        })
    );
}

#[test]
fn an_array_without_items_gets_an_empty_items_schema() {
    assert_eq!(
        down(&json!({"type": "array", "prefixItems": [{"type": "string"}]})),
        json!({"type": "array", "items": {}})
    );
}

#[test]
fn extensions_and_plain_keywords_are_kept() {
    let plain = json!({
        "type": "string",
        "format": "uuid",
        "x-order": 1,
        "pattern": "^a",
        "readOnly": true,
        "nullable": true
    });

    assert_eq!(down(&plain), plain);
}

#[test]
fn parameter_header_and_media_schemas_are_downgraded() {
    let nullable = || Json::object([("type", json_of(&json!(["integer", "null"])))]);
    let mut document = base("3.0.3");
    let operation = document
        .paths
        .get_mut("/ping")
        .and_then(|item| item.get_mut(&Method::Get))
        .unwrap();
    operation
        .parameters
        .push(Parameter::query("limit", nullable(), false));
    operation.set_request_body("application/json", nullable(), true);
    let mut response = Response::with_content("ok", "application/json", nullable());
    response.content.insert(
        "application/x-ndjson".to_string(),
        MediaType::new(nullable()).with_item_schema(nullable()),
    );
    operation.responses.insert(201, response);
    let redirect = document
        .paths
        .get_mut("/moved")
        .and_then(|item| item.get_mut(&Method::Get))
        .unwrap();
    for header in redirect
        .responses
        .values_mut()
        .flat_map(|r| r.headers.values_mut())
    {
        header.schema = nullable();
    }

    let written = serde_json::to_value(&document).unwrap();
    let operation = &written["paths"]["/ping"]["get"];
    let expected = json!({"type": "integer", "nullable": true});

    assert_eq!(operation["parameters"][0]["schema"], expected);
    assert_eq!(
        operation["requestBody"]["content"]["application/json"]["schema"],
        expected
    );
    assert_eq!(
        operation["responses"]["201"]["content"]["application/json"]["schema"],
        expected
    );
    let headers = written["paths"]["/moved"]["get"]["responses"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|r| {
            r["headers"]
                .as_object()
                .into_iter()
                .flat_map(|h| h.values())
        })
        .map(|h| h["schema"].clone())
        .collect::<Vec<_>>();
    assert_eq!(headers.len(), 3);
    assert!(headers.iter().all(|schema| *schema == expected));
    assert_eq!(
        operation["responses"]["201"]["content"]["application/x-ndjson"]["x-autodoc-item-schema"],
        json!({"type": ["integer", "null"]})
    );
}

#[derive(Deserialize, JsonSchema)]
struct Listing {
    #[allow(dead_code)]
    limit: Option<i64>,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "type")]
#[allow(dead_code)]
enum Event {
    Created { id: u32 },
    Deleted { id: u32 },
}

async fn listing(Query(_): Query<Listing>) -> JsonBody<Event> {
    JsonBody(Event::Created { id: 1 })
}

fn derived(version: &str) -> Value {
    let document = common::document_written_as(
        &ApiRouter::<()>::new()
            .openapi(OpenApi::new().spec_version(version.parse().unwrap()))
            .get("/listing", listing),
        version,
    );
    serde_json::to_value(&document).unwrap()
}

fn mentions(value: &Value, forbidden: &[&str]) -> Vec<String> {
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, child)| {
                let own = forbidden.contains(&key.as_str()).then(|| key.clone());
                own.into_iter().chain(mentions(child, forbidden))
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(|i| mentions(i, forbidden)).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn derived_schemas_carry_no_three_one_keywords_under_3_0() {
    let written = derived("3.0.3");

    assert_eq!(
        mentions(&written, &["const", "contentMediaType", "prefixItems"]),
        Vec::<String>::new()
    );
    let params = &written["paths"]["/listing"]["get"]["parameters"];
    assert_eq!(
        params[0]["schema"],
        json!({"type": "integer", "format": "int64", "nullable": true})
    );
    let arrays: BTreeMap<_, _> = [(
        "type",
        written["components"]["schemas"]["Event"]["oneOf"][0]["properties"]["type"].clone(),
    )]
    .into();
    assert_eq!(
        arrays["type"],
        json!({"type": "string", "enum": ["Created"]})
    );
}

#[test]
fn three_one_and_three_two_keep_the_schemas_as_written() {
    let schema = json!({
        "type": ["integer", "null"],
        "const": 1,
        "examples": [1],
        "exclusiveMinimum": 0,
        "contentMediaType": "application/octet-stream",
        "prefixItems": [true]
    });

    for version in ["3.1.0", "3.2.0"] {
        assert_eq!(component(version, &schema), schema, "{version}");
        assert_eq!(
            serde_json::to_value(base(version)).unwrap()["info"]["license"]["identifier"],
            "MIT",
            "{version}"
        );
    }
    let written = derived("3.1.0");
    assert_eq!(
        written["paths"]["/listing"]["get"]["parameters"][0]["schema"],
        json!({"type": ["integer", "null"], "format": "int64"})
    );
}
