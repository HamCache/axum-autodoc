// Run: `cargo run -p axum-autodoc --example api_key --features test-client`; it calls routes that need an API key with a right, a wrong and no key, serving nothing
#![allow(clippy::unused_async_trait_impl)]

use axum::Json;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum_autodoc::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, api, api_key_matches};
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
struct CustomerKeys(Arc<RwLock<HashMap<String, Customer>>>);

impl ApiKeyAuth for Customer {
    type State = CustomerKeys;
    const SCHEME: &'static str = "customerKey";
    const NAME: &'static str = "x-customer-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(key: &str, keys: &CustomerKeys) -> axum::response::Result<Option<Self>> {
        let keys = keys.0.read().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok(keys.get(key).cloned())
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

#[tokio::main]
async fn main() {
    let ann = Customer {
        name: "Ann".to_string(),
    };
    let client = app().test_client(AppState {
        partner: PartnerKey("partner-secret".to_string()),
        customers: CustomerKeys(Arc::new(RwLock::new(HashMap::from([(
            "ann-secret".to_string(),
            ann,
        )])))),
    });

    let with_key = client.get("/report").header("x-api-key", "partner-secret");
    assert_eq!(with_key.send().await.text(), "the report");
    let wrong_key = client.get("/report").header("x-api-key", "guess");
    assert_eq!(wrong_key.send().await.status(), StatusCode::UNAUTHORIZED);
    let no_key = client.get("/report").send().await;
    assert_eq!(no_key.status(), StatusCode::UNAUTHORIZED);

    let customer = client.get("/me").header("x-customer-key", "ann-secret");
    assert_eq!(customer.send().await.json::<String>(), "Ann");
    let anonymous = client.get("/prices").send().await;
    assert_eq!(anonymous.text(), "public prices");
    let wrong_key = client.get("/prices").header("x-customer-key", "guess");
    assert_eq!(wrong_key.send().await.status(), StatusCode::UNAUTHORIZED);

    eprintln!("every request was answered as expected");
}
