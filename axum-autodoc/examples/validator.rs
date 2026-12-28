// Run: `cargo run -p axum-autodoc --example validator --features validator,test-client`; it sends a body that breaks several rules, prints the answer and exits, serving nothing
use axum::http::StatusCode;
use axum_autodoc::with_validator::{Body, Query};
use axum_autodoc::{ApiRouter, Created, api};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;
use validator::{Validate, ValidationError};

#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[validate(length(min = 1, max = 50))]
    name: String,
    #[validate(email(message = "not a valid email"))]
    email: String,
    #[validate(custom(function = "not_reserved"))]
    login: String,
    #[validate(nested)]
    addresses: Vec<Address>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Address {
    #[validate(length(min = 1))]
    city: String,
}

fn not_reserved(login: &str) -> Result<(), ValidationError> {
    if login == "admin" {
        return Err(ValidationError::new("reserved"));
    }
    Ok(())
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Options {
    #[validate(range(min = 1, max = 30))]
    trial_days: Option<u32>,
}

#[api(summary = "Create a user")]
async fn create_user(Query(options): Query<Options>, Body(user): Body<NewUser>) -> Created<String> {
    let days = options.trial_days.unwrap_or(14);
    Created(format!(
        "{} ({}, {}, {} addresses), {days} trial days",
        user.name,
        user.email,
        user.login,
        user.addresses.len()
    ))
}

fn app() -> ApiRouter {
    ApiRouter::new().post("/users", create_user)
}

#[tokio::main]
async fn main() {
    let client = app().test_client(());

    let refused = client
        .post("/users")
        .json(&json!({
            "name": "",
            "email": "ann",
            "login": "admin",
            "addresses": [{ "city": "Trang" }, { "city": "" }],
        }))
        .send()
        .await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    eprintln!("{}", refused.text());

    let created = client
        .post("/users?trial_days=30")
        .json(&json!({
            "name": "Ann",
            "email": "ann@example.com",
            "login": "ann",
            "addresses": [{ "city": "Trang" }],
        }))
        .send()
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    eprintln!("{}", created.text());
}
