use axum::Json;
use axum::body::{Body as HttpBody, to_bytes};
use axum::extract::{FromRequestParts, Path, Request};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, NoContent, Response};
use axum_autodoc::error::{AuthenticateError, FinishError, MalformedRequest, SocketError};
use axum_autodoc::openapi::{Json as Schema, Operation, Parameter, ParameterLocation};
use axum_autodoc::routing::{self, ApiMethodRouter, MethodFilter};
use axum_autodoc::{
    ApiRouter, Auth, Body, Cookies, Created, Detail, DocContext, DocError, DocInput, DocOutput,
    DocsPage, DocsRenderer, Documented, EventStream, File, Headers, JwtKeys, Method, OpenApi,
    OpenApiVersion, Params, Provider, Query, RequestRejection, ScalarRenderer, SecurityScheme,
    Socket, SocketConnection, SocketUpgrade, Status, SwaggerRenderer, Upload, api, api_impl,
};
use axum_extra::either::Either;
use axum_extra::routing::TypedPath;
use futures_util::stream;
use garde::Validate;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use tower::{ServiceExt, service_fn};

#[derive(Serialize, JsonSchema)]
struct Item {
    id: u32,
    name: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct NewItem {
    #[garde(length(min = 1))]
    name: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct ItemQuery {
    #[garde(range(min = 1))]
    page: Option<u32>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct ItemPath {
    #[garde(skip)]
    id: u32,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Client {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 3))]
    request_id: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Session {
    #[garde(length(min = 2))]
    sid: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Avatar {
    #[garde(skip)]
    image: File,
}

#[derive(Serialize, JsonSchema)]
struct ErrorBody {
    message: String,
}

#[derive(Serialize, JsonSchema)]
struct Event {
    id: u32,
}

#[derive(Deserialize, JsonSchema)]
struct ChatIn {
    text: String,
}

#[derive(Serialize, JsonSchema)]
struct ChatOut {
    text: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[derive(DocError)]
#[doc_error(body = ErrorBody)]
#[allow(dead_code)]
enum ItemError {
    /// Item not found
    #[doc_error(status = 404)]
    NotFound,
    /// Store unavailable
    #[doc_error(status = 503)]
    Unavailable,
}

impl IntoResponse for ItemError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not found"),
            Self::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
        };
        let body = ErrorBody {
            message: message.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

struct SlowDown;

impl DocOutput for SlowDown {
    fn describe(cx: &mut DocContext<'_>) {
        cx.json_response::<ErrorBody>(429, "slow down");
        cx.response(503, "try later");
        cx.content_response::<ErrorBody>(500, "application/problem+json");
        cx.error_responses::<ErrorBody>(&[(502, "bad gateway")]);
    }
}

struct ApiKey;

const API_KEY: &str = "surface-key";

fn same_bytes(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        difference |= usize::from(a ^ b);
    }
    difference == 0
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

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for ApiKey {
    type Rejection = StatusCode;

    #[allow(clippy::unused_async_trait_impl)]
    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .headers
            .get("x-api-key")
            .filter(|value| same_bytes(value.as_bytes(), API_KEY.as_bytes()))
            .map(|_| Self)
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

struct Tenant;

impl DocInput for Tenant {
    fn describe(cx: &mut DocContext<'_>) {
        let _method = cx.method();
        let _params = cx.path_params();
        cx.security_scheme(
            "tenantKey",
            SecurityScheme::ApiKey {
                name: "x-tenant".to_string(),
                location: ParameterLocation::Header,
            },
        );
        cx.require_security("tenantKey");
        cx.input_schema::<NewItem>();
        cx.output_schema::<Item>();
        cx.inline_input_schema::<ItemQuery>();
        cx.body::<NewItem>("application/json");
        cx.path_params_from::<ItemPath>();
        cx.query_params_from::<ItemQuery>();
    }
}

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for Tenant {
    type Rejection = StatusCode;

    #[allow(clippy::unused_async_trait_impl)]
    async fn from_request_parts(
        _parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self)
    }
}

#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/typed/{id}")]
struct TypedItem {
    id: u32,
}

struct Items;

#[api_impl]
impl Items {
    /// Method on an impl block
    #[api(tag = "Items", summary = "List", response(200, "All items"))]
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    async fn list() -> Json<Vec<Item>> {
        Json(Vec::new())
    }
}

#[api(
    tag = "Items",
    summary = "Find",
    description = "One item",
    operation_id = "findItem",
    example("{\"name\": \"a\"}"),
    response(
        200,
        "the item",
        body = Json<Item>,
        header("x-rate-limit", u32),
        example("a", "{\"id\": 1, \"name\": \"a\"}")
    ),
    response(429, "slow down", body = Json<ErrorBody>)
)]
async fn find(Path(id): Path<u32>) -> Result<Json<Item>, ItemError> {
    match id {
        0 => Err(ItemError::NotFound),
        id => Ok(Json(Item {
            id,
            name: "a".to_string(),
        })),
    }
}

#[api(deprecated, tags(Items, Admin))]
async fn purge() -> NoContent {
    NoContent
}

#[api(hide)]
async fn health() -> &'static str {
    "ok"
}

async fn create(_tenant: Tenant, Body(body): Body<NewItem>) -> Created<Item> {
    Created(Item {
        id: 1,
        name: body.name,
    })
}

async fn search(Query(_query): Query<ItemQuery>) -> Json<Vec<Item>> {
    Json(Vec::new())
}

async fn by_path(Params(path): Params<ItemPath>) -> Status<202, Json<u32>> {
    Status(Json(path.id))
}

async fn client(Headers(h): Headers<Client>) -> String {
    h.request_id
}

async fn session(Cookies(c): Cookies<Session>) -> String {
    c.sid
}

async fn whoami(auth: Result<Auth<Claims>, AuthenticateError>) -> Json<Option<String>> {
    Json(auth.ok().map(|Auth(claims)| claims.sub))
}

async fn either_auth(_auth: Either<Auth<Claims>, ApiKey>) -> &'static str {
    "ok"
}

async fn upload(Upload(form): Upload<Avatar>) -> Json<usize> {
    Json(form.image.bytes.len())
}

async fn wrapped() -> Documented<&'static str, SlowDown> {
    Documented::new("hello")
}

async fn events() -> EventStream<Event> {
    EventStream::new(stream::iter([Event { id: 1 }]))
}

async fn chat(socket: Socket<ChatIn, ChatOut>) -> SocketUpgrade {
    socket.on_upgrade(converse)
}

async fn converse(mut connection: SocketConnection<ChatIn, ChatOut>) {
    while let Some(message) = connection.recv().await {
        match message {
            Ok(message) => {
                let reply = ChatOut { text: message.text };
                if connection.send(&reply).await.is_err() {
                    break;
                }
            }
            Err(SocketError::Decode(_)) => {}
            Err(_) => break,
        }
    }
}

async fn show_typed(TypedItem { id }: TypedItem) -> String {
    format!("typed {id}")
}

async fn plain() -> &'static str {
    "plain"
}

async fn passthrough(request: Request, next: Next) -> Response {
    next.run(request).await
}

async fn fallback() -> StatusCode {
    StatusCode::NOT_FOUND
}

struct Redoc;

impl DocsRenderer for Redoc {
    fn render(&self, page: &DocsPage) -> String {
        format!("<redoc spec-url=\"{}\"></redoc>", page.spec_href)
    }
}

struct Branded(ScalarRenderer);

impl DocsRenderer for Branded {
    fn render(&self, page: &DocsPage) -> String {
        format!("<!-- brand -->{}", self.0.render(page))
    }
}

fn openapi() -> OpenApi {
    OpenApi::new()
        .enabled(true)
        .title("Surface")
        .version("0.3.0")
        .description("Every public builder")
        .spec_version(OpenApiVersion::V3_1)
        .license("MIT")
        .license_url("MIT", "https://opensource.org/license/mit")
        .terms_of_service("https://example.com/terms")
        .contact(
            "Team",
            Some("https://example.com"),
            Some("team@example.com"),
        )
        .external_docs("https://docs.example.com", Some("Guides"))
        .extension("logo", serde_json::json!({ "url": "/logo.svg" }))
        .embed_spec(true)
        .server("https://api.example.com")
        .tag("Items", "Item management")
        .security_scheme(
            "bearer",
            SecurityScheme::Http {
                scheme: "bearer".to_string(),
                bearer_format: Some("JWT".to_string()),
            },
        )
        .security_scheme_description("bearer", "A signed token")
        .exclude_paths(["/internal/*"])
        .exclude_methods(["OPTIONS"])
        .exclude_tags(["Internal"])
        .path("/openapi")
        .spec_path("/openapi/json")
        .client_path(Some("/client.ts"))
        .export_ts("target/api_surface/api.ts")
        .export_spec("target/api_surface/openapi.json")
        .export_in_release(false)
        .transform(|spec| spec["x-surface"] = serde_json::json!(true))
        .provider(Provider::Scalar(
            ScalarRenderer::default()
                .version("1.79.0")
                .cdn("https://cdn.example.com/scalar.js")
                .config("theme", "purple"),
        ))
}

fn providers() -> Vec<Provider> {
    vec![
        Provider::scalar(),
        Provider::swagger_ui(),
        Provider::SwaggerUi(
            SwaggerRenderer::default()
                .version("5.0.0")
                .cdn("https://cdn.example.com/swagger.js")
                .option("deepLinking", true)
                .theme("light.css")
                .dark_theme("dark.css"),
        ),
        Provider::custom(Redoc),
        Provider::custom(Branded(ScalarRenderer::default())),
        Provider::custom(SwaggerRenderer::default()),
        Provider::None,
    ]
}

fn detail() -> Detail {
    Detail::new()
        .summary("Summary")
        .description("Description")
        .tag("Items")
        .operation_id("surfaceOperation")
        .deprecated()
        .security("bearer")
        .security_scopes("bearer", ["read", "write"])
        .response(418, "teapot")
        .response_with::<Json<ErrorBody>>(409, "conflict")
        .response_summary(409, "Conflict")
        .response_header::<u32>(409, "x-retry-after", "seconds")
        .request_example("sample", serde_json::json!({ "name": "a" }))
        .response_example(409, "sample", serde_json::json!({ "message": "taken" }))
}

fn methods() -> ApiMethodRouter<JwtKeys> {
    routing::post(plain)
        .put(plain)
        .patch(plain)
        .delete(plain)
        .head(plain)
        .options(plain)
        .trace(plain)
        .connect(plain)
        .on(MethodFilter::GET, plain)
        .layer(from_fn(passthrough))
        .route_layer(from_fn(passthrough))
        .fallback(fallback)
}

fn service_methods() -> ApiMethodRouter<JwtKeys> {
    let service = service_fn(|_: Request| async { Ok::<_, Infallible>("svc") });
    ApiMethodRouter::new()
        .post_service(service)
        .put_service(service)
        .patch_service(service)
        .delete_service(service)
        .head_service(service)
        .options_service(service)
        .trace_service(service)
        .connect_service(service)
        .on_service(MethodFilter::GET, service)
        .fallback_service(service)
}

fn top_level() -> Vec<ApiMethodRouter<JwtKeys>> {
    vec![
        routing::get(plain),
        routing::post(plain),
        routing::put(plain),
        routing::patch(plain),
        routing::delete(plain),
        routing::head(plain),
        routing::options(plain),
        routing::trace(plain),
        routing::connect(plain),
        routing::any(plain),
        routing::on(MethodFilter::POST, plain),
    ]
}

fn top_level_services() -> Vec<ApiMethodRouter<JwtKeys>> {
    let service = service_fn(|_: Request| async { Ok::<_, Infallible>("svc") });
    vec![
        routing::get_service(service),
        routing::post_service(service),
        routing::put_service(service),
        routing::patch_service(service),
        routing::delete_service(service),
        routing::head_service(service),
        routing::options_service(service),
        routing::trace_service(service),
        routing::connect_service(service),
        routing::any_service(service),
        routing::on_service(MethodFilter::POST, service),
    ]
}

fn text_schema() -> Schema {
    Schema::object([("type", Schema::string("string"))])
}

struct Page(u32);

impl<S: Send + Sync> FromRequestParts<S> for Page {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Response> {
        let page = parts
            .uri
            .query()
            .and_then(|query| query.strip_prefix("page="));
        page.and_then(|page| page.parse().ok())
            .map(Self)
            .ok_or_else(|| MalformedRequest("page is not a number".to_string()).into_response())
    }
}

impl DocInput for Page {
    fn describe(cx: &mut DocContext<'_>) {
        let mut page = Parameter::query("page", text_schema(), true);
        page.description = Some("The page to read".to_string());
        let operation: &mut Operation = cx.operation();
        operation.add_parameter(page);
        operation.add_parameter(Parameter::header("x-page-size", text_schema(), false));
        operation.add_parameter(Parameter::cookie("page_size", text_schema(), false));
        operation.add_tag("Pages");
        RequestRejection::document(cx, 400);
    }
}

async fn page(Page(page): Page) -> String {
    format!("page {page}")
}

fn check_methods() {
    for method in Method::ALL {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
    assert_eq!(Method::parse("fetch"), None);
    assert_eq!(
        Parameter::path("id", text_schema()).location,
        ParameterLocation::Path
    );
}

async fn print_docs_routes(app: &axum::Router) -> Result<(), Box<dyn std::error::Error>> {
    for path in ["/openapi", "/openapi/json", "/client.ts"] {
        let request = Request::get(path).body(HttpBody::empty())?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        println!("GET {path} {:#?}", response.headers());
        let body = to_bytes(response.into_body(), usize::MAX).await?;
        println!("{}", String::from_utf8(body.to_vec())?);
    }
    Ok(())
}

async fn check_test_client() {
    let client = ApiRouter::new().get("/page", page).test_client(());
    let found = client
        .request(axum::http::Method::GET, "/page?page=2")
        .send()
        .await;
    assert_eq!(
        (found.status(), found.text().as_str()),
        (StatusCode::OK, "page 2")
    );
    let refused = client.get("/page").send().await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    println!("{}", refused.text());
}

fn inner() -> ApiRouter<JwtKeys> {
    ApiRouter::new().get("/inner", plain)
}

fn router() -> ApiRouter<JwtKeys> {
    let mut app = ApiRouter::new()
        .schema_settings(|settings: &mut SchemaSettings| settings.inline_subschemas = false)
        .openapi(openapi())
        .model::<Event>()
        .map_docs(|docs| docs.layer(from_fn(passthrough)))
        .get("/health", health)
        .get("/page", page)
        .post("/items", create)
        .detail(&detail())
        .get("/items", Items::list)
        .get("/items/{id}", find)
        .put("/put", plain)
        .patch("/patch", plain)
        .delete("/purge", purge)
        .head("/head", plain)
        .options("/options", plain)
        .trace("/trace", plain)
        .connect("/connect", plain)
        .route("/methods", methods())
        .route("/service-methods", service_methods())
        .get("/search", search)
        .get("/by-path/{id}", by_path)
        .get("/client", client)
        .get("/session", session)
        .get("/whoami", whoami)
        .get("/either-auth", either_auth)
        .post("/upload", upload)
        .get("/wrapped", wrapped)
        .get("/events", events)
        .get("/chat", chat)
        .typed_get(show_typed)
        .typed_post(show_typed)
        .typed_put(show_typed)
        .typed_patch(show_typed)
        .typed_delete(show_typed)
        .typed_head(show_typed)
        .typed_options(show_typed)
        .typed_trace(show_typed)
        .typed_connect(show_typed)
        .route_with_tsr("/tsr", routing::get(plain))
        .group("/group", |group| {
            group
                .tag("Group")
                .guard(Detail::new().security("bearer"))
                .get("/a", plain)
        })
        .nest("/nested", inner())
        .merge(inner())
        .route_service(
            "/svc",
            service_fn(|_: Request| async { Ok::<_, Infallible>("svc") }),
        )
        .nest_service(
            "/nsvc",
            service_fn(|_: Request| async { Ok::<_, Infallible>("svc") }),
        )
        .fallback(fallback)
        .method_not_allowed_fallback(fallback)
        .reset_fallback()
        .fallback_service(service_fn(|_: Request| async {
            Ok::<_, Infallible>("svc")
        }))
        .layer(from_fn(passthrough))
        .route_layer(from_fn(passthrough))
        .map_router(|router| router.route("/ping", axum::routing::get(plain)));

    for (index, route) in top_level()
        .into_iter()
        .chain(top_level_services())
        .enumerate()
    {
        app = app.route(&format!("/top/{index}"), route);
    }
    app
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = providers();
    let keys = JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
        validation.set_audience(&["surface"]);
    });

    {
        let document = router().document();
        let client = axum_autodoc::typescript_client(&document);
        assert!(client.contains("createClient"));
        println!("{}\n{client}", serde_json::to_string_pretty(&document)?);
    }

    let conflict = ApiRouter::new()
        .get("/openapi/json", health)
        .try_finish(())
        .err();
    assert!(matches!(conflict, Some(FinishError::RouteConflict { .. })));

    let app = router().try_finish(keys)?;
    for path in ["/health", "/items/1"] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(HttpBody::empty())?)
            .await?;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
    for (key, expected) in [
        (API_KEY, StatusCode::OK),
        ("wrong-key", StatusCode::UNAUTHORIZED),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::get("/either-auth")
                    .header("x-api-key", key)
                    .body(HttpBody::empty())?,
            )
            .await?;
        assert_eq!(response.status(), expected, "/either-auth with key {key}");
    }
    check_methods();
    check_test_client().await;
    print_docs_routes(&app).await
}
