use crate::adapters::inbound::http::routing::MethodFilter;
use axum::extract::Request;
use axum::handler::Handler;
use axum::response::IntoResponse;
use axum::routing::{self, MethodRouter, Route};
use std::convert::Infallible;
use tower_layer::Layer;
use tower_service::Service;

/// The handlers of one path by method, shaped like axum's `MethodRouter`.
#[derive(Debug)]
pub struct ApiMethodRouter<S = ()> {
    pub(in crate::adapters::inbound::http) router: MethodRouter<S>,
}

impl<S: Clone + Send + Sync + 'static> Default for ApiMethodRouter<S> {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! chained_fns {
    ($($name:ident => $filter:ident),* $(,)?) => {
        $(
            #[doc = concat!("Adds `handler` as the `", stringify!($filter), "` handler.")]
            #[must_use]
            #[track_caller]
            pub fn $name<H, T>(self, handler: H) -> Self
            where
                H: Handler<T, S>,
                T: 'static,
            {
                self.on(MethodFilter::$filter, handler)
            }
        )*
    };
}

macro_rules! chained_service_fns {
    ($($name:ident => $filter:ident),* $(,)?) => {
        $(
            #[doc = concat!("Serves `service` for `", stringify!($filter), "` requests.")]
            #[must_use]
            #[track_caller]
            pub fn $name<T>(self, service: T) -> Self
            where
                T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
                T::Response: IntoResponse + 'static,
                T::Future: Send + 'static,
            {
                self.on_service(MethodFilter::$filter, service)
            }
        )*
    };
}

impl<S: Clone + Send + Sync + 'static> ApiMethodRouter<S> {
    /// A method router with no handlers.
    pub fn new() -> Self {
        Self {
            router: MethodRouter::new(),
        }
    }

    chained_fns! {
        get => GET,
        post => POST,
        put => PUT,
        patch => PATCH,
        delete => DELETE,
        head => HEAD,
        options => OPTIONS,
        trace => TRACE,
        connect => CONNECT,
    }

    /// Adds `handler` as the handler of every method in `filter`.
    #[must_use]
    #[track_caller]
    pub fn on<H, T>(mut self, filter: MethodFilter, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.router = self.router.on(filter.into(), handler);
        self
    }

    chained_service_fns! {
        get_service => GET,
        post_service => POST,
        put_service => PUT,
        patch_service => PATCH,
        delete_service => DELETE,
        head_service => HEAD,
        options_service => OPTIONS,
        trace_service => TRACE,
        connect_service => CONNECT,
    }

    /// Serves `service` for every method in `filter`.
    #[must_use]
    #[track_caller]
    pub fn on_service<T>(mut self, filter: MethodFilter, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse + 'static,
        T::Future: Send + 'static,
    {
        self.router = self.router.on_service(filter.into(), service);
        self
    }

    /// Serves `service` for the methods no handler takes, as axum's
    /// `MethodRouter::fallback_service`.
    #[must_use]
    pub fn fallback_service<T>(mut self, service: T) -> Self
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse + 'static,
        T::Future: Send + 'static,
    {
        self.router = self.router.fallback_service(service);
        self
    }

    /// Wraps the handlers added so far in `layer`, as axum's `MethodRouter::layer`.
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

    /// Wraps the handlers added so far in `layer` only when a method matches, as axum's
    /// `MethodRouter::route_layer`.
    #[must_use]
    #[track_caller]
    pub fn route_layer<L>(mut self, layer: L) -> Self
    where
        L: Layer<Route> + Clone + Send + Sync + 'static,
        L::Service: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        <L::Service as Service<Request>>::Response: IntoResponse + 'static,
        <L::Service as Service<Request>>::Future: Send + 'static,
    {
        self.router = self.router.route_layer(layer);
        self
    }

    /// Serves `handler` for the methods no handler takes, as axum's `MethodRouter::fallback`.
    #[must_use]
    pub fn fallback<H, T>(mut self, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        self.router = self.router.fallback(handler);
        self
    }
}

macro_rules! top_level_fns {
    ($($name:ident => $filter:ident),* $(,)?) => {
        $(
            #[doc = concat!("A method router whose `", stringify!($filter), "` handler is `handler`.")]
            pub fn $name<H, T, S>(handler: H) -> ApiMethodRouter<S>
            where
                H: Handler<T, S>,
                T: 'static,
                S: Clone + Send + Sync + 'static,
            {
                on(MethodFilter::$filter, handler)
            }
        )*
    };
}

top_level_fns! {
    get => GET,
    post => POST,
    put => PUT,
    patch => PATCH,
    delete => DELETE,
    head => HEAD,
    options => OPTIONS,
    trace => TRACE,
    connect => CONNECT,
}

/// A method router whose handler for every method in `filter` is `handler`.
pub fn on<H, T, S>(filter: MethodFilter, handler: H) -> ApiMethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    ApiMethodRouter::new().on(filter, handler)
}

/// A method router that answers every method with `handler`.
pub fn any<H, T, S>(handler: H) -> ApiMethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    ApiMethodRouter {
        router: routing::any(handler),
    }
}

macro_rules! top_level_service_fns {
    ($($name:ident => $filter:ident),* $(,)?) => {
        $(
            #[doc = concat!("A method router that serves `service` for `", stringify!($filter), "` requests.")]
            pub fn $name<T, S>(service: T) -> ApiMethodRouter<S>
            where
                T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
                T::Response: IntoResponse + 'static,
                T::Future: Send + 'static,
                S: Clone + Send + Sync + 'static,
            {
                on_service(MethodFilter::$filter, service)
            }
        )*
    };
}

top_level_service_fns! {
    get_service => GET,
    post_service => POST,
    put_service => PUT,
    patch_service => PATCH,
    delete_service => DELETE,
    head_service => HEAD,
    options_service => OPTIONS,
    trace_service => TRACE,
    connect_service => CONNECT,
}

/// A method router that serves `service` for every method in `filter`.
pub fn on_service<T, S>(filter: MethodFilter, service: T) -> ApiMethodRouter<S>
where
    T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
    T::Response: IntoResponse + 'static,
    T::Future: Send + 'static,
    S: Clone + Send + Sync + 'static,
{
    ApiMethodRouter::new().on_service(filter, service)
}

/// A method router that serves `service` for every method.
pub fn any_service<T, S>(service: T) -> ApiMethodRouter<S>
where
    T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
    T::Response: IntoResponse + 'static,
    T::Future: Send + 'static,
    S: Clone + Send + Sync + 'static,
{
    ApiMethodRouter {
        router: routing::any_service(service),
    }
}
