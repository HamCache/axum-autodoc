use super::config::{Detail, OpenApi};
use super::routing::{self, ApiMethodRouter};
use crate::adapters::inbound::http::routing::MethodFilter;
use crate::domain::{Method, RoutePath};
use axum::Router;
use axum::extract::Request;
use axum::handler::Handler;
use axum::response::IntoResponse;
use axum::routing::Route;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use std::convert::Infallible;
use thiserror::Error;
use tower_layer::Layer;
use tower_service::Service;

/// Why `try_finish` could not finish the router. The disabled build adds no docs routes, so it
/// never returns one.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FinishError {
    /// A route of yours uses a docs route's path; never returned in the disabled build.
    #[error("documentation route {path} is also used by another route")]
    RouteConflict {
        /// The docs route's path, the first one in conflict.
        path: String,
    },
    /// Two webhooks have the same name; never returned in the disabled build.
    #[error("webhook {name} is declared more than once")]
    WebhookConflict {
        /// The name, the first one declared again.
        name: String,
    },
}

/// The disabled build's `ApiRouter`: it serves every route as axum would and documents nothing.
/// The APIs that read the document, such as `document()`, are missing.
#[derive(Debug)]
pub struct ApiRouter<S = ()> {
    router: Router<S>,
    prefix: String,
}

impl<S: Clone + Send + Sync + 'static> Default for ApiRouter<S> {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! method_fns {
    ($($name:ident => $method:literal),* $(,)?) => {
        $(
            #[doc = concat!("Adds a route that answers `", $method, "` requests at `path` with `handler`.")]
            #[must_use]
            #[track_caller]
            pub fn $name<H, T>(self, path: &str, handler: H) -> Self
            where
                H: Handler<T, S>,
                T: 'static,
            {
                self.route(path, routing::$name(handler))
            }
        )*
    };
}

#[allow(clippy::needless_pass_by_value)]
impl<S: Clone + Send + Sync + 'static> ApiRouter<S> {
    /// An empty router.
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            prefix: String::new(),
        }
    }

    /// Takes the `OpenApi` configuration and ignores it.
    #[must_use]
    pub fn openapi(self, _openapi: OpenApi) -> Self {
        self
    }

    /// Takes another document's configuration and ignores it, as there are no docs routes.
    #[must_use]
    pub fn add_openapi(
        self,
        _openapi: OpenApi,
        _protect: impl FnOnce(Router<S>) -> Router<S> + Send + 'static,
    ) -> Self {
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

    /// Adds the method router `method_router` at `path`.
    #[must_use]
    #[track_caller]
    pub fn route(mut self, path: &str, method_router: ApiMethodRouter<S>) -> Self {
        let route = RoutePath::nested(&self.prefix, path);
        self.router = self.router.route(route.raw(), method_router.router);
        self
    }

    /// Adds a route that answers `method` requests at `path` with `handler`.
    #[deprecated(
        since = "0.4.0",
        note = "use `.get(path, handler)` or its siblings, or `.route(path, routing::on(method.into(), handler))` for a method chosen at run time; removed in 0.5.0"
    )]
    #[must_use]
    #[track_caller]
    pub fn route_method<H, T>(self, method: Method, path: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.route(path, routing::on(MethodFilter::of(method), handler))
    }

    /// Takes a webhook and ignores it.
    #[must_use]
    pub fn webhook<T: JsonSchema>(self, _name: &str, _detail: Detail) -> Self {
        self
    }

    /// Takes route details and ignores them.
    #[must_use]
    pub fn detail(self, _detail: &Detail) -> Self {
        self
    }

    /// Takes a tag and ignores it.
    #[must_use]
    pub fn tag(self, _tag: &str) -> Self {
        self
    }

    /// Takes route details for later routes and ignores them.
    #[must_use]
    pub fn guard(self, _detail: Detail) -> Self {
        self
    }

    /// Mounts the routes `build` adds under `prefix`.
    #[must_use]
    pub fn group(mut self, prefix: &str, build: impl FnOnce(Self) -> Self) -> Self {
        let outer = self.prefix.clone();
        self.prefix = RoutePath::nested(&outer, prefix).raw().to_string();
        let mut inner = build(self);
        inner.prefix = outer;
        inner
    }

    /// Serves `router` under `path`, as axum's `Router::nest`.
    #[must_use]
    #[track_caller]
    pub fn nest(mut self, path: &str, router: ApiRouter<S>) -> Self {
        let prefix = RoutePath::nested(&self.prefix, path);
        self.router = self.router.nest(prefix.raw(), router.router);
        self
    }

    /// Serves `router`'s routes beside this router's, as axum's `Router::merge`.
    #[must_use]
    #[track_caller]
    pub fn merge(mut self, router: ApiRouter<S>) -> Self {
        self.router = self.router.merge(router.router);
        self
    }

    /// Takes a hook for the docs routes and ignores it, as there are none.
    #[must_use]
    pub fn map_docs(self, _map: impl FnOnce(Router<S>) -> Router<S> + Send + 'static) -> Self {
        self
    }

    /// Takes a model and ignores it.
    #[must_use]
    pub fn model<T: JsonSchema>(self) -> Self {
        self
    }

    /// Takes schema settings and ignores them.
    #[must_use]
    pub fn schema_settings(self, _configure: impl Fn(&mut SchemaSettings)) -> Self {
        self
    }

    /// Serves `handler` for requests no route matches, as axum's `Router::fallback`.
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
    /// `Router::method_not_allowed_fallback`.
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
    #[must_use]
    pub fn reset_fallback(mut self) -> Self {
        self.router = self.router.reset_fallback();
        self
    }

    /// Serves `service` at `path`.
    #[must_use]
    pub fn route_service<T>(mut self, path: &str, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        let route = RoutePath::nested(&self.prefix, path);
        self.router = self.router.route_service(route.raw(), service);
        self
    }

    /// Serves `service` under the prefix `path`.
    #[must_use]
    #[track_caller]
    pub fn nest_service<T>(mut self, path: &str, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse,
        T::Future: Send + 'static,
    {
        let prefix = RoutePath::nested(&self.prefix, path);
        self.router = self.router.nest_service(prefix.raw(), service);
        self
    }

    /// Serves `service` for requests no route matches, as axum's `Router::fallback_service`.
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

    /// Hands the inner `axum::Router` to `map` and keeps what it returns.
    #[must_use]
    pub fn map_router(mut self, map: impl FnOnce(Router<S>) -> Router<S>) -> Self {
        self.router = map(self.router);
        self
    }

    /// Turns the router into the `axum::Router` to serve, with `state` given.
    pub fn finish(self, state: S) -> Router {
        self.router.with_state(state)
    }

    /// Finishes the router with `state` and returns a test client that calls it in memory; the
    /// disabled build has no document to check statuses against.
    #[cfg(feature = "test-client")]
    pub fn test_client(self, state: S) -> crate::adapters::inbound::http::test_client::TestClient {
        crate::adapters::inbound::http::test_client::TestClient::new(self.finish(state), Vec::new())
    }

    /// Like `finish`; it never fails in the disabled build.
    pub fn try_finish(self, state: S) -> Result<Router, FinishError> {
        Ok(self.finish(state))
    }
}
