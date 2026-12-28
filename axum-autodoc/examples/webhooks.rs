// Run: `cargo run -p axum-autodoc --example webhooks`, then open http://localhost:3000/openapi (the environment variables PORT and OPENAPI_VERSION set the port and the OpenAPI version)
use axum::Json;
use axum::http::StatusCode;
use axum_autodoc::openapi::ParameterLocation;
use axum_autodoc::{ApiRouter, Detail, OpenApi, OpenApiVersion, SecurityScheme, api};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
struct NewOrder {
    /// What the customer bought.
    item: String,
}

/// Sent once for each order, after the payment is confirmed.
#[derive(Serialize, JsonSchema)]
struct OrderPaid {
    /// The same for every delivery of one event, so a receiver can skip a repeat.
    event_id: String,
    order_id: u32,
    /// The amount in the smallest unit of the currency.
    amount: u64,
}

#[derive(Serialize, JsonSchema)]
struct OrderShipped {
    event_id: String,
    order_id: u32,
    tracking_number: Option<String>,
}

#[api(summary = "Place an order")]
#[api(response(400, "The item is empty"))]
async fn create_order(Json(order): Json<NewOrder>) -> Result<StatusCode, StatusCode> {
    if order.item.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}

fn signed(summary: &str) -> Detail {
    Detail::new()
        .summary(summary)
        .description("The `x-shop-event` header has the name of the event and `x-shop-timestamp` the time it was sent, in Unix seconds. Answer with a 2xx status within 10 seconds. Any other answer is sent again for 24 hours.")
        .security("signature")
        .response(204, "Received")
        .response(410, "Stop sending to this address")
}

fn app(version: OpenApiVersion) -> ApiRouter {
    ApiRouter::new()
        .openapi(
            OpenApi::new()
                .title("Shop")
                .spec_version(version)
                .server("http://localhost:3000")
                .license("MIT")
                .tag("Orders", "Orders and what happens to them")
                .security_scheme("bearer", SecurityScheme::bearer_jwt())
                .security_scheme(
                    "signature",
                    SecurityScheme::ApiKey {
                        name: "x-shop-signature".to_string(),
                        location: ParameterLocation::Header,
                    },
                )
                .security_scheme_description(
                    "signature",
                    "The hex HMAC-SHA256 of `{x-shop-timestamp}.{x-shop-event}.{raw body}`, made with your webhook secret. Refuse a request that is more than five minutes old.",
                ),
        )
        .tag("Orders")
        .post("/orders", create_order)
        .detail(&Detail::new().security("bearer"))
        .webhook::<OrderPaid>("order.paid", signed("An order was paid"))
        .webhook::<OrderShipped>("order.shipped", signed("An order left the warehouse"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let version = std::env::var("OPENAPI_VERSION").unwrap_or_else(|_| "3.2".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let app = app(version.parse()?).try_finish(())?;
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    eprintln!("docs at http://localhost:{port}/openapi");
    axum::serve(listener, app).await?;
    Ok(())
}
