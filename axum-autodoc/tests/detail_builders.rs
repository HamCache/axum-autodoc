#![cfg(not(autodoc_disabled))]

mod common;

use axum::Json;
use axum_autodoc::openapi::{Document, OAuthFlow, OAuthFlows};
use axum_autodoc::{ApiRouter, Detail, OpenApi, SecurityScheme};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Serialize, JsonSchema)]
struct Limit {
    retry_after: u32,
}

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

#[derive(Serialize, JsonSchema)]
#[allow(dead_code)]
enum Tier {
    Free,
    Paid,
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Page {
    #[schemars(example = 3)]
    size: u32,
}

async fn find_user() -> Json<User> {
    Json(User {
        name: "ann".to_string(),
    })
}

async fn create_user(Json(user): Json<Page>) -> Json<User> {
    Json(User {
        name: user.size.to_string(),
    })
}

async fn first_page() -> Json<Page> {
    Json(Page { size: 3 })
}

fn as_json(document: &Document) -> Value {
    serde_json::to_value(document).unwrap_or_default()
}

fn as_version(mut document: Document, version: &str) -> Value {
    document.openapi = version.to_string();
    as_json(&document)
}

fn read_scope() -> BTreeMap<String, String> {
    BTreeMap::from([("read".to_string(), "Read invoices".to_string())])
}

fn client_credentials() -> OAuthFlow {
    OAuthFlow {
        token_url: Some("https://auth.example.com/token".to_string()),
        scopes: read_scope(),
        ..OAuthFlow::default()
    }
}

fn oauth2(flows: OAuthFlows) -> SecurityScheme {
    SecurityScheme::OAuth2 {
        flows,
        description: Some("Example identity provider".to_string()),
        deprecated: false,
        oauth2_metadata_url: None,
    }
}

fn schemes_of(openapi: OpenApi) -> Document {
    common::document(&ApiRouter::<()>::new().openapi(openapi))
}

#[test]
fn detail_response_with_matches_the_macro() {
    let router = ApiRouter::<()>::new()
        .get("/users/{id}", find_user)
        .detail(&Detail::new().response_with::<Json<Limit>>(429, "slow down"));

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["paths"]["/users/{id}"]["get"]["responses"]["429"],
        json!({
            "description": "slow down",
            "content": {
                "application/json": {"schema": {"$ref": "#/components/schemas/Limit"}}
            }
        })
    );
    assert_eq!(
        document["components"]["schemas"]["Limit"]["properties"]["retry_after"]["type"],
        "integer"
    );
}

#[test]
fn header_schemas_are_walked_by_the_schema_visitors() {
    let router = ApiRouter::<()>::new()
        .get("/users/{id}", find_user)
        .detail(&Detail::new().response_header::<Tier>(200, "x-tier", "The caller's plan"));

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["paths"]["/users/{id}"]["get"]["responses"]["200"]["headers"]["x-tier"],
        json!({
            "description": "The caller's plan",
            "schema": {"$ref": "#/components/schemas/Tier"}
        })
    );
    assert_eq!(
        document["components"]["schemas"]["Tier"]["enum"],
        json!(["Free", "Paid"])
    );
}

#[test]
fn schemars_examples_pass_through() {
    let router = ApiRouter::<()>::new().get("/pages/first", first_page);

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["components"]["schemas"]["Page"]["properties"]["size"]["examples"],
        json!([3])
    );
}

#[test]
fn response_example_documented_by_name() {
    let router = ApiRouter::<()>::new()
        .get("/users/{id}", find_user)
        .detail(&Detail::new().response_example(200, "ann", json!({"name": "ann"})));

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["paths"]["/users/{id}"]["get"]["responses"]["200"]["content"]["application/json"]
            ["examples"]["ann"],
        json!({"value": {"name": "ann"}})
    );
}

#[test]
fn request_example_documented_by_name() {
    let router = ApiRouter::<()>::new()
        .post("/users", create_user)
        .detail(&Detail::new().request_example("small", json!({"size": 1})));

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["paths"]["/users"]["post"]["requestBody"]["content"]["application/json"]["examples"]
            ["small"],
        json!({"value": {"size": 1}})
    );
}

#[test]
fn oauth2_scheme_with_scopes_documented() {
    let scheme = oauth2(OAuthFlows {
        client_credentials: Some(client_credentials()),
        ..OAuthFlows::default()
    });
    let router = ApiRouter::<()>::new()
        .openapi(OpenApi::new().security_scheme("oauth", scheme))
        .get("/users/{id}", find_user)
        .detail(&Detail::new().security_scopes("oauth", ["read"]));

    let document = as_json(&common::document(&router));

    assert_eq!(
        document["components"]["securitySchemes"]["oauth"],
        json!({
            "type": "oauth2",
            "description": "Example identity provider",
            "flows": {
                "clientCredentials": {
                    "tokenUrl": "https://auth.example.com/token",
                    "scopes": {"read": "Read invoices"}
                }
            }
        })
    );
    assert_eq!(
        document["paths"]["/users/{id}"]["get"]["security"],
        json!([{"oauth": ["read"]}])
    );
}

#[test]
fn device_authorization_only_under_3_2() {
    let device = OAuthFlow {
        device_authorization_url: Some("https://auth.example.com/device".to_string()),
        ..client_credentials()
    };
    let scheme = oauth2(OAuthFlows {
        client_credentials: Some(client_credentials()),
        device_authorization: Some(device),
        ..OAuthFlows::default()
    });
    let document = schemes_of(OpenApi::new().security_scheme("oauth", scheme));

    let older = as_version(document.clone(), "3.1.1");
    let current = as_version(document, "3.2.0");

    assert_eq!(
        older["components"]["securitySchemes"]["oauth"]["flows"],
        json!({
            "clientCredentials": {
                "tokenUrl": "https://auth.example.com/token",
                "scopes": {"read": "Read invoices"}
            }
        })
    );
    assert_eq!(
        current["components"]["securitySchemes"]["oauth"]["flows"]["deviceAuthorization"],
        json!({
            "deviceAuthorizationUrl": "https://auth.example.com/device",
            "tokenUrl": "https://auth.example.com/token",
            "scopes": {"read": "Read invoices"}
        })
    );
}

#[test]
fn open_id_connect_and_mutual_tls_documented() {
    let document = schemes_of(
        OpenApi::new()
            .security_scheme(
                "oidc",
                SecurityScheme::OpenIdConnect {
                    url: "https://auth.example.com/.well-known/openid-configuration".to_string(),
                    description: None,
                },
            )
            .security_scheme(
                "mtls",
                SecurityScheme::MutualTls {
                    description: Some("Client certificates".to_string()),
                },
            ),
    );

    for version in ["3.2.0", "3.1.1"] {
        assert_eq!(
            as_version(document.clone(), version)["components"]["securitySchemes"],
            json!({
                "oidc": {
                    "type": "openIdConnect",
                    "openIdConnectUrl": "https://auth.example.com/.well-known/openid-configuration"
                },
                "mtls": {"type": "mutualTLS", "description": "Client certificates"}
            }),
            "{version}"
        );
    }
}

#[cfg(feature = "extra")]
mod extra {
    use super::*;
    use axum_extra::TypedHeader;
    use axum_extra::headers::ETag;

    #[test]
    fn response_with_body_keeps_its_headers() {
        let router = ApiRouter::<()>::new()
            .get("/users/{id}", find_user)
            .detail(&Detail::new().response_with::<(TypedHeader<ETag>, Json<User>)>(200, "ok"));

        let document = as_json(&common::document(&router));
        let response = &document["paths"]["/users/{id}"]["get"]["responses"]["200"];

        assert_eq!(response["headers"]["etag"]["required"], true);
        assert_eq!(
            response["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/User"
        );
    }
}
