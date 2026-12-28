// Run: `cargo run -p axum-autodoc --example api_key --features test-client`; it calls routes that need an API key with a right, a wrong and no key, serving nothing
#![allow(clippy::unused_async_trait_impl)]

use axum::Json;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum_autodoc::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, api, api_key_matches};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
struct PartnerKey(String);

struct Partner;

impl ApiKeyAuth for Partner {
    type State = PartnerKey;
    const SCHEME: &'static str = "partnerKey";
    const NAME: &'static str = "x-api-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(key: &str, expected: &PartnerKey) -> axum::response::Result<Option<Self>> {
        Ok(api_key_matches(key, &expected.0).then_some(Self))
    }
}

#[derive(Clone)]
struct Customer {
    name: String,
}

#[derive(Clone)]
struct CustomerKeys(Arc<RwLock<HashMap<[u8; 32], Customer>>>);

impl ApiKeyAuth for Customer {
    type State = CustomerKeys;
    const SCHEME: &'static str = "customerKey";
    const NAME: &'static str = "x-customer-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(key: &str, keys: &CustomerKeys) -> axum::response::Result<Option<Self>> {
        let hash: [u8; 32] = Sha256::digest(key).into();
        let keys = keys.0.read().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok(keys.get(&hash).cloned())
    }
}

#[derive(Clone)]
struct AppState {
    partner: PartnerKey,
    customers: CustomerKeys,
}

impl FromRef<AppState> for PartnerKey {
    fn from_ref(state: &AppState) -> Self {
        state.partner.clone()
    }
}

impl FromRef<AppState> for CustomerKeys {
    fn from_ref(state: &AppState) -> Self {
        state.customers.clone()
    }
}

#[api(summary = "The report for partners")]
async fn report(ApiKey(_partner): ApiKey<Partner>) -> &'static str {
    "the report"
}

#[api(summary = "Who am I", response(503, "The key store is down"))]
async fn me(ApiKey(customer): ApiKey<Customer>) -> Json<String> {
    Json(customer.name)
}

#[api(summary = "The price list", response(503, "The key store is down"))]
async fn prices(customer: Option<ApiKey<Customer>>) -> String {
    match customer {
        Some(ApiKey(customer)) => format!("prices for {}", customer.name),
        None => "public prices".to_string(),
    }
}

fn app() -> ApiRouter<AppState> {
    ApiRouter::new()
        .get("/report", report)
        .get("/me", me)
        .get("/prices", prices)
}

fn state(partner_key: String, customer_keys: &[(&str, &str)]) -> AppState {
    let customers = customer_keys.iter().map(|(key, name)| {
        let hash: [u8; 32] = Sha256::digest(key).into();
        let name = (*name).to_string();
        (hash, Customer { name })
    });
    AppState {
        partner: PartnerKey(partner_key),
        customers: CustomerKeys(Arc::new(RwLock::new(customers.collect()))),
    }
}

#[tokio::main]
async fn main() {
    let state = state("partner-secret".to_string(), &[("ann-secret", "Ann")]);
    let client = app().test_client(state);

    for (path, header, key, status) in [
        (
            "/report",
            "x-api-key",
            Some("partner-secret"),
            StatusCode::OK,
        ),
        (
            "/report",
            "x-api-key",
            Some("guess"),
            StatusCode::UNAUTHORIZED,
        ),
        ("/report", "x-api-key", None, StatusCode::UNAUTHORIZED),
        ("/me", "x-customer-key", Some("ann-secret"), StatusCode::OK),
        (
            "/me",
            "x-customer-key",
            Some("guess"),
            StatusCode::UNAUTHORIZED,
        ),
        ("/me", "x-customer-key", None, StatusCode::UNAUTHORIZED),
        (
            "/prices",
            "x-customer-key",
            Some("ann-secret"),
            StatusCode::OK,
        ),
        (
            "/prices",
            "x-customer-key",
            Some("guess"),
            StatusCode::UNAUTHORIZED,
        ),
        ("/prices", "x-customer-key", None, StatusCode::OK),
    ] {
        let mut request = client.get(path);
        if let Some(key) = key {
            request = request.header(header, key);
        }
        let reply = request.send().await;
        assert_eq!(reply.status(), status, "{path} with {key:?}");
        eprintln!(
            "GET {path} with {key:?}: {} {}",
            reply.status(),
            reply.text()
        );
    }
}
