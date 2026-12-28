use super::config::{Detail, OpenApi, Transform};
use super::context::{DocContext, describe_status};
use super::handler::DocHandler;
use super::routing::{ApiMethodRouter, MethodFilter, PendingEndpoint, on};
use crate::adapters::outbound::{Composition, FsArtifactWriter, JsonSpecSerializer, Schemas};
use crate::application::{ClientDisabled, DocumentService, ExportClientError, PublishService};
use crate::domain::{
    ClientRenderer, Document, Endpoint, EndpointMeta, Json, Method, Operation, RequestBody,
    RoutePath, SerializeError, SpecSerializer,
};
use axum::Router;
use axum::body::Bytes;
use axum::extract::Request;
use axum::handler::Handler;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{self, MethodRouter, Route};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use std::collections::HashSet;
use std::convert::Infallible;
use std::ops::Range;
use std::sync::Arc;
use thiserror::Error;
use tower_layer::Layer;
use tower_service::Service;

/// Why [`ApiRouter::try_finish`] could not finish the router; `finish` prints it and serves on.
///
/// ```
/// use axum_autodoc::ApiRouter;
/// use axum_autodoc::error::FinishError;
///
/// async fn my_spec() -> &'static str {
///     "{}"
/// }
///
/// let result = ApiRouter::new().get("/openapi/json", my_spec).try_finish(());
///
/// assert!(matches!(
///     result,
///     Err(FinishError::RouteConflict { path }) if path == "/openapi/json"
/// ));
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FinishError {
    /// The document could not be serialized.
    #[error(transparent)]
    Serialize(#[from] SerializeError),
    /// An export (`export_ts` or `export_spec`) failed.
    #[error(transparent)]
    Export(#[from] ExportClientError),
    /// A docs route's path (the docs page, the spec path or the client) is used by a route of
    /// yours, or by a document added before it with `add_openapi`. `finish` serves the other route
    /// and leaves the colliding docs route out.
    #[error("documentation route {path} is also used by another route")]
    RouteConflict {
        /// The docs route's path, the first one in conflict.
        path: String,
    },
    /// Two webhooks have the same name. `finish` documents the one added first.
    #[error("webhook {name} is declared more than once")]
    WebhookConflict {
        /// The name, the first one declared again.
        name: String,
    },
}

#[derive(Debug, Clone, Default)]
pub(super) struct Scope {
    pub(super) prefix: String,
    pub(super) meta: EndpointMeta,
    entries: Vec<ScopeEntry>,
}

#[derive(Debug, Clone)]
enum ScopeEntry {
    Tag(String),
    Guard(Detail),
}

impl Scope {
    fn resolve(&self, schemas: &mut Schemas) -> EndpointMeta {
        let mut meta = EndpointMeta::default();
        for entry in &self.entries {
            meta.merge(match entry {
                ScopeEntry::Tag(tag) => EndpointMeta {
                    tags: vec![tag.clone()],
                    ..EndpointMeta::default()
                },
                ScopeEntry::Guard(detail) => detail.clone().resolve(schemas),
            });
        }
        meta
    }

    fn tags(&self) -> EndpointMeta {
        let mut meta = EndpointMeta::default();
        for entry in &self.entries {
            if let ScopeEntry::Tag(tag) = entry {
                meta.merge(EndpointMeta {
                    tags: vec![tag.clone()],
                    ..EndpointMeta::default()
                });
            }
        }
        meta
    }

    fn guarded(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| matches!(entry, ScopeEntry::Guard(_)))
    }
}

struct DocsHook<S>(Box<dyn FnOnce(Router<S>) -> Router<S> + Send>);

impl<S> std::fmt::Debug for DocsHook<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocsHook(..)")
    }
}

#[derive(Debug)]
struct ExtraDocument<S> {
    openapi: OpenApi,
    hook: DocsHook<S>,
}

struct Published<S> {
    routes: Vec<(String, MethodRouter<S>)>,
    exports: Exports,
}

struct Exports {
    publish: PublishService,
    spec: String,
    client: Option<Result<String, ClientDisabled>>,
    export_ts: Option<String>,
    export_spec: Option<String>,
}

impl Exports {
    fn write(self) -> Result<(), FinishError> {
        let write = |text: &str, target: &str| {
            self.publish
                .export(text, target)
                .map_err(ExportClientError::from)
        };
        let client = match (&self.export_ts, &self.client) {
            (Some(target), Some(Ok(client))) => write(client, target),
            (Some(_), Some(Err(disabled))) => Err(disabled.clone().into()),
            _ => Ok(()),
        };
        let spec = self
            .export_spec
            .as_ref()
            .map_or(Ok(()), |target| write(&self.spec, target));
        client.and(spec).map_err(FinishError::from)
    }
}

struct TransformedSpec {
    inner: Arc<dyn SpecSerializer>,
    transforms: Vec<Transform>,
}

impl SpecSerializer for TransformedSpec {
    fn serialize(&self, document: &Document) -> Result<String, SerializeError> {
        let text = self.inner.serialize(document)?;
        let mut value: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| SerializeError(e.to_string()))?;
        for transform in &self.transforms {
            transform(&mut value);
        }
        serde_json::to_string_pretty(&value).map_err(|e| SerializeError(e.to_string()))
    }
}

#[derive(Debug)]
struct Part {
    schemas: Schemas,
    endpoints: Range<usize>,
    models: Vec<Json>,
}

#[derive(Debug, Clone, Copy)]
enum Placement {
    Under,
    Over,
}

impl Placement {
    fn apply(self, target: &mut EndpointMeta, meta: EndpointMeta) {
        match self {
            Self::Under => {
                let own = std::mem::replace(target, meta);
                target.merge(own);
            }
            Self::Over => target.merge(meta),
        }
    }
}

#[derive(Debug)]
struct Overlay {
    part: usize,
    endpoints: Vec<usize>,
    meta: EndpointMeta,
    placement: Placement,
}

impl Overlay {
    fn shifted(mut self, parts: usize, endpoints: usize) -> Self {
        self.part += parts;
        for index in &mut self.endpoints {
            *index += endpoints;
        }
        self
    }
}

#[derive(Debug)]
struct Absorbed {
    parts: Vec<Part>,
    endpoints: Vec<Endpoint>,
    overlays: Vec<Overlay>,
    served: Vec<Served>,
}

#[derive(Debug, Clone)]
pub(super) enum Served {
    Path(RoutePath),
    Subtree(RoutePath),
}

impl Served {
    fn under(self, prefix: &RoutePath) -> Self {
        match self {
            Self::Path(path) => Self::Path(RoutePath::nested(prefix.raw(), path.raw())),
            Self::Subtree(path) => Self::Subtree(RoutePath::nested(prefix.raw(), path.raw())),
        }
    }

    fn exact(&self) -> Option<String> {
        match self {
            Self::Path(path) => Some(path.raw().to_string()),
            Self::Subtree(_) => None,
        }
    }

    fn covers(&self, docs_path: &str) -> bool {
        match self {
            Self::Path(_) => false,
            Self::Subtree(prefix) => docs_path
                .strip_prefix(prefix.raw())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/')),
        }
    }
}

/// The router an API is built on: the shape of `axum::Router` plus `.openapi(..)`, groups and
/// route details. Every handler added through it is a documented route.
///
/// `finish(state)` turns it into the `axum::Router` you serve, with the docs routes added;
/// `document()` assembles the document without serving anything.
///
/// ```
/// use axum::Json;
/// use axum::extract::Path;
/// use axum_autodoc::{ApiRouter, OpenApi};
/// use schemars::JsonSchema;
/// use serde::Serialize;
///
/// #[derive(Serialize, JsonSchema)]
/// struct User {
///     id: u32,
///     name: String,
/// }
///
/// async fn find_user(Path(id): Path<u32>) -> Json<User> {
///     Json(User { id, name: "Ann".to_string() })
/// }
///
/// let api = ApiRouter::new()
///     .openapi(OpenApi::new().title("Users"))
///     .get("/users/{id}", find_user);
///
/// assert!(api.document().paths.contains_key("/users/{id}"));
///
/// let app: axum::Router = api.finish(());
/// ```
///
/// Routes can share a prefix in a [`group`](Self::group). A [`tag`](Self::tag) or a
/// [`guard`](Self::guard) inside it applies to every later route until the group ends, and a
/// [`detail`](Self::detail) applies to the routes the call before it added. Once a scheme is
/// registered, a route with no security requirement (no guard and no `Auth` input) reads
/// `security == Some(Vec::new())`, which the document writes as an empty requirement: the route
/// is explicitly public:
///
/// ```
/// use axum::Json;
/// use axum::extract::Path;
/// use axum::response::NoContent;
/// use axum_autodoc::{ApiRouter, Detail, Method, OpenApi, SecurityScheme};
///
/// async fn list_users() -> Json<Vec<String>> {
///     Json(Vec::new())
/// }
///
/// async fn delete_user(Path(_id): Path<u32>) -> NoContent {
///     NoContent
/// }
///
/// let document = ApiRouter::<()>::new()
///     .openapi(OpenApi::new().security_scheme("bearer", SecurityScheme::bearer_jwt()))
///     .group("/users", |users| {
///         users
///             .tag("Users")
///             .get("/", list_users)
///             .guard(Detail::new().security("bearer"))
///             .delete("/{id}", delete_user)
///             .detail(&Detail::new().summary("Delete a user"))
///     })
///     .document();
///
/// let list = &document.paths["/users"][&Method::Get];
/// let delete = &document.paths["/users/{id}"][&Method::Delete];
/// assert_eq!(list.tags, ["Users"]);
/// assert_eq!(list.security, Some(Vec::new()));
/// assert!(delete.security.is_some());
/// assert_eq!(delete.summary.as_deref(), Some("Delete a user"));
/// ```
///
/// Routers built apart join with [`nest`](Self::nest), under a prefix, or [`merge`](Self::merge),
/// beside this router's routes, and their routes are documented as one router's would be:
///
/// ```
/// use axum::Json;
/// use axum_autodoc::ApiRouter;
///
/// async fn list_users() -> Json<Vec<String>> {
///     Json(Vec::new())
/// }
///
/// async fn list_teams() -> Json<Vec<String>> {
///     Json(Vec::new())
/// }
///
/// let users = ApiRouter::new().get("/", list_users);
/// let teams = ApiRouter::new().get("/teams", list_teams);
///
/// let api = ApiRouter::<()>::new().nest("/users", users).merge(teams);
///
/// let document = api.document();
/// assert!(document.paths.contains_key("/users"));
/// assert!(document.paths.contains_key("/teams"));
/// ```
///
/// Services, fallbacks, layers and the routes added on the inner `axum::Router` are served but
/// left out of the document:
///
/// ```
/// use axum::Extension;
/// use axum::routing::get;
/// use axum_autodoc::ApiRouter;
///
/// async fn list_users() -> &'static str {
///     "[]"
/// }
///
/// async fn not_found() -> &'static str {
///     "no such page"
/// }
///
/// let assets = axum::Router::new().route("/app.js", get(|| async { "" }));
///
/// let api = ApiRouter::<()>::new()
///     .get("/users", list_users)
///     .route_service("/metrics", get(|| async { "up 1" }))
///     .nest_service("/assets", assets)
///     .map_router(|router| router.route("/ping", get(|| async { "pong" })))
///     .fallback(not_found)
///     .layer(Extension("users-api"));
///
/// assert_eq!(api.document().paths.len(), 1);
/// let app: axum::Router = api.finish(());
/// ```
#[derive(Debug)]
pub struct ApiRouter<S = ()> {
    pub(super) router: Router<S>,
    pub(super) schemas: Schemas,
    pub(super) endpoints: Vec<Endpoint>,
    models: Vec<Json>,
    parts: Vec<Part>,
    overlays: Vec<Overlay>,
    docs_hooks: Vec<DocsHook<S>>,
    pub(super) last: Vec<usize>,
    pub(super) served: Vec<Served>,
    openapi: OpenApi,
    extra_documents: Vec<ExtraDocument<S>>,
    pub(super) scope: Scope,
}

impl<S: Clone + Send + Sync + 'static> Default for ApiRouter<S> {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! method_fns {
    ($($name:ident => $method:literal),* $(,)?) => {
        $(
            #[doc = concat!("Adds a documented route that answers `", $method, "` requests at `path`.")]
            ///
            /// The handler's inputs, output and typed error become the operation; a handler whose
            /// types cannot describe themselves does not compile.
            #[must_use]
            #[track_caller]
            pub fn $name<H, T, D>(self, path: &str, handler: H) -> Self
            where
                H: Handler<T, S> + DocHandler<D>,
                T: 'static,
            {
                self.route(path, super::routing::$name(handler))
            }
        )*
    };
}

impl<S: Clone + Send + Sync + 'static> ApiRouter<S> {
    /// An empty router with the default [`OpenApi`] configuration.
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            schemas: Schemas::new(),
            endpoints: Vec::new(),
            models: Vec::new(),
            parts: Vec::new(),
            overlays: Vec::new(),
            docs_hooks: Vec::new(),
            last: Vec::new(),
            served: Vec::new(),
            openapi: OpenApi::default(),
            extra_documents: Vec::new(),
            scope: Scope::default(),
        }
    }

    /// Sets the `OpenApi` configuration: the document, the docs routes and the exports.
    #[must_use]
    pub fn openapi(mut self, openapi: OpenApi) -> Self {
        self.openapi = openapi;
        self
    }

    /// Serves one more document of the same routes, with its own paths, filters, page, client and
    /// exports, for example an internal reference beside the public one. `protect` receives a
    /// router holding only this document's routes, to put them behind a layer; return it as it is
    /// to add nothing.
    ///
    /// Give `openapi` a `path` and a `client_path` of its own: a path another document or route
    /// uses is a
    /// [`FinishError::RouteConflict`](crate::error::FinishError::RouteConflict). Hide routes from
    /// one document with `exclude_tags`, `exclude_paths` or `exclude_methods` on it; a route left
    /// out takes the schemas only it uses with it. A [`model`](Self::model) is in every document.
    ///
    /// [`map_docs`](Self::map_docs) wraps the routes of every document, after `protect`.
    /// [`document`](Self::document) returns the one from [`openapi`](Self::openapi). On a router
    /// passed to [`nest`](Self::nest) or [`merge`](Self::merge) it is ignored, as `openapi(..)` is.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::extract::Request;
    /// use axum::http::StatusCode;
    /// use axum::middleware::{self, Next};
    /// use axum::response::{IntoResponse, Response};
    /// use axum_autodoc::{ApiRouter, OpenApi};
    /// use tower::ServiceExt;
    ///
    /// async fn staff_only(request: Request, next: Next) -> Response {
    ///     if request.headers().contains_key("x-staff") {
    ///         next.run(request).await
    ///     } else {
    ///         StatusCode::UNAUTHORIZED.into_response()
    ///     }
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<(), axum_autodoc::error::FinishError> {
    /// let app: axum::Router = ApiRouter::new()
    ///     .openapi(OpenApi::new().title("Public API").exclude_tags(["Internal"]))
    ///     .add_openapi(
    ///         OpenApi::new()
    ///             .title("Internal API")
    ///             .path("/internal/openapi")
    ///             .client_path(Some("/internal/client.ts")),
    ///         |docs| docs.layer(middleware::from_fn(staff_only)),
    ///     )
    ///     .try_finish(())?;
    /// # #[cfg(not(autodoc_disabled))]
    /// # {
    ///
    /// let status = async |path: &str| {
    ///     let request = Request::get(path).body(Body::empty()).unwrap();
    ///     app.clone().oneshot(request).await.unwrap().status()
    /// };
    /// assert_eq!(status("/openapi/json").await, StatusCode::OK);
    /// assert_eq!(status("/internal/openapi/json").await, StatusCode::UNAUTHORIZED);
    /// # }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn add_openapi(
        mut self,
        openapi: OpenApi,
        protect: impl FnOnce(Router<S>) -> Router<S> + Send + 'static,
    ) -> Self {
        self.extra_documents.push(ExtraDocument {
            openapi,
            hook: DocsHook(Box::new(protect)),
        });
        self
    }

    method_fns! {
        get => "GET",
        post => "POST",
        put => "PUT",
        patch => "PATCH",
        delete => "DELETE",
        head => "HEAD",
        options => "OPTIONS",
        trace => "TRACE",
        connect => "CONNECT",
    }

    /// Adds the method router `method_router` at `path`: each handler in it is documented, and a
    /// method router with no handler is served only.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Method, routing};
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn create_user() -> &'static str {
    ///     "created"
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .route("/users", routing::get(list_users).post(create_user))
    ///     .document();
    ///
    /// let users = &document.paths["/users"];
    /// assert!(users.contains_key(&Method::Get));
    /// assert!(users.contains_key(&Method::Post));
    /// ```
    #[must_use]
    #[track_caller]
    pub fn route(mut self, path: &str, method_router: ApiMethodRouter<S>) -> Self {
        let route = RoutePath::nested(&self.scope.prefix, path);
        let start = self.endpoints.len();
        for pending in method_router.endpoints {
            let endpoint = self.document_endpoint(&route, pending);
            self.endpoints.push(endpoint);
        }
        self.last = (start..self.endpoints.len()).collect();
        if self.endpoints.len() == start {
            self.served.push(Served::Path(route.clone()));
        }
        self.router = self.router.route(route.raw(), method_router.router);
        self
    }

    /// Adds a documented route that answers `method` requests at `path` with `handler`.
    ///
    /// Use [`get`](Self::get) and its siblings for a method known when you write the route. For
    /// one chosen at run time, turn it into a [`MethodFilter`]:
    ///
    /// ```
    /// use axum_autodoc::routing::on;
    /// use axum_autodoc::{ApiRouter, Method};
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// let method = Method::Get;
    /// let document = ApiRouter::<()>::new()
    ///     .route("/users", on(method.into(), list_users))
    ///     .document();
    ///
    /// assert!(document.paths["/users"].contains_key(&Method::Get));
    /// ```
    #[deprecated(
        since = "0.4.0",
        note = "use `.get(path, handler)` or its siblings, or `.route(path, routing::on(method.into(), handler))` for a method chosen at run time; removed in 0.5.0"
    )]
    #[must_use]
    #[track_caller]
    pub fn route_method<H, T, D>(self, method: Method, path: &str, handler: H) -> Self
    where
        H: Handler<T, S> + DocHandler<D>,
        T: 'static,
    {
        self.route(path, on(MethodFilter::of(method), handler))
    }

    fn document_endpoint(&mut self, route: &RoutePath, pending: PendingEndpoint) -> Endpoint {
        let mut cx = DocContext::new(pending.method, route, &mut self.schemas);
        (pending.describe)(&mut cx);
        let (operation, security_schemes) = cx.finish();

        let mut endpoint = Endpoint::new(pending.method, route.clone(), operation);
        endpoint.handler = Some(pending.operation_handler());
        endpoint.security_schemes = security_schemes;
        endpoint.meta = self.scope.meta.clone();
        #[cfg(feature = "macros")]
        if let Some(meta) = super::meta::lookup(pending.handler, &mut self.schemas) {
            endpoint.meta.merge(meta);
        }
        endpoint
    }

    /// Documents a request your API sends to its users' servers: a `POST` named `name` with a
    /// `T` as its JSON body. Nothing is served and nothing is sent; your code still makes the call.
    ///
    /// `T`'s schema is the one it serializes to. `detail` gives the summary, tags, security and
    /// the answers you expect; without an answer in it, the webhook documents a `200`. The name
    /// takes no prefix from a group or [`nest`](Self::nest). A [`tag`](Self::tag) scope applies to
    /// a webhook and a [`guard`](Self::guard) does not, because it describes calls to your API.
    ///
    /// An `OpenAPI` 3.1 or 3.2 document lists it under `webhooks`; 3.0 has no such field and
    /// leaves it out. Two webhooks with one name are a
    /// [`FinishError::WebhookConflict`](crate::error::FinishError::WebhookConflict).
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Detail, Method};
    /// use schemars::JsonSchema;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize, JsonSchema)]
    /// struct UserCreated {
    ///     id: u32,
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .webhook::<UserCreated>("user.created", Detail::new().summary("A user signed up"))
    ///     .document();
    ///
    /// let webhook = &document.webhooks["user.created"][&Method::Post];
    /// assert_eq!(webhook.summary.as_deref(), Some("A user signed up"));
    /// assert!(document.components.schemas.contains_key("UserCreated"));
    /// ```
    #[must_use]
    pub fn webhook<T: JsonSchema>(mut self, name: &str, detail: Detail) -> Self {
        let operation = Operation {
            request_body: Some(RequestBody::json(self.schemas.output::<T>())),
            ..Operation::default()
        };
        let mut endpoint = Endpoint::webhook(name, operation);
        endpoint.meta = self.scope.tags();
        endpoint.meta.merge(detail.resolve(&mut self.schemas));
        self.last = vec![self.endpoints.len()];
        self.endpoints.push(endpoint);
        self
    }

    fn routes_from(&self, start: usize) -> Vec<usize> {
        (start..self.endpoints.len())
            .filter(|index| self.endpoints[*index].webhook.is_none())
            .collect()
    }

    /// Applies route details to what the last call added: a route, a group, a typed route, a
    /// webhook, `nest` or `merge`. After a group, `nest` or `merge` it reaches the routes in it and
    /// not the webhooks.
    #[must_use]
    pub fn detail(mut self, detail: &Detail) -> Self {
        let meta = detail.clone().resolve(&mut self.schemas);
        self.overlay(self.last.clone(), meta, Placement::Over);
        self
    }

    fn overlay(&mut self, endpoints: Vec<usize>, meta: EndpointMeta, placement: Placement) {
        self.overlays.push(Overlay {
            part: self.parts.len(),
            endpoints,
            meta,
            placement,
        });
    }

    /// Tags every route added after it, until the enclosing group ends (or the router, outside a
    /// group).
    #[must_use]
    pub fn tag(mut self, tag: &str) -> Self {
        self.scope.entries.push(ScopeEntry::Tag(tag.to_string()));
        self.rescope();
        self
    }

    /// Applies `detail` to every route added after it, until the enclosing group ends. It documents
    /// metadata and security requirements and enforces nothing at run time.
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::{ApiRouter, Detail, Method, OpenApi, SecurityScheme};
    ///
    /// async fn list_orders() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .openapi(OpenApi::new().security_scheme("bearer", SecurityScheme::bearer_jwt()))
    ///     .guard(Detail::new().security("bearer"))
    ///     .get("/orders", list_orders)
    ///     .document();
    ///
    /// let list = &document.paths["/orders"][&Method::Get];
    /// assert!(list.security.is_some());
    /// ```
    #[must_use]
    pub fn guard(mut self, detail: Detail) -> Self {
        self.scope.entries.push(ScopeEntry::Guard(detail));
        self.rescope();
        self
    }

    fn rescope(&mut self) {
        self.scope.meta = self.scope.resolve(&mut self.schemas);
    }

    /// Mounts the routes `build` adds under `prefix`; a `"/"` route inside it is the prefix
    /// itself, and a `tag` or `guard` inside it lasts until the group ends.
    ///
    /// ```
    /// use axum::Json;
    /// use axum::extract::Path;
    /// use axum_autodoc::ApiRouter;
    ///
    /// async fn list_users() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// async fn find_user(Path(id): Path<u32>) -> Json<String> {
    ///     Json(format!("user {id}"))
    /// }
    ///
    /// async fn health() -> &'static str {
    ///     "ok"
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .group("/users", |users| {
    ///         users.tag("Users").get("/", list_users).get("/{id}", find_user)
    ///     })
    ///     .get("/health", health)
    ///     .document();
    ///
    /// assert!(document.paths.contains_key("/users"));
    /// assert!(document.paths.contains_key("/users/{id}"));
    /// assert!(document.paths.contains_key("/health"));
    /// ```
    #[must_use]
    pub fn group(mut self, prefix: &str, build: impl FnOnce(Self) -> Self) -> Self {
        let outer = self.scope.clone();
        self.scope.prefix = RoutePath::nested(&outer.prefix, prefix).raw().to_string();
        let start = self.endpoints.len();
        let mut inner = build(self);
        inner.scope = outer;
        inner.rescope();
        inner.last = inner.routes_from(start);
        inner
    }

    /// Serves `handler` for requests no route matches, as axum's `Router::fallback`; not
    /// documented.
    #[must_use]
    #[track_caller]
    pub fn fallback<H, T>(mut self, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.router = self.router.fallback(handler);
        self
    }

    /// Serves `handler` when a path matches but its method does not, as axum's
    /// `Router::method_not_allowed_fallback`; not documented.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::http::{Request, StatusCode};
    /// use axum_autodoc::ApiRouter;
    /// use tower::ServiceExt;
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn wrong_method() -> (StatusCode, &'static str) {
    ///     (StatusCode::METHOD_NOT_ALLOWED, "use GET")
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let api = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .method_not_allowed_fallback(wrong_method);
    /// assert_eq!(api.document().paths.len(), 1);
    ///
    /// let app: axum::Router = api.finish(());
    /// let request = Request::post("/users").body(Body::empty()).unwrap();
    /// let response = app.oneshot(request).await.unwrap();
    /// assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    /// # }
    /// ```
    #[must_use]
    pub fn method_not_allowed_fallback<H, T>(mut self, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.router = self.router.method_not_allowed_fallback(handler);
        self
    }

    /// Removes the fallback, as axum's `Router::reset_fallback`.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::http::{Request, StatusCode};
    /// use axum_autodoc::ApiRouter;
    /// use tower::ServiceExt;
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn not_found() -> &'static str {
    ///     "no such page"
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let app: axum::Router = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .fallback(not_found)
    ///     .reset_fallback()
    ///     .finish(());
    ///
    /// let request = Request::get("/missing").body(Body::empty()).unwrap();
    /// let response = app.oneshot(request).await.unwrap();
    /// assert_eq!(response.status(), StatusCode::NOT_FOUND);
    /// # }
    /// ```
    #[must_use]
    pub fn reset_fallback(mut self) -> Self {
        self.router = self.router.reset_fallback();
        self
    }

    /// Serves `service` at `path` as a served-only route, left out of the document.
    #[must_use]
    pub fn route_service<T>(mut self, path: &str, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        let route = RoutePath::nested(&self.scope.prefix, path);
        self.served.push(Served::Path(route.clone()));
        self.router = self.router.route_service(route.raw(), service);
        self
    }

    /// Serves `service` under the prefix `path` as a served-only route; the whole prefix counts
    /// when docs routes are checked for conflicts.
    #[must_use]
    #[track_caller]
    pub fn nest_service<T>(mut self, path: &str, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        let prefix = RoutePath::nested(&self.scope.prefix, path);
        self.served.push(Served::Subtree(prefix.clone()));
        self.router = self.router.nest_service(prefix.raw(), service);
        self
    }

    /// Serves `service` for requests no route matches, as axum's `Router::fallback_service`.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::http::{Request, StatusCode};
    /// use axum::routing::get;
    /// use axum_autodoc::ApiRouter;
    /// use tower::ServiceExt;
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn not_found() -> (StatusCode, &'static str) {
    ///     (StatusCode::NOT_FOUND, "no such page")
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let api = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .fallback_service(get(not_found));
    /// assert_eq!(api.document().paths.len(), 1);
    ///
    /// let app: axum::Router = api.finish(());
    /// let request = Request::get("/missing").body(Body::empty()).unwrap();
    /// let response = app.oneshot(request).await.unwrap();
    /// assert_eq!(response.status(), StatusCode::NOT_FOUND);
    /// # }
    /// ```
    #[must_use]
    pub fn fallback_service<T>(mut self, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        self.router = self.router.fallback_service(service);
        self
    }

    /// Wraps every route added so far in `layer`, as axum's `Router::layer`.
    #[must_use]
    pub fn layer<L>(mut self, layer: L) -> Self
    where
        L: Layer<Route> + Clone + Send + Sync + 'static,
        L::Service: Service<Request> + Clone + Send + Sync + 'static,
        <L::Service as Service<Request>>::Response: IntoResponse + 'static,
        <L::Service as Service<Request>>::Error: Into<Infallible> + 'static,
        <L::Service as Service<Request>>::Future: Send + 'static,
    {
        self.router = self.router.layer(layer);
        self
    }

    /// Wraps the routes added so far in `layer` only when a route matches, as axum's
    /// `Router::route_layer`.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::extract::Request;
    /// use axum::http::{HeaderValue, StatusCode};
    /// use axum::middleware::{self, Next};
    /// use axum::response::Response;
    /// use axum_autodoc::ApiRouter;
    /// use tower::ServiceExt;
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn mark(request: Request, next: Next) -> Response {
    ///     let mut response = next.run(request).await;
    ///     response
    ///         .headers_mut()
    ///         .insert("x-api", HeaderValue::from_static("users"));
    ///     response
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let app: axum::Router = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .route_layer(middleware::from_fn(mark))
    ///     .finish(());
    ///
    /// let found = Request::get("/users").body(Body::empty()).unwrap();
    /// let response = app.clone().oneshot(found).await.unwrap();
    /// assert_eq!(response.headers()["x-api"], "users");
    ///
    /// let missing = Request::get("/missing").body(Body::empty()).unwrap();
    /// let response = app.oneshot(missing).await.unwrap();
    /// assert_eq!(response.status(), StatusCode::NOT_FOUND);
    /// assert!(response.headers().get("x-api").is_none());
    /// # }
    /// ```
    #[must_use]
    #[track_caller]
    pub fn route_layer<L>(mut self, layer: L) -> Self
    where
        L: Layer<Route> + Clone + Send + Sync + 'static,
        L::Service: Service<Request> + Clone + Send + Sync + 'static,
        <L::Service as Service<Request>>::Response: IntoResponse + 'static,
        <L::Service as Service<Request>>::Error: Into<Infallible> + 'static,
        <L::Service as Service<Request>>::Future: Send + 'static,
    {
        self.router = self.router.route_layer(layer);
        self
    }

    /// Hands the inner `axum::Router` to `map` and keeps what it returns. Routes added there are
    /// served but not documented.
    ///
    /// ```
    /// use axum::routing::get;
    /// use axum_autodoc::ApiRouter;
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// let api = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .map_router(|router| router.route("/ping", get(|| async { "pong" })));
    ///
    /// assert_eq!(api.document().paths.len(), 1);
    /// let app: axum::Router = api.finish(());
    /// ```
    #[must_use]
    pub fn map_router(mut self, map: impl FnOnce(Router<S>) -> Router<S>) -> Self {
        self.router = map(self.router);
        self
    }

    /// Serves `router` under `path` and documents its routes under that prefix, as one router
    /// built with [`group`](Self::group) would.
    ///
    /// This router's [`OpenApi`] config wins: the inner router's `openapi(..)` and `map_docs(..)`
    /// are ignored. The inner router keeps its own `schema_settings(..)`, and this router's
    /// settings do not reach it. This router's scope (`tag`, `guard` and an enclosing `group`
    /// prefix) applies to the nested routes; a guard's body schema on them is generated under this
    /// router's settings and shares its component with this router's own routes. A `detail(..)`
    /// right after `nest` applies to every nested route, its schemas generated the same way.
    ///
    /// # Panics
    ///
    /// Panics where axum's `Router::nest` does: nesting at `/` ("Nesting at the root is no
    /// longer supported") or a nested route that overlaps one already added.
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::ApiRouter;
    ///
    /// async fn list_users() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// let users = ApiRouter::new().tag("Users").get("/", list_users);
    /// let api = ApiRouter::<()>::new().nest("/users", users);
    ///
    /// assert!(api.document().paths.contains_key("/users"));
    /// ```
    #[must_use]
    #[track_caller]
    pub fn nest(mut self, path: &str, router: ApiRouter<S>) -> Self {
        let prefix = RoutePath::nested(&self.scope.prefix, path);
        let (inner, absorbed) = router.split();
        self.router = self.router.nest(prefix.raw(), inner);
        self.absorb(absorbed, Some(&prefix));
        self
    }

    /// Serves `router`'s routes beside this router's and documents them as one router would.
    ///
    /// This router's [`OpenApi`] config wins: the inner router's `openapi(..)` and `map_docs(..)`
    /// are ignored. The inner router keeps its own `schema_settings(..)`, and this router's
    /// settings do not reach it. This router's `tag` and `guard` scope applies to the merged
    /// routes, and an enclosing `group` prefix does not, as axum's merge takes none; a guard's
    /// body schema on them is generated under this router's settings and shares its component
    /// with this router's own routes. A `detail(..)` right after `merge` applies to every merged
    /// route, its schemas generated the same way.
    ///
    /// # Panics
    ///
    /// Panics where axum's `Router::merge` does, for example on a route that overlaps one
    /// already added.
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::ApiRouter;
    ///
    /// async fn list_users() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// async fn list_teams() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// let teams = ApiRouter::new().get("/teams", list_teams);
    /// let api = ApiRouter::<()>::new().get("/users", list_users).merge(teams);
    ///
    /// let document = api.document();
    /// assert!(document.paths.contains_key("/users"));
    /// assert!(document.paths.contains_key("/teams"));
    /// ```
    #[must_use]
    #[track_caller]
    pub fn merge(mut self, router: ApiRouter<S>) -> Self {
        let (inner, absorbed) = router.split();
        self.router = self.router.merge(inner);
        self.absorb(absorbed, None);
        self
    }

    /// Hands a router holding only the docs routes to `map` when the router is finished, for
    /// example to put them behind a layer. The routes of every document added with
    /// [`add_openapi`](Self::add_openapi) are among them. Only the outermost router's hooks run.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::extract::Request;
    /// use axum::http::StatusCode;
    /// use axum::middleware::{self, Next};
    /// use axum::response::{IntoResponse, Response};
    /// use axum_autodoc::ApiRouter;
    /// use tower::ServiceExt;
    ///
    /// async fn require_key(request: Request, next: Next) -> Response {
    ///     if request.headers().contains_key("x-api-key") {
    ///         next.run(request).await
    ///     } else {
    ///         StatusCode::UNAUTHORIZED.into_response()
    ///     }
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let app: axum::Router = ApiRouter::new()
    ///     .map_docs(|docs| docs.layer(middleware::from_fn(require_key)))
    ///     .finish(());
    /// # #[cfg(not(autodoc_disabled))]
    /// # {
    /// let request = Request::get("/openapi").body(Body::empty()).unwrap();
    /// let response = app.oneshot(request).await.unwrap();
    /// assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    /// # }
    /// # }
    /// ```
    #[must_use]
    pub fn map_docs(mut self, map: impl FnOnce(Router<S>) -> Router<S> + Send + 'static) -> Self {
        self.docs_hooks.push(DocsHook(Box::new(map)));
        self
    }

    /// Adds `T`'s schema to `components.schemas` even when no route uses it, such as the payload
    /// of a message queue. For a payload you send over HTTP, use [`webhook`](Self::webhook).
    ///
    /// ```
    /// use axum_autodoc::ApiRouter;
    /// use schemars::JsonSchema;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize, JsonSchema)]
    /// struct UserCreated {
    ///     id: u32,
    /// }
    ///
    /// let document = ApiRouter::<()>::new().model::<UserCreated>().document();
    /// assert!(document.components.schemas.contains_key("UserCreated"));
    /// ```
    #[must_use]
    pub fn model<T: JsonSchema>(mut self) -> Self {
        let model = self.schemas.output::<T>();
        self.models.push(model);
        self
    }

    /// Configures the schemars settings of this router's request and response schema generators.
    ///
    /// Call it before the first route, webhook, guard, detail or model. The settings reach this router's
    /// registry only: a router passed to [`nest`](Self::nest) or [`merge`](Self::merge) keeps its
    /// own, so call `schema_settings` on it too.
    ///
    /// # Panics
    ///
    /// Panics when a route, webhook, guard or model was added before it, or a detail already generated a
    /// schema.
    ///
    /// ```
    /// use axum_autodoc::ApiRouter;
    /// use schemars::generate::SchemaSettings;
    ///
    /// let api = ApiRouter::<()>::new().schema_settings(|settings: &mut SchemaSettings| {
    ///     settings.untagged_enum_variant_titles = true;
    /// });
    /// ```
    #[must_use]
    #[track_caller]
    pub fn schema_settings(mut self, configure: impl Fn(&mut SchemaSettings)) -> Self {
        assert!(
            self.endpoints.is_empty()
                && self.parts.is_empty()
                && self.models.is_empty()
                && !self.scope.guarded()
                && self.schemas.is_empty(),
            "ApiRouter::schema_settings must be called before the first route, webhook, guard, detail or model"
        );
        self.schemas.configure(&configure);
        self
    }

    fn own_start(&self) -> usize {
        self.parts.last().map_or(0, |part| part.endpoints.end)
    }

    fn seal(&mut self) {
        let start = self.own_start();
        if self.endpoints.len() == start && self.models.is_empty() && self.schemas.is_empty() {
            return;
        }
        let fresh = self.schemas.fresh();
        self.parts.push(Part {
            schemas: std::mem::replace(&mut self.schemas, fresh),
            endpoints: start..self.endpoints.len(),
            models: std::mem::take(&mut self.models),
        });
        self.rescope();
    }

    fn split(mut self) -> (Router<S>, Absorbed) {
        self.seal();
        let absorbed = Absorbed {
            parts: self.parts,
            endpoints: self.endpoints,
            overlays: self.overlays,
            served: self.served,
        };
        (self.router, absorbed)
    }

    fn absorb(&mut self, absorbed: Absorbed, prefix: Option<&RoutePath>) {
        let Absorbed {
            parts,
            mut endpoints,
            overlays,
            served,
        } = absorbed;
        self.seal();
        let offset = self.endpoints.len();
        let base = self.parts.len();
        if let Some(prefix) = prefix {
            for endpoint in endpoints.iter_mut().filter(|e| e.webhook.is_none()) {
                endpoint.path = RoutePath::nested(prefix.raw(), endpoint.path.raw());
            }
        }
        for mut part in parts {
            part.endpoints = part.endpoints.start + offset..part.endpoints.end + offset;
            self.parts.push(part);
        }
        self.overlays.extend(
            overlays
                .into_iter()
                .map(|overlay| overlay.shifted(base, offset)),
        );
        self.served
            .extend(served.into_iter().map(|claim| match prefix {
                Some(prefix) => claim.under(prefix),
                None => claim,
            }));
        self.endpoints.extend(endpoints);
        self.last = self.routes_from(offset);
        self.overlay(self.last.clone(), self.scope.meta.clone(), Placement::Under);
        let webhooks = (offset..self.endpoints.len())
            .filter(|index| self.endpoints[*index].webhook.is_some())
            .collect();
        self.overlay(webhooks, self.scope.tags(), Placement::Under);
    }

    /// Assembles the document from the documented routes, without serving anything. It is the
    /// document set with [`openapi`](Self::openapi), not one from
    /// [`add_openapi`](Self::add_openapi).
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::{ApiRouter, Method};
    ///
    /// async fn list_users() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// let document = ApiRouter::<()>::new().get("/users", list_users).document();
    ///
    /// assert!(document.paths["/users"].contains_key(&Method::Get));
    /// ```
    pub fn document(&self) -> Document {
        assemble(&self.openapi, self.compose())
    }

    fn documents(&self, wanted: impl Fn(&OpenApi) -> bool) -> Vec<Option<Document>> {
        let extra = self.extra_documents.iter().map(|extra| &extra.openapi);
        let configs: Vec<&OpenApi> = std::iter::once(&self.openapi).chain(extra).collect();
        let mut left = configs.iter().filter(|config| wanted(config)).count();
        let mut composition = (left > 0).then(|| self.compose());
        configs
            .into_iter()
            .map(|config| {
                if !wanted(config) {
                    return None;
                }
                left -= 1;
                let composition = if left == 0 {
                    composition.take()
                } else {
                    composition.clone()
                };
                composition.map(|composition| assemble(config, composition))
            })
            .collect()
    }

    fn compose(&self) -> Composition {
        #[cfg(all(test, feature = "ts"))]
        counters::DOCUMENTS.with(|count| count.set(count.get() + 1));
        let own = (
            &self.schemas,
            &self.endpoints[self.own_start()..],
            self.models.as_slice(),
        );
        let parts = self
            .parts
            .iter()
            .map(|part| {
                (
                    &part.schemas,
                    &self.endpoints[part.endpoints.clone()],
                    part.models.as_slice(),
                )
            })
            .chain(std::iter::once(own));
        let mut composition = Schemas::compose(parts);
        for overlay in &self.overlays {
            let mut meta = overlay.meta.clone();
            composition.localize(overlay.part, &mut meta);
            for index in &overlay.endpoints {
                if let Some(endpoint) = composition.endpoints.get_mut(*index) {
                    overlay.placement.apply(&mut endpoint.meta, meta.clone());
                }
            }
        }
        for endpoint in &mut composition.endpoints {
            describe_new_responses(endpoint);
        }
        composition
    }

    /// Turns the router into the `axum::Router` to serve, with the docs routes added and `state`
    /// given.
    ///
    /// A document that cannot be serialized, a failed export or a route conflict is printed to
    /// stderr and the router is served anyway, without docs routes when the document could not be
    /// serialized; use [`try_finish`](Self::try_finish) to get it as an error.
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::ApiRouter;
    ///
    /// #[derive(Clone)]
    /// struct AppState;
    ///
    /// async fn list_users() -> Json<Vec<String>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// let app: axum::Router = ApiRouter::<AppState>::new()
    ///     .get("/users", list_users)
    ///     .finish(AppState);
    /// ```
    pub fn finish(self, state: S) -> Router {
        let documents = self.documents(|openapi| openapi.enabled);
        let (router, outcome) = self.build(state, documents);
        if let Err(error) = outcome {
            eprintln!("axum-autodoc: {error}");
        }
        router
    }

    /// Like [`finish`](Self::finish), but returns a document that cannot be serialized, a failed
    /// export or a route conflict as a [`FinishError`].
    ///
    /// ```
    /// use axum_autodoc::ApiRouter;
    ///
    /// async fn health() -> &'static str {
    ///     "ok"
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/health", health).try_finish(())?;
    /// # Ok::<(), axum_autodoc::error::FinishError>(())
    /// ```
    pub fn try_finish(self, state: S) -> Result<Router, FinishError> {
        let documents = self.documents(|openapi| openapi.enabled);
        let (router, outcome) = self.build(state, documents);
        outcome.map(|()| router)
    }

    /// Finishes the router with `state` and returns a test client that calls it in memory and
    /// checks each answer's status against the document, the first one that has the route when
    /// there are several.
    #[cfg(feature = "test-client")]
    pub fn test_client(self, state: S) -> super::test_client::TestClient {
        let documents = self.documents(|_| true);
        let mut seen = HashSet::new();
        let mut routes = Vec::new();
        for document in documents.iter().flatten() {
            #[cfg(feature = "check-bodies")]
            let components = super::body_check::component_schemas(document);
            for (path, method, operation) in document.operations() {
                if !seen.insert((path, method)) {
                    continue;
                }
                let route = super::test_client::TestRoute::new(
                    method.as_str(),
                    path,
                    operation.responses.keys().copied(),
                );
                #[cfg(feature = "check-bodies")]
                let route = route.with_bodies(super::body_check::documented_bodies(
                    &operation.responses,
                    &components,
                ));
                routes.push(route);
            }
        }
        let (app, outcome) = self.build(state, documents);
        if let Err(error) = outcome {
            eprintln!("axum-autodoc: {error}");
        }
        super::test_client::TestClient::new(app, routes)
    }

    fn build(
        self,
        state: S,
        documents: Vec<Option<Document>>,
    ) -> (Router, Result<(), FinishError>) {
        let mut taken: HashSet<String> = self
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.webhook.is_none())
            .map(|endpoint| endpoint.path.raw().to_string())
            .chain(self.served.iter().filter_map(Served::exact))
            .collect();
        let mut unserializable = None;
        let mut conflict = repeated_webhook(&self.endpoints);
        let mut exports = Vec::new();
        let mut docs_router = Router::new();

        let main = std::iter::once((self.openapi, None));
        let extra = self.extra_documents.into_iter();
        let configs = main.chain(extra.map(|extra| (extra.openapi, Some(extra.hook))));
        for ((openapi, hook), document) in configs.zip(documents) {
            let Some(document) = document.filter(|_| openapi.enabled) else {
                continue;
            };
            let published = match publish(&openapi, &document) {
                Ok(published) => published,
                Err(error) => {
                    unserializable.get_or_insert(FinishError::from(error));
                    continue;
                }
            };
            exports.push(published.exports);
            let mut own = Router::new();
            let mut routed = false;
            for (path, route) in published.routes {
                let nested = self.served.iter().any(|claim| claim.covers(&path));
                if !nested && taken.insert(path.clone()) {
                    own = own.route(&path, route);
                    routed = true;
                } else {
                    conflict.get_or_insert(FinishError::RouteConflict { path });
                }
            }
            if let Some(hook) = hook.filter(|_| routed) {
                own = (hook.0)(own);
            }
            docs_router = docs_router.merge(own);
        }
        if exports.is_empty() {
            return (
                self.router.with_state(state),
                unserializable.map_or(Ok(()), Err),
            );
        }
        for hook in self.docs_hooks {
            docs_router = (hook.0)(docs_router);
        }
        let with_a_plain_404 = docs_router.merge(Router::new().without_v07_checks());
        let router = self.router.merge(with_a_plain_404);
        let mut exported = Ok(());
        for exports in exports {
            exported = exported.and(exports.write());
        }
        let outcome = unserializable.or(conflict).map_or(exported, Err);
        (router.with_state(state), outcome)
    }
}

fn assemble(openapi: &OpenApi, composition: Composition) -> Document {
    DocumentService::new(openapi.document.clone()).assemble_with_models(
        composition.endpoints,
        composition.components,
        &composition.pinned,
    )
}

fn publish<S: Clone + Send + Sync + 'static>(
    openapi: &OpenApi,
    document: &Document,
) -> Result<Published<S>, SerializeError> {
    let mut serializer: Arc<dyn SpecSerializer> = Arc::new(JsonSpecSerializer);
    if !openapi.transforms.is_empty() {
        serializer = Arc::new(TransformedSpec {
            inner: serializer,
            transforms: openapi.transforms.clone(),
        });
    }
    let publish = PublishService::new(
        serializer,
        openapi.provider.renderer(),
        client_renderer(),
        Arc::new(FsArtifactWriter),
    );
    let spec_path = openapi.resolved_spec_path();
    let spec = publish.spec(document)?;

    let exports = openapi.exports_enabled(cfg!(debug_assertions));
    let exporting_client = exports && openapi.export_ts.is_some();
    let client =
        (openapi.client_path.is_some() || exporting_client).then(|| publish.client(document));

    let mut routes = vec![(
        spec_path.clone(),
        static_text(spec.clone(), "application/json"),
    )];
    let embedded_spec = openapi.embed_spec.then_some(spec.as_str());
    if let Some(page) = publish.docs_page(document, &openapi.path, &spec_path, embedded_spec) {
        routes.push((
            openapi.path.clone(),
            static_text(page, "text/html; charset=utf-8"),
        ));
    }
    if let (Some(path), Some(Ok(client))) = (&openapi.client_path, &client) {
        routes.push((
            path.clone(),
            static_text(client.clone(), "text/plain; charset=utf-8"),
        ));
    }

    let exported = |target: &Option<String>| target.clone().filter(|_| exports);
    Ok(Published {
        routes,
        exports: Exports {
            export_ts: exported(&openapi.export_ts),
            export_spec: exported(&openapi.export_spec),
            publish,
            spec,
            client,
        },
    })
}

fn repeated_webhook(endpoints: &[Endpoint]) -> Option<FinishError> {
    let mut names = HashSet::new();
    endpoints
        .iter()
        .filter_map(|endpoint| endpoint.webhook.as_deref())
        .find(|name| !names.insert(*name))
        .map(|name| FinishError::WebhookConflict {
            name: name.to_string(),
        })
}

fn describe_new_responses(endpoint: &mut Endpoint) {
    for declared in &mut endpoint.meta.responses {
        if declared.description.is_none()
            && !endpoint.operation.responses.contains_key(&declared.status)
        {
            declared.description = Some(describe_status(declared.status, ""));
        }
    }
}

fn static_text<S: Clone + Send + Sync + 'static>(
    body: String,
    content_type: &'static str,
) -> MethodRouter<S> {
    let etag = etag_of(body.as_bytes());
    let body = Bytes::from(body);
    routing::get(move |headers: HeaderMap| {
        let body = body.clone();
        let etag = etag.clone();
        async move {
            let validators = [
                (ETAG, etag.clone()),
                (CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            ];
            if matches_etag(&headers, &etag) {
                (StatusCode::NOT_MODIFIED, validators).into_response()
            } else {
                (
                    [(CONTENT_TYPE, HeaderValue::from_static(content_type))],
                    validators,
                    body,
                )
                    .into_response()
            }
        }
    })
}

fn etag_of(bytes: &[u8]) -> HeaderValue {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let value = format!("\"{hash:016x}-{:x}\"", bytes.len());
    HeaderValue::from_str(&value).unwrap_or_else(|_| HeaderValue::from_static("\"0\""))
}

fn matches_etag(headers: &HeaderMap, etag: &HeaderValue) -> bool {
    headers
        .get_all(IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|candidate| {
            candidate == "*"
                || candidate.strip_prefix("W/").unwrap_or(candidate).as_bytes() == etag.as_bytes()
        })
}

#[cfg(all(feature = "ts", not(test)))]
#[allow(clippy::unnecessary_wraps)]
fn client_renderer() -> Option<Arc<dyn ClientRenderer>> {
    Some(Arc::new(crate::adapters::outbound::TypeScriptRenderer))
}

#[cfg(all(feature = "ts", test))]
#[allow(clippy::unnecessary_wraps)]
fn client_renderer() -> Option<Arc<dyn ClientRenderer>> {
    Some(Arc::new(counters::CountedClient))
}

#[cfg(not(feature = "ts"))]
#[allow(clippy::unnecessary_wraps)]
fn client_renderer() -> Option<Arc<dyn ClientRenderer>> {
    None
}

#[cfg(all(test, feature = "ts"))]
mod counters {
    use crate::domain::{ClientRenderer, Document};
    use std::cell::Cell;

    thread_local! {
        pub(super) static DOCUMENTS: Cell<usize> = const { Cell::new(0) };
        pub(super) static CLIENT_RENDERS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) struct CountedClient;

    impl ClientRenderer for CountedClient {
        fn render(&self, document: &Document) -> String {
            CLIENT_RENDERS.with(|count| count.set(count.get() + 1));
            crate::adapters::outbound::TypeScriptRenderer.render(document)
        }
    }

    pub(super) fn reset() {
        DOCUMENTS.with(|count| count.set(0));
        CLIENT_RENDERS.with(|count| count.set(0));
    }

    #[cfg(feature = "test-client")]
    pub(super) fn documents() -> usize {
        DOCUMENTS.with(Cell::get)
    }

    pub(super) fn client_renders() -> usize {
        CLIENT_RENDERS.with(Cell::get)
    }
}

#[cfg(all(test, feature = "ts"))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn scratch(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("axum-autodoc-publish-once-{name}"));
        std::fs::create_dir_all(&dir).unwrap_or_default();
        dir.join("client.ts").display().to_string()
    }

    #[test]
    fn no_client_route_and_no_export_renders_no_client() {
        counters::reset();
        let _ = ApiRouter::<()>::new()
            .openapi(OpenApi::new().client_path(None))
            .finish(());
        assert_eq!(counters::client_renders(), 0);
    }

    #[test]
    fn client_route_renders_the_client_once() {
        counters::reset();
        let _ = ApiRouter::<()>::new().finish(());
        assert_eq!(counters::client_renders(), 1);
    }

    #[test]
    fn client_route_and_export_render_the_client_once_and_write_the_served_bytes() {
        counters::reset();
        let target = scratch("both");
        let _ = std::fs::remove_file(&target);
        let _ = ApiRouter::<()>::new()
            .openapi(OpenApi::new().export_ts(&target).export_in_release(true))
            .finish(());
        assert_eq!(counters::client_renders(), 1);
        let written = std::fs::read_to_string(&target).unwrap_or_default();
        let served = ApiRouter::<()>::new().document();
        let rendered = crate::adapters::outbound::TypeScriptRenderer.render(&served);
        assert_eq!(written, rendered);
    }

    #[test]
    fn export_alone_renders_the_client_once() {
        counters::reset();
        let target = scratch("export-only");
        let _ = ApiRouter::<()>::new()
            .openapi(
                OpenApi::new()
                    .client_path(None)
                    .export_ts(&target)
                    .export_in_release(true),
            )
            .finish(());
        assert_eq!(counters::client_renders(), 1);
    }

    #[test]
    fn embed_spec_serializes_the_document_once() {
        let runs = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&runs);
        let _ = ApiRouter::<()>::new()
            .openapi(OpenApi::new().embed_spec(true).transform(move |_| {
                seen.fetch_add(1, Ordering::SeqCst);
            }))
            .finish(());
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[cfg(feature = "test-client")]
    #[test]
    fn test_client_builds_the_document_once() {
        counters::reset();
        let _ = ApiRouter::<()>::new().test_client(());
        assert_eq!(counters::documents(), 1);
    }
}

#[cfg(all(test, not(feature = "ts")))]
mod tests_without_client {
    use super::*;

    #[test]
    fn export_without_a_client_renderer_reports_disabled() {
        let target = std::env::temp_dir()
            .join(format!("axum-autodoc-disabled-{}.ts", std::process::id()))
            .display()
            .to_string();
        let result = ApiRouter::<()>::new()
            .openapi(OpenApi::new().export_ts(&target).export_in_release(true))
            .try_finish(());
        assert!(matches!(
            result,
            Err(FinishError::Export(ExportClientError::Disabled(_)))
        ));
        assert!(!std::path::Path::new(&target).exists());
    }
}
