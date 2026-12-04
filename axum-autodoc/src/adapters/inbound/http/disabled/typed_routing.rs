use super::router::ApiRouter;
use super::routing::{self, ApiMethodRouter};
use axum::extract::OriginalUri;
use axum::handler::Handler;
use axum::http::uri::PathAndQuery;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::routing::{SecondElementIs, TypedPath};
use std::borrow::Cow;

/// A handler a documented typed route accepts; in the disabled build every handler is one.
#[diagnostic::on_unimplemented(
    message = "this typed handler cannot be documented",
    label = "the typed path, every argument and the return type must be documented",
    note = "the first argument must be a `TypedPath` type, and one other argument or the return type is not documented; the compiler cannot say which",
    note = "document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocTypedHandler<P, Args> {}

impl<F, P, Args> DocTypedHandler<P, Args> for F {}

macro_rules! typed_fns {
    ($($name:ident => $mount:ident),* $(,)?) => {
        $(
            #[doc = concat!("Adds a route at the typed path `P`, as axum-extra's `RouterExt::", stringify!($name), "` does.")]
            #[must_use]
            #[track_caller]
            pub fn $name<H, T, P>(self, handler: H) -> Self
            where
                H: Handler<T, S>,
                T: SecondElementIs<P> + 'static,
                P: TypedPath,
            {
                self.route(P::PATH, routing::$mount(handler))
            }
        )*
    };
}

impl<S: Clone + Send + Sync + 'static> ApiRouter<S> {
    typed_fns! {
        typed_get => get,
        typed_post => post,
        typed_put => put,
        typed_patch => patch,
        typed_delete => delete,
        typed_head => head,
        typed_options => options,
        typed_trace => trace,
        typed_connect => connect,
    }

    /// Adds `method_router` at `path` and a route at the same path with its trailing slash
    /// toggled that redirects there permanently, as axum-extra's `RouterExt::route_with_tsr`
    /// does. The redirect is served only.
    ///
    /// # Panics
    ///
    /// Panics when `path` is `/`, as axum-extra's `route_with_tsr` does.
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
        self.route(path, method_router)
            .route(&twin, routing::any(redirect))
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
