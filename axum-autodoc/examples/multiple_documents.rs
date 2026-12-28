// Run: `STAFF_PASSWORD=dev cargo run -p axum-autodoc --example multiple_documents --features extra`, then open http://localhost:3011/openapi and http://localhost:3011/internal/openapi (user `staff`, password `dev`; the environment variable PORT sets the port)
use axum::Json;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::WWW_AUTHENTICATE;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum_autodoc::error::FinishError;
use axum_autodoc::{ApiRouter, OpenApi, api, api_key_matches};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Basic;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Product {
    id: u32,
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Margin {
    product_id: u32,
    percent: u32,
}

#[api(summary = "List the products")]
async fn list_products() -> Json<Vec<Product>> {
    Json(vec![Product {
        id: 1,
        name: "Tea".to_string(),
    }])
}

#[api(summary = "List the margins")]
async fn list_margins() -> Json<Vec<Margin>> {
    Json(vec![Margin {
        product_id: 1,
        percent: 40,
    }])
}

#[derive(Clone)]
struct StaffPassword(String);

async fn staff_only(
    State(password): State<StaffPassword>,
    login: Option<TypedHeader<Authorization<Basic>>>,
    request: Request,
    next: Next,
) -> Response {
    let is_staff = login.is_some_and(|TypedHeader(Authorization(login))| {
        login.username() == "staff" && api_key_matches(login.password(), &password.0)
    });
    if is_staff {
        next.run(request).await
    } else {
        let ask = [(WWW_AUTHENTICATE, "Basic realm=\"internal docs\"")];
        (StatusCode::UNAUTHORIZED, ask).into_response()
    }
}

fn app(password: StaffPassword) -> Result<axum::Router, FinishError> {
    ApiRouter::new()
        .openapi(OpenApi::new().title("Shop API").exclude_tags(["Internal"]))
        .add_openapi(
            OpenApi::new()
                .title("Shop API, internal")
                .path("/internal/openapi")
                .client_path(Some("/internal/client.ts")),
            |docs| docs.layer(from_fn_with_state(password, staff_only)),
        )
        .get("/products", list_products)
        .group("/margins", |margins| {
            margins.tag("Internal").get("/", list_margins)
        })
        .try_finish(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let password = std::env::var("STAFF_PASSWORD").map_err(|_| "set STAFF_PASSWORD")?;
    let port = std::env::var("PORT").unwrap_or_else(|_| "3011".to_string());
    let app = app(StaffPassword(password))?;
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    eprintln!("public docs at http://localhost:{port}/openapi");
    eprintln!("internal docs at http://localhost:{port}/internal/openapi");
    axum::serve(listener, app).await?;
    Ok(())
}
