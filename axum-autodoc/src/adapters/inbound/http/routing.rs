use crate::domain::Method;
use axum::routing::MethodFilter as AxumMethodFilter;

#[cfg(not(autodoc_disabled))]
pub(super) use documented::PendingEndpoint;
#[cfg(not(autodoc_disabled))]
pub use documented::{
    ApiMethodRouter, any, any_service, connect, connect_service, delete, delete_service, get,
    get_service, head, head_service, on, on_service, options, options_service, patch,
    patch_service, post, post_service, put, put_service, trace, trace_service,
};

#[cfg(autodoc_disabled)]
pub use super::disabled::routing::{
    ApiMethodRouter, any, any_service, connect, connect_service, delete, delete_service, get,
    get_service, head, head_service, on, on_service, options, options_service, patch,
    patch_service, post, post_service, put, put_service, trace, trace_service,
};

/// A set of methods, for [`on`](crate::routing::on) and [`ApiMethodRouter::on`]: one constant
/// per method, combined with [`or`](Self::or).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MethodFilter {
    axum: AxumMethodFilter,
    methods: u16,
}

impl MethodFilter {
    /// The `CONNECT` method.
    pub const CONNECT: Self = Self::single(AxumMethodFilter::CONNECT, Method::Connect);
    /// The `DELETE` method.
    pub const DELETE: Self = Self::single(AxumMethodFilter::DELETE, Method::Delete);
    /// The `GET` method.
    pub const GET: Self = Self::single(AxumMethodFilter::GET, Method::Get);
    /// The `HEAD` method.
    pub const HEAD: Self = Self::single(AxumMethodFilter::HEAD, Method::Head);
    /// The `OPTIONS` method.
    pub const OPTIONS: Self = Self::single(AxumMethodFilter::OPTIONS, Method::Options);
    /// The `PATCH` method.
    pub const PATCH: Self = Self::single(AxumMethodFilter::PATCH, Method::Patch);
    /// The `POST` method.
    pub const POST: Self = Self::single(AxumMethodFilter::POST, Method::Post);
    /// The `PUT` method.
    pub const PUT: Self = Self::single(AxumMethodFilter::PUT, Method::Put);
    /// The `TRACE` method.
    pub const TRACE: Self = Self::single(AxumMethodFilter::TRACE, Method::Trace);

    /// The methods of both filters.
    #[must_use]
    pub const fn or(self, other: Self) -> Self {
        Self {
            axum: self.axum.or(other.axum),
            methods: self.methods | other.methods,
        }
    }

    pub(crate) const fn of(method: Method) -> Self {
        match method {
            Method::Get => Self::GET,
            Method::Put => Self::PUT,
            Method::Post => Self::POST,
            Method::Delete => Self::DELETE,
            Method::Options => Self::OPTIONS,
            Method::Head => Self::HEAD,
            Method::Patch => Self::PATCH,
            Method::Trace => Self::TRACE,
            Method::Connect => Self::CONNECT,
        }
    }

    #[cfg(not(autodoc_disabled))]
    pub(crate) fn contains(self, method: Method) -> bool {
        self.methods & bit(method) != 0
    }

    #[cfg(not(autodoc_disabled))]
    pub(crate) fn methods(self) -> impl Iterator<Item = Method> {
        Method::ALL
            .into_iter()
            .filter(move |method| self.contains(*method))
    }

    const fn single(axum: AxumMethodFilter, method: Method) -> Self {
        Self {
            axum,
            methods: bit(method),
        }
    }
}

/// The filter that holds only `method`, for a method chosen at run time.
///
/// ```
/// use axum_autodoc::routing::{MethodFilter, on};
/// use axum_autodoc::{ApiRouter, Method};
///
/// async fn list_users() -> &'static str {
///     "[]"
/// }
///
/// let method = Method::parse("GET").unwrap();
/// let users = ApiRouter::<()>::new().route("/users", on(method.into(), list_users));
///
/// assert_eq!(MethodFilter::from(method), MethodFilter::GET);
/// # #[cfg(not(autodoc_disabled))]
/// # {
/// assert!(users.document().paths["/users"].contains_key(&Method::Get));
/// # }
/// ```
impl From<Method> for MethodFilter {
    fn from(method: Method) -> Self {
        Self::of(method)
    }
}

impl From<MethodFilter> for AxumMethodFilter {
    fn from(filter: MethodFilter) -> Self {
        filter.axum
    }
}

const fn bit(method: Method) -> u16 {
    1 << method as u16
}

#[cfg(not(autodoc_disabled))]
mod documented {
    use super::MethodFilter;
    use crate::adapters::inbound::http::{DocContext, DocHandler};
    use crate::domain::Method;
    use axum::extract::Request;
    use axum::handler::Handler;
    use axum::response::IntoResponse;
    use axum::routing::{self, MethodRouter, Route};
    use std::any::type_name;
    use std::convert::Infallible;
    use tower_layer::Layer;
    use tower_service::Service;

    const ANY_DOCUMENTS: [Method; 5] = [
        Method::Get,
        Method::Post,
        Method::Put,
        Method::Patch,
        Method::Delete,
    ];

    /// The handlers of one path by method, shaped like axum's `MethodRouter`, for
    /// [`ApiRouter::route`](crate::ApiRouter::route). Each handler added with a method is
    /// documented as that method's operation; services are served only. The
    /// [`routing`](crate::routing) module shows one built.
    ///
    /// A method router starts empty with [`new`](Self::new) and takes one documented handler a
    /// method, or one for every method in a [`MethodFilter`] with [`on`](Self::on):
    ///
    /// ```
    /// use axum_autodoc::routing::{ApiMethodRouter, MethodFilter};
    /// use axum_autodoc::{ApiRouter, Method};
    ///
    /// async fn user() -> &'static str {
    ///     "Ann"
    /// }
    ///
    /// let users = ApiMethodRouter::<()>::new()
    ///     .get(user)
    ///     .post(user)
    ///     .put(user)
    ///     .patch(user)
    ///     .delete(user)
    ///     .on(MethodFilter::HEAD.or(MethodFilter::OPTIONS), user)
    ///     .trace(user)
    ///     .connect(user);
    ///
    /// let document = ApiRouter::<()>::new().route("/user", users).document();
    /// let item = &document.paths["/user"];
    /// for method in [
    ///     Method::Get,
    ///     Method::Post,
    ///     Method::Put,
    ///     Method::Patch,
    ///     Method::Delete,
    ///     Method::Head,
    ///     Method::Options,
    ///     Method::Trace,
    ///     Method::Connect,
    /// ] {
    ///     assert!(item.contains_key(&method));
    /// }
    /// ```
    ///
    /// A service is served only, so the `*_service` forms and
    /// [`on_service`](Self::on_service) add no operation, and the fallbacks and layers wrap what
    /// is already there:
    ///
    /// ```
    /// use axum::extract::Request;
    /// use axum::middleware::{self, Next};
    /// use axum::response::Response;
    /// use axum::routing::get as serve;
    /// use axum_autodoc::routing::{ApiMethodRouter, MethodFilter};
    /// use axum_autodoc::{ApiRouter, Method};
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// async fn unsupported() -> &'static str {
    ///     "use GET"
    /// }
    ///
    /// async fn log(request: Request, next: Next) -> Response {
    ///     next.run(request).await
    /// }
    ///
    /// let pong = || serve(|| async { "pong" });
    ///
    /// let served = ApiMethodRouter::<()>::new()
    ///     .get_service(pong())
    ///     .post_service(pong())
    ///     .put_service(pong())
    ///     .patch_service(pong())
    ///     .delete_service(pong())
    ///     .head_service(pong())
    ///     .options_service(pong())
    ///     .trace_service(pong())
    ///     .connect_service(pong());
    ///
    /// let filtered = ApiMethodRouter::<()>::new()
    ///     .on_service(MethodFilter::GET.or(MethodFilter::POST), pong());
    ///
    /// let wrapped = ApiMethodRouter::<()>::new()
    ///     .get(list_users)
    ///     .layer(middleware::from_fn(log))
    ///     .route_layer(middleware::from_fn(log))
    ///     .fallback(unsupported);
    ///
    /// let rest = ApiMethodRouter::<()>::new()
    ///     .get(list_users)
    ///     .fallback_service(serve(unsupported));
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .route("/ping", served)
    ///     .route("/filtered", filtered)
    ///     .route("/users", wrapped)
    ///     .route("/teams", rest)
    ///     .document();
    ///
    /// assert!(!document.paths.contains_key("/ping"));
    /// assert!(!document.paths.contains_key("/filtered"));
    /// assert!(document.paths["/users"].contains_key(&Method::Get));
    /// assert!(document.paths["/teams"].contains_key(&Method::Get));
    /// ```
    #[derive(Debug)]
    pub struct ApiMethodRouter<S = ()> {
        pub(in crate::adapters::inbound::http) router: MethodRouter<S>,
        pub(in crate::adapters::inbound::http) endpoints: Vec<PendingEndpoint>,
    }

    #[derive(Debug, Clone, Copy)]
    pub(in crate::adapters::inbound::http) struct PendingEndpoint {
        pub(in crate::adapters::inbound::http) method: Method,
        pub(in crate::adapters::inbound::http) handler: &'static str,
        pub(in crate::adapters::inbound::http) describe: fn(&mut DocContext<'_>),
        from_any: bool,
    }

    impl PendingEndpoint {
        fn new<H, D>(method: Method, from_any: bool) -> Self
        where
            H: DocHandler<D>,
        {
            Self {
                method,
                handler: type_name::<H>(),
                describe: H::describe,
                from_any,
            }
        }

        pub(in crate::adapters::inbound::http) fn operation_handler(&self) -> String {
            if !self.from_any {
                return self.handler.to_string();
            }
            let (path, generics) = self
                .handler
                .split_at(self.handler.find('<').unwrap_or(self.handler.len()));
            format!("{path}_{}{generics}", self.method.as_str())
        }
    }

    fn add_endpoints(
        endpoints: &mut Vec<PendingEndpoint>,
        filter: MethodFilter,
        handler: &'static str,
        describe: fn(&mut DocContext<'_>),
    ) {
        endpoints.retain(|endpoint| !(endpoint.from_any && filter.contains(endpoint.method)));
        endpoints.extend(filter.methods().map(|method| PendingEndpoint {
            method,
            handler,
            describe,
            from_any: false,
        }));
    }

    impl<S: Clone + Send + Sync + 'static> Default for ApiMethodRouter<S> {
        fn default() -> Self {
            Self::new()
        }
    }

    macro_rules! chained_fns {
        ($($name:ident => $filter:ident),* $(,)?) => {
            $(
                #[doc = concat!("Adds `handler` as the documented `", stringify!($filter), "` handler.")]
                #[must_use]
                #[track_caller]
                pub fn $name<H, T, D>(self, handler: H) -> Self
                where
                    H: Handler<T, S> + DocHandler<D>,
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
                #[doc = concat!("Serves `service` for `", stringify!($filter), "` requests, not documented.")]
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
                endpoints: Vec::new(),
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

        /// Adds `handler` as the documented handler of every method in `filter`.
        #[must_use]
        #[track_caller]
        pub fn on<H, T, D>(mut self, filter: MethodFilter, handler: H) -> Self
        where
            H: Handler<T, S> + DocHandler<D>,
            T: 'static,
        {
            self.router = self.router.on(filter.into(), handler);
            add_endpoints(&mut self.endpoints, filter, type_name::<H>(), H::describe);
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

        /// Serves `service` for every method in `filter`, not documented.
        #[must_use]
        #[track_caller]
        pub fn on_service<T>(mut self, filter: MethodFilter, service: T) -> Self
        where
            T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
            T::Response: IntoResponse + 'static,
            T::Future: Send + 'static,
        {
            self.router = self.router.on_service(filter.into(), service);
            self.endpoints
                .retain(|endpoint| !(endpoint.from_any && filter.contains(endpoint.method)));
            self
        }

        /// Serves `service` for the methods no handler takes, as axum's
        /// `MethodRouter::fallback_service`; the methods `any` documented are no longer documented.
        #[must_use]
        pub fn fallback_service<T>(mut self, service: T) -> Self
        where
            T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
            T::Response: IntoResponse + 'static,
            T::Future: Send + 'static,
        {
            self.router = self.router.fallback_service(service);
            self.endpoints.retain(|endpoint| !endpoint.from_any);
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

        /// Serves `handler` for the methods no handler takes, as axum's `MethodRouter::fallback`;
        /// the methods `any` documented are no longer documented.
        #[must_use]
        pub fn fallback<H, T>(mut self, handler: H) -> Self
        where
            H: Handler<T, S>,
            T: 'static,
        {
            self.router = self.router.fallback(handler);
            self.endpoints.retain(|endpoint| !endpoint.from_any);
            self
        }
    }

    macro_rules! top_level_fns {
        ($($name:ident => $filter:ident),* $(,)?) => {
            $(
                #[doc = concat!("A method router whose documented `", stringify!($filter), "` handler is `handler`.")]
                pub fn $name<H, T, D, S>(handler: H) -> ApiMethodRouter<S>
                where
                    H: Handler<T, S> + DocHandler<D>,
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

    /// A method router whose documented handler for every method in `filter` is `handler`.
    ///
    /// The other top-level functions, [`get`], [`post`], [`put`], [`patch`], [`delete`], [`head`],
    /// [`options`], [`trace`] and [`connect`], take one method each:
    ///
    /// ```
    /// use axum_autodoc::routing::{self, MethodFilter};
    /// use axum_autodoc::{ApiRouter, Method};
    ///
    /// async fn user() -> &'static str {
    ///     "Ann"
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .route("/get", routing::get(user))
    ///     .route("/post", routing::post(user))
    ///     .route("/put", routing::put(user))
    ///     .route("/patch", routing::patch(user))
    ///     .route("/delete", routing::delete(user))
    ///     .route("/head", routing::head(user))
    ///     .route("/options", routing::options(user))
    ///     .route("/trace", routing::trace(user))
    ///     .route("/connect", routing::connect(user))
    ///     .route("/on", routing::on(MethodFilter::GET.or(MethodFilter::POST), user))
    ///     .document();
    ///
    /// assert!(document.paths["/get"].contains_key(&Method::Get));
    /// assert!(document.paths["/connect"].contains_key(&Method::Connect));
    /// assert!(document.paths["/on"].contains_key(&Method::Post));
    /// ```
    pub fn on<H, T, D, S>(filter: MethodFilter, handler: H) -> ApiMethodRouter<S>
    where
        H: Handler<T, S> + DocHandler<D>,
        T: 'static,
        S: Clone + Send + Sync + 'static,
    {
        ApiMethodRouter::new().on(filter, handler)
    }

    /// A method router that answers every method with `handler`, documented as the `GET`, `POST`,
    /// `PUT`, `PATCH` and `DELETE` operations; a method added after it takes its own handler.
    pub fn any<H, T, D, S>(handler: H) -> ApiMethodRouter<S>
    where
        H: Handler<T, S> + DocHandler<D>,
        T: 'static,
        S: Clone + Send + Sync + 'static,
    {
        ApiMethodRouter {
            router: routing::any(handler),
            endpoints: ANY_DOCUMENTS
                .into_iter()
                .map(|method| PendingEndpoint::new::<H, D>(method, true))
                .collect(),
        }
    }

    macro_rules! top_level_service_fns {
        ($($name:ident => $filter:ident),* $(,)?) => {
            $(
                #[doc = concat!("A method router that serves `service` for `", stringify!($filter), "` requests, not documented.")]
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

    /// A method router that serves `service` for every method in `filter`, not documented.
    ///
    /// The other top-level service functions, [`get_service`], [`post_service`], [`put_service`],
    /// [`patch_service`], [`delete_service`], [`head_service`], [`options_service`],
    /// [`trace_service`], [`connect_service`] and [`any_service`], take one method each, or every
    /// method:
    ///
    /// ```
    /// use axum::routing::get as serve;
    /// use axum_autodoc::ApiRouter;
    /// use axum_autodoc::routing::{self, MethodFilter};
    ///
    /// let pong = || serve(|| async { "pong" });
    ///
    /// let app: axum::Router = ApiRouter::<()>::new()
    ///     .route("/get", routing::get_service(pong()))
    ///     .route("/post", routing::post_service(pong()))
    ///     .route("/put", routing::put_service(pong()))
    ///     .route("/patch", routing::patch_service(pong()))
    ///     .route("/delete", routing::delete_service(pong()))
    ///     .route("/head", routing::head_service(pong()))
    ///     .route("/options", routing::options_service(pong()))
    ///     .route("/trace", routing::trace_service(pong()))
    ///     .route("/connect", routing::connect_service(pong()))
    ///     .route("/on", routing::on_service(MethodFilter::GET, pong()))
    ///     .route("/any", routing::any_service(pong()))
    ///     .finish(());
    /// ```
    pub fn on_service<T, S>(filter: MethodFilter, service: T) -> ApiMethodRouter<S>
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse + 'static,
        T::Future: Send + 'static,
        S: Clone + Send + Sync + 'static,
    {
        ApiMethodRouter::new().on_service(filter, service)
    }

    /// A method router that serves `service` for every method, not documented.
    pub fn any_service<T, S>(service: T) -> ApiMethodRouter<S>
    where
        T: Service<Request, Error = Infallible> + Clone + Send + Sync + 'static,
        T::Response: IntoResponse + 'static,
        T::Future: Send + 'static,
        S: Clone + Send + Sync + 'static,
    {
        ApiMethodRouter {
            router: routing::any_service(service),
            endpoints: Vec::new(),
        }
    }
}

#[cfg(all(test, not(autodoc_disabled)))]
mod tests {
    use super::*;
    use axum::Json;

    async fn proxy() -> Json<u8> {
        Json(1)
    }

    async fn replace() -> Json<u8> {
        Json(2)
    }

    #[test]
    fn on_replaces_the_methods_any_documented_and_keeps_the_rest() {
        let router =
            any::<_, _, _, ()>(proxy).on(MethodFilter::POST.or(MethodFilter::GET), replace);

        let mut taken: Vec<_> = router
            .endpoints
            .iter()
            .map(|e| (e.method.as_str(), e.handler.ends_with("replace")))
            .collect();
        taken.sort_unstable();

        assert_eq!(
            taken,
            [
                ("delete", false),
                ("get", true),
                ("patch", false),
                ("post", true),
                ("put", false),
            ]
        );
    }
}
