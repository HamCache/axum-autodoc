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

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FinishError {
    #[error("route {path} is used by both the documentation and your routes")]
    RouteConflict { path: String },
}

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
    ($($name:ident),* $(,)?) => {
        $(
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
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            prefix: String::new(),
        }
    }

    #[must_use]
    pub fn openapi(self, _openapi: OpenApi) -> Self {
        self
    }

    method_fns! {
        get,
        post,
        put,
        patch,
        delete,
        head,
        options,
        trace,
        connect,
    }

    #[must_use]
    #[track_caller]
    pub fn route(mut self, path: &str, method_router: ApiMethodRouter<S>) -> Self {
        let route = RoutePath::nested(&self.prefix, path);
        self.router = self.router.route(route.raw(), method_router.router);
        self
    }

    #[must_use]
    #[track_caller]
    pub fn route_method<H, T>(self, method: Method, path: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.route(path, routing::on(MethodFilter::of(method), handler))
    }

    #[must_use]
    pub fn detail(self, _detail: &Detail) -> Self {
        self
    }

    #[must_use]
    pub fn tag(self, _tag: &str) -> Self {
        self
    }

    #[must_use]
    pub fn guard(self, _detail: Detail) -> Self {
        self
    }

    #[must_use]
    pub fn group(mut self, prefix: &str, build: impl FnOnce(Self) -> Self) -> Self {
        let outer = self.prefix.clone();
        self.prefix = RoutePath::nested(&outer, prefix).raw().to_string();
        let mut inner = build(self);
        inner.prefix = outer;
        inner
    }

    #[must_use]
    #[track_caller]
    pub fn nest(mut self, path: &str, router: ApiRouter<S>) -> Self {
        let prefix = RoutePath::nested(&self.prefix, path);
        self.router = self.router.nest(prefix.raw(), router.router);
        self
    }

    #[must_use]
    #[track_caller]
    pub fn merge(mut self, router: ApiRouter<S>) -> Self {
        self.router = self.router.merge(router.router);
        self
    }

    #[must_use]
    pub fn map_docs(self, _map: impl FnOnce(Router<S>) -> Router<S> + Send + 'static) -> Self {
        self
    }

    #[must_use]
    pub fn model<T: JsonSchema>(self) -> Self {
        self
    }

    #[must_use]
    pub fn schema_settings(self, _configure: impl Fn(&mut SchemaSettings)) -> Self {
        self
    }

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

    #[must_use]
    pub fn method_not_allowed_fallback<H, T>(mut self, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.router = self.router.method_not_allowed_fallback(handler);
        self
    }

    #[must_use]
    pub fn reset_fallback(mut self) -> Self {
        self.router = self.router.reset_fallback();
        self
    }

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

    #[must_use]
    pub fn map_router(mut self, map: impl FnOnce(Router<S>) -> Router<S>) -> Self {
        self.router = map(self.router);
        self
    }

    pub fn finish(self, state: S) -> Router {
        self.router.with_state(state)
    }

    #[cfg(feature = "test-client")]
    pub fn test_client(self, state: S) -> crate::adapters::inbound::http::test_client::TestClient {
        crate::adapters::inbound::http::test_client::TestClient::new(self.finish(state), Vec::new())
    }

    pub fn try_finish(self, state: S) -> Result<Router, FinishError> {
        Ok(self.finish(state))
    }
}
