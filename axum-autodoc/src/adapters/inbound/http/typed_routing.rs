use super::context::DocContext;
use super::input::DocInput;
use super::output::DocOutput;
use super::router::{ApiRouter, Served};
use super::routing::ApiMethodRouter;
use crate::domain::{Endpoint, Json, Method, RoutePath};
use axum::extract::OriginalUri;
use axum::handler::Handler;
use axum::http::uri::PathAndQuery;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{self, MethodRouter};
use axum_extra::routing::{SecondElementIs, TypedPath};
use schemars::JsonSchema;
use std::any::type_name;
use std::borrow::Cow;
use std::future::Future;

/// A handler a documented typed route accepts: its first argument is the typed path `P`, the
/// others are [`DocInput`](crate::DocInput)s and its return type is a
/// [`DocOutput`](crate::DocOutput), as for a [`DocHandler`](crate::DocHandler).
///
/// You never implement it; it shows in a compile error when the path, an argument or the return
/// type cannot describe itself.
///
/// ```
/// use axum::Json;
/// use axum_autodoc::{ApiRouter, Method};
/// use axum_extra::routing::TypedPath;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(TypedPath, Deserialize, JsonSchema)]
/// #[typed_path("/users/{id}")]
/// struct UserPath {
///     id: u32,
/// }
///
/// async fn find_user(UserPath { id }: UserPath) -> Json<u32> {
///     Json(id)
/// }
///
/// let document = ApiRouter::<()>::new().typed_get(find_user).document();
/// assert!(document.paths["/users/{id}"].contains_key(&Method::Get));
/// ```
///
/// Each method has its own `typed_*` function on [`ApiRouter`], and routes added at one typed path
/// share its path item:
///
/// ```
/// use axum::Json;
/// use axum_autodoc::{ApiRouter, Method};
/// use axum_extra::routing::TypedPath;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(TypedPath, Deserialize, JsonSchema)]
/// #[typed_path("/users/{id}")]
/// struct UserPath {
///     id: u32,
/// }
///
/// async fn user(UserPath { id }: UserPath) -> Json<u32> {
///     Json(id)
/// }
///
/// let document = ApiRouter::<()>::new()
///     .typed_get(user)
///     .typed_post(user)
///     .typed_put(user)
///     .typed_patch(user)
///     .typed_delete(user)
///     .typed_head(user)
///     .typed_options(user)
///     .typed_trace(user)
///     .typed_connect(user)
///     .document();
///
/// let item = &document.paths["/users/{id}"];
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
#[diagnostic::on_unimplemented(
    message = "this typed handler cannot be documented",
    label = "the typed path, every argument and the return type must be documented",
    note = "the first argument must be a `TypedPath` type, and one other argument or the return type is not documented; the compiler cannot say which",
    note = "document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocTypedHandler<P, Args> {
    /// Describes the typed path's parameters, the handler's inputs, then its output, into the
    /// operation.
    fn describe(cx: &mut DocContext<'_>);
}

macro_rules! impl_doc_typed_handler {
    ($($arg:ident),*) => {
        impl<F, Fut, R, P, $($arg,)*> DocTypedHandler<P, ($($arg,)*)> for F
        where
            F: Fn(P, $($arg),*) -> Fut,
            Fut: Future<Output = R>,
            R: DocOutput,
            P: JsonSchema,
            $($arg: DocInput,)*
        {
            fn describe(cx: &mut DocContext<'_>) {
                cx.path_params_from::<P>();
                cx.raw_response(
                    400,
                    "text/plain",
                    Json::object([("type", Json::string("string"))]),
                );
                $($arg::describe(cx);)*
                R::describe(cx);
            }
        }
    };
}

impl_doc_typed_handler!();
impl_doc_typed_handler!(A2);
impl_doc_typed_handler!(A2, A3);
impl_doc_typed_handler!(A2, A3, A4);
impl_doc_typed_handler!(A2, A3, A4, A5);
impl_doc_typed_handler!(A2, A3, A4, A5, A6);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14);
impl_doc_typed_handler!(A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15);
impl_doc_typed_handler!(
    A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16
);

macro_rules! typed_fns {
    ($($name:ident => $method:ident, $mount:ident),* $(,)?) => {
        $(
            #[doc = concat!("Adds a documented route at the typed path `P`, as axum-extra's `RouterExt::", stringify!($name), "` does.")]
            ///
            /// The path parameters are documented from `P`, with axum-extra's plain-text 400 for a
            /// path that does not parse. [`DocTypedHandler`] shows each `typed_*` function used.
            #[must_use]
            #[track_caller]
            pub fn $name<H, T, P, D>(self, handler: H) -> Self
            where
                H: Handler<T, S> + DocTypedHandler<P, D>,
                T: SecondElementIs<P> + 'static,
                P: TypedPath,
            {
                self.typed_route::<H, P, D>(Method::$method, routing::$mount(handler))
            }
        )*
    };
}

impl<S: Clone + Send + Sync + 'static> ApiRouter<S> {
    typed_fns! {
        typed_get => Get, get,
        typed_post => Post, post,
        typed_put => Put, put,
        typed_patch => Patch, patch,
        typed_delete => Delete, delete,
        typed_head => Head, head,
        typed_options => Options, options,
        typed_trace => Trace, trace,
        typed_connect => Connect, connect,
    }

    #[track_caller]
    fn typed_route<H, P, D>(mut self, method: Method, mounted: MethodRouter<S>) -> Self
    where
        H: DocTypedHandler<P, D>,
        P: TypedPath,
    {
        let route = RoutePath::nested(&self.scope.prefix, P::PATH);
        let handler = type_name::<H>();
        let mut cx = DocContext::new(method, &route, &mut self.schemas);
        <H as DocTypedHandler<P, D>>::describe(&mut cx);
        let (operation, security_schemes) = cx.finish();

        let mut endpoint = Endpoint::new(method, route.clone(), operation);
        endpoint.handler = Some(handler.to_string());
        endpoint.security_schemes = security_schemes;
        endpoint.meta = self.scope.meta.clone();
        #[cfg(feature = "macros")]
        if let Some(meta) = super::meta::lookup(handler, &mut self.schemas) {
            endpoint.meta.merge(meta);
        }

        self.last = vec![self.endpoints.len()];
        self.endpoints.push(endpoint);
        self.router = self.router.route(route.raw(), mounted);
        self
    }

    /// Adds `method_router` at `path` and a route at the same path with its trailing slash
    /// toggled that redirects there permanently, as axum-extra's `RouterExt::route_with_tsr`
    /// does. The redirect is served only.
    ///
    /// # Panics
    ///
    /// Panics when `path` is `/`, as axum-extra's `route_with_tsr` does.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, routing};
    ///
    /// async fn list_users() -> &'static str {
    ///     "[]"
    /// }
    ///
    /// let api = ApiRouter::<()>::new().route_with_tsr("/users", routing::get(list_users));
    ///
    /// let document = api.document();
    /// assert!(document.paths.contains_key("/users"));
    /// assert!(!document.paths.contains_key("/users/"));
    /// ```
    #[must_use]
    #[track_caller]
    pub fn route_with_tsr(self, path: &str, method_router: ApiMethodRouter<S>) -> Self {
        assert!(
            path != "/",
            "Cannot add a trailing slash redirect route for `/`"
        );
        let twin = path
            .strip_suffix('/')
            .map_or_else(|| format!("{path}/"), str::to_string);
        let mut documented = self.route(path, method_router);
        let route = RoutePath::nested(&documented.scope.prefix, &twin);
        documented.router = documented.router.route(route.raw(), routing::any(redirect));
        documented.served.push(Served::Path(route));
        documented
    }
}

async fn redirect(OriginalUri(uri): OriginalUri) -> Response {
    let toggled = map_path(uri, |path| {
        path.strip_suffix('/')
            .map_or_else(|| Cow::Owned(format!("{path}/")), Cow::Borrowed)
    });
    match toggled {
        Some(uri) => Redirect::permanent(&uri.to_string()).into_response(),
        None => StatusCode::BAD_REQUEST.into_response(),
    }
}

fn map_path(uri: Uri, map: impl FnOnce(&str) -> Cow<'_, str>) -> Option<Uri> {
    let mut parts = uri.into_parts();
    let current = parts.path_and_query.as_ref()?;
    let path = map(current.path());
    let rebuilt = match current.query() {
        Some(query) => format!("{path}?{query}"),
        None => path.into_owned(),
    };
    parts.path_and_query = Some(rebuilt.parse::<PathAndQuery>().ok()?);
    Uri::from_parts(parts).ok()
}
