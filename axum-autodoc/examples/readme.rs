use axum::extract::{FromRef, FromRequestParts, Path};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_autodoc::openapi::ParameterLocation;
use axum_autodoc::{
    api, ApiRouter, Auth, Body, Created, Detail, DocContext, DocError, DocInput, JwtKeys,
    NoContent, OpenApi, Provider, Query, ScalarRenderer, SecurityScheme,
};
use garde::Validate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::future::{ready, Future};

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
    nickname: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[garde(length(min = 1, max = 50))]
    name: String,
    #[garde(email)]
    email: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[garde(length(min = 1))]
    tag: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[derive(Serialize, JsonSchema)]
struct ErrorResponse {
    message: String,
}

#[derive(Clone)]
struct AppState {
    jwt: JwtKeys,
    api_key: ExpectedApiKey,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}

impl FromRef<AppState> for ExpectedApiKey {
    fn from_ref(state: &AppState) -> Self {
        state.api_key.clone()
    }
}

enum FindUserError {
    NotFound(u32),
}

impl IntoResponse for FindUserError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound(id) => {
                let body = ErrorResponse {
                    message: format!("user {id} not found"),
                };
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }
        }
    }
}

impl DocError for FindUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "user not found")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}

struct TenantId(String);

impl<S: Send + Sync> FromRequestParts<S> for TenantId {
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let tenant = parts
            .headers
            .get("x-tenant")
            .and_then(|value| value.to_str().ok())
            .map(|value| Self(value.to_string()))
            .ok_or(StatusCode::FORBIDDEN);
        ready(tenant)
    }
}

impl DocInput for TenantId {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(403, "tenant is missing or suspended");
    }
}

struct ApiKey;

#[derive(Clone)]
struct ExpectedApiKey(String);

fn same_bytes(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        difference |= usize::from(a ^ b);
    }
    difference == 0
}

impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync,
    ExpectedApiKey: FromRef<S>,
{
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let expected = ExpectedApiKey::from_ref(state);
        let key = parts
            .headers
            .get("x-api-key")
            .filter(|value| same_bytes(value.as_bytes(), expected.0.as_bytes()))
            .map(|_| Self)
            .ok_or(StatusCode::UNAUTHORIZED);
        ready(key)
    }
}

impl DocInput for ApiKey {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme(
            "apiKeyAuth",
            SecurityScheme::ApiKey {
                name: "x-api-key".to_string(),
                location: ParameterLocation::Header,
            },
        );
        cx.response(401, "missing or wrong API key");
    }
}

trait SearchEngine {
    fn hits(tags: &[String]) -> Vec<String>;
}

struct InMemory;

impl SearchEngine for InMemory {
    fn hits(tags: &[String]) -> Vec<String> {
        tags.to_vec()
    }
}

#[api(tag = "Users", summary = "List users", description = "Newest first")]
async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}

#[api(summary = "Find a user")]
async fn find_user(Path(id): Path<u32>) -> Result<Json<User>, FindUserError> {
    match id {
        0 => Err(FindUserError::NotFound(id)),
        id => Ok(Json(User {
            id,
            name: "Ann".to_string(),
            nickname: None,
        })),
    }
}

#[api(summary = "Create a user")]
async fn create_user(Auth(_claims): Auth<Claims>, Body(body): Body<NewUser>) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
        nickname: Some(body.email),
    })
}

#[api(summary = "Who am I", description = "Works with or without a token")]
async fn me(auth: Option<Auth<Claims>>) -> Json<Option<String>> {
    Json(auth.map(|Auth(claims)| claims.sub))
}

#[api(response(429, "Too many requests"))]
async fn search<E: SearchEngine>(Query(query): Query<Search>) -> Json<Vec<String>> {
    Json(E::hits(&query.tag))
}

#[api(tags(Users, Admin), operation_id = "purgeUsers", deprecated)]
async fn purge() -> NoContent {
    NoContent
}

#[api(response(200, "The service banner"))]
async fn banner() -> Response {
    (StatusCode::OK, "user-api").into_response()
}

async fn keyed(_key: ApiKey) -> &'static str {
    "ok"
}

async fn tenant(TenantId(id): TenantId) -> String {
    id
}

#[api(hide)]
async fn health() -> &'static str {
    "ok"
}

fn openapi() -> OpenApi {
    OpenApi::new()
        .title("User API")
        .version("1.2.0")
        .description("Everything about users")
        .license("MIT")
        .server("https://api.example.com")
        .tag("Users", "User management")
        .path("/openapi")
        .spec_path("/openapi/json")
        .provider(Provider::Scalar(
            ScalarRenderer::default().version("1.79.0"),
        ))
        .exclude_paths(["/internal/*"])
        .exclude_methods(["OPTIONS"])
        .exclude_tags(["Internal"])
        .terms_of_service("https://example.com/terms")
        .contact(
            "API team",
            Some("https://example.com"),
            Some("api@example.com"),
        )
        .external_docs("https://docs.example.com", Some("Guides"))
        .extension("logo", serde_json::json!({ "url": "/logo.svg" }))
        .export_ts("web/api.ts")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        jwt: JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
            validation.set_audience(&["user-api"]);
            validation.set_issuer(&["https://auth.example.com"]);
        }),
        api_key: ExpectedApiKey(
            std::env::var("API_KEY").map_err(|_| "set API_KEY to the key clients must send")?,
        ),
    };

    let app = ApiRouter::new()
        .openapi(openapi())
        .get("/health", health)
        .get("/me", me)
        .get("/search", search::<InMemory>)
        .get("/banner", banner)
        .get("/keyed", keyed)
        .get("/tenant", tenant)
        .detail(&Detail::new().summary("Echo the tenant").tag("Tenants"))
        .group("/users", |users| {
            users
                .tag("Users")
                .get("/", list_users)
                .post("/", create_user)
                .get("/{id}", find_user)
        })
        .group("/admin", |admin| {
            admin
                .guard(Detail::new().tag("Admin"))
                .delete("/users", purge)
        })
        .try_finish(state)?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
