// Run: `API_KEY=dev cargo run -p axum-autodoc --example readme --features garde,jwt`, then open http://127.0.0.1:3001/openapi
use axum::Json;
use axum::extract::{FromRef, FromRequestParts, Path};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, NoContent, Response};
use axum_autodoc::error::AuthenticateError;
use axum_autodoc::openapi::ParameterLocation;
use axum_autodoc::routing;
use axum_autodoc::{
    ApiRouter, Auth, Body, Created, Detail, DocContext, DocError, DocInput, DocsPage, DocsRenderer,
    JwtKeys, OpenApi, Provider, Query, ScalarRenderer, SecurityScheme, api, api_impl,
};
use garde::Validate;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use std::future::{Future, ready};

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
pub(crate) struct Claims {
    sub: String,
    exp: u64,
}

#[derive(Serialize, JsonSchema)]
struct ErrorResponse {
    message: String,
}

#[derive(Clone)]
pub(crate) struct AppState {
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

#[derive(Serialize, JsonSchema)]
pub(crate) struct Profile {
    id: String,
    display_name: String,
}

#[derive(DocError)]
#[doc_error(body = ErrorResponse)]
#[allow(dead_code)]
pub(crate) enum ProfileError {
    /// Missing or expired access token
    #[doc_error(status = 401)]
    Unauthorized,
    /// Profile not found
    #[doc_error(status = 404)]
    NotFound,
    /// Profile store unavailable
    #[doc_error(status = 500)]
    StoreUnavailable,
}

impl IntoResponse for ProfileError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Missing or expired access token"),
            Self::NotFound => (StatusCode::NOT_FOUND, "Profile not found"),
            Self::StoreUnavailable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Profile store unavailable",
            ),
        };
        let body = ErrorResponse {
            message: message.to_string(),
        };
        (status, Json(body)).into_response()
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

#[api(summary = "Read your profile")]
pub(crate) async fn profile(
    auth: Result<Auth<Claims>, AuthenticateError>,
) -> Result<Json<Profile>, ProfileError> {
    let Auth(claims) = auth.map_err(|_| ProfileError::Unauthorized)?;
    match claims.sub.as_str() {
        "" => Err(ProfileError::NotFound),
        sub => Ok(Json(Profile {
            id: sub.to_string(),
            display_name: "Ann".to_string(),
        })),
    }
}

#[api(
    summary = "Read your profile settings",
    response(
        401,
        "Missing or expired access token",
        body = Json<ErrorResponse>
    ),
    response(500, "Profile store unavailable", body = Json<ErrorResponse>)
)]
pub(crate) async fn profile_settings(Auth(claims): Auth<Claims>) -> Json<Vec<String>> {
    Json(vec![claims.sub])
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

#[api(summary = "Who am I, with a key")]
async fn me_keyed(auth: Option<Auth<Claims>>) -> Json<Option<String>> {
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

#[allow(
    dead_code,
    clippy::unused_async,
    clippy::unused_async_trait_impl,
    clippy::wildcard_imports
)]
mod composition {
    use super::*;

    fn users_v1() -> ApiRouter<AppState> {
        ApiRouter::new()
            .tag("Users")
            .get("/", list_users)
            .get("/{id}", find_user)
    }

    async fn status() -> &'static str {
        "up"
    }

    fn status_routes() -> ApiRouter<AppState> {
        ApiRouter::new().get("/status", status)
    }

    fn composed() -> ApiRouter<AppState> {
        ApiRouter::new()
            .schema_settings(|settings: &mut SchemaSettings| {
                settings.untagged_enum_variant_titles = true;
            })
            .openapi(openapi())
            .model::<Profile>()
            .route("/people", routing::get(list_users).post(create_user))
            .nest("/v1/users", users_v1())
            .merge(status_routes())
    }
}

#[allow(
    dead_code,
    clippy::unused_async,
    clippy::unused_async_trait_impl,
    clippy::wildcard_imports
)]
mod responses {
    use super::*;

    #[api(
        summary = "Invite a user",
        example(
            "ann",
            "{\"name\": \"Ann\", \"email\": \"ann@example.com\"}"
        ),
        response(
            201,
            "The invited user",
            body = Json<User>,
            header("location", String, "Where the user can be read"),
            example(
                "ann",
                "{\"id\": 1, \"name\": \"Ann\", \"nickname\": null}"
            )
        ),
        response(409, "The email is already invited", body = Json<ErrorResponse>)
    )]
    async fn invite(Body(body): Body<NewUser>) -> impl IntoResponse {
        let user = User {
            id: 1,
            name: body.name,
            nickname: None,
        };
        (StatusCode::CREATED, [("location", "/users/1")], Json(user))
    }

    fn rate_limit_detail() -> Detail {
        Detail::new()
            .response_with::<Json<ErrorResponse>>(429, "Too many requests")
            .response_header::<u32>(429, "retry-after", "Seconds until the limit resets")
            .response_summary(429, "Rate limited")
            .request_example(
                "ann",
                serde_json::json!({ "name": "Ann", "email": "ann@example.com" }),
            )
            .response_example(
                429,
                "busy",
                serde_json::json!({ "message": "Try again in a minute" }),
            )
            .security_scopes("oauth", ["users:write"])
    }

    struct Accounts;

    #[api_impl]
    impl Accounts {
        /// List the accounts
        #[api(tag = "Accounts", response(200, "All accounts"))]
        async fn list() -> Json<Vec<User>> {
            Json(Vec::new())
        }
    }

    fn accounts() -> ApiRouter<AppState> {
        ApiRouter::new().get("/accounts", Accounts::list)
    }
}

#[allow(dead_code, clippy::wildcard_imports)]
mod hooks {
    use super::*;

    struct Redoc;

    impl DocsRenderer for Redoc {
        fn render(&self, page: &DocsPage) -> String {
            format!("<redoc spec-url=\"{}\"></redoc>", page.spec_href)
        }
    }

    fn openapi_hooks() -> OpenApi {
        OpenApi::new()
            .security_scheme(
                "bearer",
                SecurityScheme::Http {
                    scheme: "bearer".to_string(),
                    bearer_format: Some("JWT".to_string()),
                },
            )
            .security_scheme_description("bearer", "A signed access token")
            .transform(|document| document["x-audience"] = serde_json::json!("public"))
            .export_spec("web/openapi.json")
            .export_in_release(false)
            .provider(Provider::custom(Redoc))
    }

    fn protect_docs<S: Clone + Send + Sync + 'static>(router: ApiRouter<S>) -> ApiRouter<S> {
        router.map_docs(|docs| docs.layer(axum::middleware::from_fn(require_key)))
    }

    async fn require_key(
        request: axum::extract::Request,
        next: axum::middleware::Next,
    ) -> Response {
        if request.headers().contains_key("x-api-key") {
            next.run(request).await
        } else {
            StatusCode::UNAUTHORIZED.into_response()
        }
    }

    fn oauth() -> OpenApi {
        use axum_autodoc::openapi::{OAuthFlow, OAuthFlows};

        let flow = OAuthFlow {
            authorization_url: Some("https://auth.example.com/authorize".to_string()),
            token_url: Some("https://auth.example.com/token".to_string()),
            scopes: [(
                "users:write".to_string(),
                "Create and edit users".to_string(),
            )]
            .into(),
            ..OAuthFlow::default()
        };
        OpenApi::new().security_scheme(
            "oauth",
            SecurityScheme::OAuth2 {
                flows: OAuthFlows {
                    authorization_code: Some(flow),
                    ..OAuthFlows::default()
                },
                description: None,
                deprecated: false,
                oauth2_metadata_url: None,
            },
        )
    }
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

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let state = AppState {
        jwt: JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
            validation.set_audience(&["user-api"]);
            validation.set_issuer(&["https://auth.example.com"]);
        }),
        api_key: ExpectedApiKey(
            std::env::var("API_KEY").map_err(|_| "set API_KEY to the key clients must send")?,
        ),
    };

    Ok(ApiRouter::new()
        .openapi(openapi())
        .get("/health", health)
        .get("/me", me)
        .get("/me/keyed", me_keyed)
        .detail(&Detail::new().security("apiKeyAuth"))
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
        .get("/profile", profile)
        .get("/profile/settings", profile_settings)
        .try_finish(state)?)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
