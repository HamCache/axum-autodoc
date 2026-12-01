#![cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    not(autodoc_disabled)
))]
#![allow(clippy::unwrap_used)]

#[allow(dead_code, clippy::print_stdout)]
#[path = "../examples/readme.rs"]
mod readme;

use axum_autodoc::ApiRouter;
use serde_json::{json, Value};

fn document() -> Value {
    let router = ApiRouter::<readme::AppState>::new()
        .get("/profile", readme::profile)
        .get("/profile/settings", readme::profile_settings);
    serde_json::to_value(router.document()).unwrap()
}

fn error_response(description: &str) -> Value {
    json!({
        "description": description,
        "content": {
            "application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}
        }
    })
}

#[test]
fn derived_error_enum_overrides_each_status_of_one_route() {
    let document = document();
    let responses = &document["paths"]["/profile"]["get"]["responses"];

    assert_eq!(
        responses["401"],
        error_response("Missing or expired access token")
    );
    assert_eq!(responses["404"], error_response("Profile not found"));
    assert_eq!(
        responses["500"],
        error_response("Profile store unavailable")
    );
    assert_eq!(
        responses["200"]["content"]["application/json"]["schema"],
        json!({"$ref": "#/components/schemas/Profile"})
    );
}

#[test]
fn auth_result_mapped_to_own_error_keeps_one_401_and_the_bearer_scheme() {
    let document = document();
    let operation = &document["paths"]["/profile"]["get"];

    assert_eq!(operation["security"], json!([{"bearerAuth": []}]));
    assert_eq!(
        operation["responses"]["401"]["description"],
        "Missing or expired access token"
    );
}

#[test]
fn api_attribute_overrides_the_statuses_of_an_auth_route() {
    let document = document();
    let responses = &document["paths"]["/profile/settings"]["get"]["responses"];

    assert_eq!(
        responses["401"],
        error_response("Missing or expired access token")
    );
    assert_eq!(
        responses["500"],
        error_response("Profile store unavailable")
    );
}

#[test]
fn error_body_schema_is_documented_once() {
    let document = document();

    assert_eq!(
        document["components"]["schemas"]["ErrorResponse"]["properties"]["message"]["type"],
        "string"
    );
}
