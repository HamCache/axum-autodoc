// Run: `cargo run -p axum-autodoc --example inputs --features extra,multipart`, then open http://127.0.0.1:3008/openapi
use axum::Json;
use axum::extract::multipart::Multipart;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{ConnectInfo, MatchedPath, NestedPath, OriginalUri, Path, RawPathParams};
use axum::extract::{RawForm, RawQuery};
use axum::http::Version;
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, OpenApi, api};
use axum_extra::either::Either;
use axum_extra::extract as extra;
#[allow(deprecated)]
use axum_extra::extract::Host;
use axum_extra::extract::{OptionalQuery, WithRejection};
use axum_extra::json_lines::JsonLines;
use schemars::JsonSchema;
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Deserialize, JsonSchema)]
struct NewUser {
    name: String,
}

#[derive(Deserialize, JsonSchema)]
struct Filter {
    role: Option<String>,
    tags: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Login {
    email: String,
}

struct ApiRejection(JsonRejection);

impl From<JsonRejection> for ApiRejection {
    fn from(rejection: JsonRejection) -> Self {
        Self(rejection)
    }
}

impl IntoResponse for ApiRejection {
    fn into_response(self) -> Response {
        self.0.into_response()
    }
}

#[api(tag = "Raw bodies", summary = "A form with no schema")]
async fn raw_form(RawForm(form): RawForm) -> String {
    format!("{} bytes", form.len())
}

#[api(tag = "Raw bodies", summary = "A multipart body")]
async fn multipart(mut parts: Multipart) -> &'static str {
    while let Ok(Some(_field)) = parts.next_field().await {}
    "read"
}

#[api(tag = "Raw bodies", summary = "A stream of JSON lines")]
async fn import(_lines: JsonLines<NewUser>) -> &'static str {
    "imported"
}

#[api(tag = "Path and query", summary = "Every path parameter, untyped")]
async fn raw_path(params: RawPathParams) -> String {
    params
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[api(tag = "Path and query", summary = "The query string as it came")]
async fn raw_query(RawQuery(query): RawQuery) -> String {
    query.unwrap_or_default()
}

#[api(tag = "Path and query", summary = "axum-extra's Query, with arrays")]
async fn extra_query(extra::Query(filter): extra::Query<Filter>) -> String {
    format!("{:?} with {} tags", filter.role, filter.tags.len())
}

#[api(tag = "Path and query", summary = "A query that may be absent")]
async fn optional_query(OptionalQuery(filter): OptionalQuery<Filter>) -> String {
    format!("{}", filter.is_some())
}

#[api(tag = "Path and query", summary = "axum-extra's Form, with arrays")]
async fn extra_form(extra::Form(filter): extra::Form<Filter>) -> String {
    format!("{} tags", filter.tags.len())
}

#[api(tag = "Rejections", summary = "An input that may be missing")]
async fn optional_body(body: Option<Json<NewUser>>) -> String {
    body.map_or_else(|| "none".to_string(), |Json(user)| user.name)
}

#[api(tag = "Rejections", summary = "A rejection the handler sees")]
async fn seen_rejection(id: Result<Path<u32>, PathRejection>) -> String {
    id.map_or_else(|rejection| rejection.to_string(), |Path(id)| id.to_string())
}

#[api(tag = "Rejections", summary = "A rejection of your own")]
async fn own_rejection(
    WithRejection(Json(user), _): WithRejection<Json<NewUser>, ApiRejection>,
) -> String {
    user.name
}

#[api(tag = "Rejections", summary = "One of two queries")]
async fn either_input(input: Either<extra::Query<Filter>, extra::Query<Login>>) -> String {
    match input {
        Either::E1(extra::Query(filter)) => format!("{} tags", filter.tags.len()),
        Either::E2(extra::Query(login)) => login.email,
    }
}

#[api(tag = "The request", summary = "The host the caller used")]
#[allow(deprecated)]
async fn host(Host(host): Host) -> String {
    host
}

#[api(tag = "The request", summary = "Where the request came from")]
async fn peer(ConnectInfo(address): ConnectInfo<SocketAddr>) -> String {
    address.to_string()
}

#[api(tag = "The request", summary = "The HTTP version")]
async fn version(version: Version) -> String {
    format!("{version:?}")
}

#[api(tag = "The request", summary = "The matched route")]
async fn matched(path: MatchedPath, original: OriginalUri) -> String {
    format!("{} for {}", path.as_str(), original.0)
}

#[api(tag = "The request", summary = "The prefix of a nested router")]
async fn nested(prefix: NestedPath) -> String {
    prefix.as_str().to_string()
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let inner = ApiRouter::new().get("/prefix", nested);
    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Inputs").version("1.0.0"))
        .post("/raw-bodies/form", raw_form)
        .post("/raw-bodies/multipart", multipart)
        .post("/raw-bodies/lines", import)
        .get("/path-and-query/{org}/{repo}", raw_path)
        .get("/path-and-query/raw-query", raw_query)
        .get("/path-and-query/extra-query", extra_query)
        .get("/path-and-query/optional-query", optional_query)
        .post("/path-and-query/extra-form", extra_form)
        .post("/rejections/optional", optional_body)
        .get("/rejections/seen/{id}", seen_rejection)
        .post("/rejections/own", own_rejection)
        .post("/rejections/either", either_input)
        .get("/request/host", host)
        .get("/request/peer", peer)
        .get("/request/version", version)
        .get("/request/matched", matched)
        .nest("/request/nested", inner)
        .try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3008").await?;
    println!("docs page: http://127.0.0.1:3008/openapi");
    println!("document: http://127.0.0.1:3008/openapi/json");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
