#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum_autodoc::openapi::{OAuthFlow, OAuthFlows, ParameterLocation};
use axum_autodoc::{ApiRouter, Detail, DocContext, DocInput, OpenApi, SecurityScheme};
use serde_json::{Value, json};
use std::future::{Future, ready};

struct SessionCookie;

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for SessionCookie {
    type Rejection = axum::http::StatusCode;

    fn from_request_parts(
        _parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(Ok(Self))
    }
}

impl DocInput for SessionCookie {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme("session", api_key());
        cx.require_security("session");
    }
}

async fn ping() -> &'static str {
    "pong"
}

async fn with_session(_session: SessionCookie) -> &'static str {
    "pong"
}

fn bearer() -> SecurityScheme {
    SecurityScheme::Http {
        scheme: "bearer".to_string(),
        bearer_format: Some("JWT".to_string()),
    }
}

fn api_key() -> SecurityScheme {
    SecurityScheme::ApiKey {
        name: "sid".to_string(),
        location: ParameterLocation::Cookie,
    }
}

fn openid(description: Option<&str>) -> SecurityScheme {
    SecurityScheme::OpenIdConnect {
        url: "https://auth.example.com/.well-known/openid-configuration".to_string(),
        description: description.map(str::to_string),
    }
}

fn mutual_tls(description: Option<&str>) -> SecurityScheme {
    SecurityScheme::MutualTls {
        description: description.map(str::to_string),
    }
}

fn served(openapi: OpenApi) -> Value {
    let document = common::document(&schemes_router(openapi));
    serde_json::to_value(document).unwrap()
}

fn served_as(version: &str, openapi: OpenApi) -> Value {
    let router = schemes_router(openapi.spec_version(version.parse().unwrap()));
    let document = common::document_written_as(&router, version);
    serde_json::to_value(document).unwrap()
}

fn schemes_router(openapi: OpenApi) -> ApiRouter {
    ApiRouter::new()
        .openapi(openapi.title("Schemes"))
        .get("/ping", ping)
}

fn scheme(document: &Value, name: &str) -> Value {
    document["components"]["securitySchemes"][name].clone()
}

fn described_bearer(version: &str) -> Value {
    let openapi = OpenApi::new()
        .security_scheme("bearerAuth", bearer())
        .security_scheme_description("bearerAuth", "Send the access token");
    scheme(&served_as(version, openapi), "bearerAuth")
}

#[test]
fn describes_an_http_scheme() {
    assert_eq!(
        described_bearer("3.2.0"),
        json!({
            "type": "http",
            "scheme": "bearer",
            "bearerFormat": "JWT",
            "description": "Send the access token"
        })
    );
}

#[test]
fn describes_an_http_scheme_under_3_1() {
    assert_eq!(
        described_bearer("3.1.0")["description"],
        "Send the access token"
    );
}

#[test]
fn describes_an_http_scheme_under_3_0() {
    assert_eq!(
        described_bearer("3.0.3")["description"],
        "Send the access token"
    );
}

#[test]
fn describes_an_api_key_scheme() {
    let openapi = OpenApi::new()
        .security_scheme("session", api_key())
        .security_scheme_description("session", "Browser session cookie");

    assert_eq!(
        scheme(&served(openapi), "session"),
        json!({
            "type": "apiKey",
            "name": "sid",
            "in": "cookie",
            "description": "Browser session cookie"
        })
    );
}

#[test]
fn describes_a_scheme_registered_before_its_description_and_after() {
    let openapi = OpenApi::new()
        .security_scheme_description("bearerAuth", "Send the access token")
        .security_scheme("bearerAuth", bearer());

    assert_eq!(
        scheme(&served(openapi), "bearerAuth")["description"],
        "Send the access token"
    );
}

#[test]
fn the_variants_own_description_wins_over_the_method() {
    let openapi = OpenApi::new()
        .security_scheme("oidc", openid(Some("Own text")))
        .security_scheme_description("oidc", "Method text");

    assert_eq!(scheme(&served(openapi), "oidc")["description"], "Own text");
}

#[test]
fn the_method_fills_a_variant_without_a_description() {
    let openapi = OpenApi::new()
        .security_scheme("oidc", openid(None))
        .security_scheme_description("oidc", "Method text")
        .security_scheme("mtls", mutual_tls(None))
        .security_scheme_description("mtls", "Client certificate");
    let document = served(openapi);

    assert_eq!(scheme(&document, "oidc")["description"], "Method text");
    assert_eq!(
        scheme(&document, "mtls")["description"],
        "Client certificate"
    );
}

#[test]
fn a_description_for_an_unregistered_name_writes_nothing() {
    let openapi = OpenApi::new()
        .security_scheme("bearerAuth", bearer())
        .security_scheme_description("missing", "Nobody home");
    let document = served(openapi);

    assert_eq!(
        document["components"]["securitySchemes"],
        json!({"bearerAuth": {"type": "http", "scheme": "bearer", "bearerFormat": "JWT"}})
    );
}

#[test]
fn a_description_reaches_a_scheme_an_extractor_registers() {
    let openapi = OpenApi::new()
        .title("Extractor")
        .security_scheme_description("session", "Browser session cookie");
    let document = common::document(
        &ApiRouter::<()>::new()
            .openapi(openapi)
            .get("/me", with_session),
    );
    let document = serde_json::to_value(document).unwrap();

    assert_eq!(
        scheme(&document, "session")["description"],
        "Browser session cookie"
    );
}

fn mutual_tls_document(version: &str) -> Value {
    let openapi = OpenApi::new()
        .spec_version(version.parse().unwrap())
        .security_scheme("mtls", mutual_tls(None))
        .security_scheme("bearerAuth", bearer());
    let document = common::document(
        &ApiRouter::<()>::new()
            .openapi(openapi.title("Mutual"))
            .get("/only", ping)
            .detail(&Detail::new().security("mtls"))
            .get("/either", ping)
            .detail(&Detail::new().security("mtls").security("bearerAuth"))
            .get("/open", ping),
    );
    serde_json::to_value(document).unwrap()
}

#[test]
fn mutual_tls_is_left_out_of_the_components_under_3_0() {
    let document = mutual_tls_document("3.0.3");

    assert_eq!(
        document["components"]["securitySchemes"]
            .as_object()
            .map(|schemes| schemes.keys().cloned().collect::<Vec<_>>()),
        Some(vec!["bearerAuth".to_string()])
    );
}

#[test]
fn requirements_naming_mutual_tls_are_dropped_under_3_0() {
    let document = mutual_tls_document("3.0.3");

    assert_eq!(
        document["paths"]["/either"]["get"]["security"],
        json!([{"bearerAuth": []}])
    );
}

#[test]
fn a_requirement_left_empty_is_dropped_under_3_0() {
    let document = mutual_tls_document("3.0.3");

    assert_eq!(document["paths"]["/only"]["get"].get("security"), None);
}

#[test]
fn a_public_operation_stays_public_under_3_0() {
    let document = mutual_tls_document("3.0.3");

    assert_eq!(document["paths"]["/open"]["get"]["security"], json!([]));
}

#[test]
fn mutual_tls_and_its_requirements_stay_under_3_1() {
    let document = mutual_tls_document("3.1.0");

    assert_eq!(scheme(&document, "mtls"), json!({"type": "mutualTLS"}));
    assert_eq!(
        document["paths"]["/only"]["get"]["security"],
        json!([{"mtls": []}])
    );
}

#[test]
fn mutual_tls_and_its_requirements_stay_under_3_2() {
    let document = mutual_tls_document("3.2.0");

    assert_eq!(scheme(&document, "mtls"), json!({"type": "mutualTLS"}));
    assert_eq!(
        document["paths"]["/either"]["get"]["security"],
        json!([{"bearerAuth": [], "mtls": []}])
    );
}

fn device_only_oauth2(version: &str) -> Value {
    let flows = OAuthFlows {
        device_authorization: Some(OAuthFlow {
            device_authorization_url: Some("https://auth.example.com/device".to_string()),
            token_url: Some("https://auth.example.com/token".to_string()),
            ..OAuthFlow::default()
        }),
        ..OAuthFlows::default()
    };
    let openapi = OpenApi::new().security_scheme(
        "device",
        SecurityScheme::OAuth2 {
            flows,
            description: None,
            deprecated: false,
            oauth2_metadata_url: None,
        },
    );
    scheme(&served_as(version, openapi), "device")
}

#[test]
fn device_only_oauth2_has_empty_flows_below_3_2() {
    for version in ["3.0.3", "3.1.1"] {
        assert_eq!(
            device_only_oauth2(version),
            json!({"type": "oauth2", "flows": {}}),
            "{version}"
        );
    }

    assert_eq!(
        device_only_oauth2("3.2.0")["flows"]["deviceAuthorization"],
        json!({
            "deviceAuthorizationUrl": "https://auth.example.com/device",
            "tokenUrl": "https://auth.example.com/token",
            "scopes": {}
        })
    );
}
