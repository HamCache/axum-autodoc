use super::config::{Detail, OpenApi};
use crate::adapters::inbound::http::routing::method_router;
use crate::domain::{Method, RoutePath};
use axum::handler::Handler;
use axum::Router;
use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FinishError {}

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
    ($($name:ident => $method:ident),* $(,)?) => {
        $(
            #[must_use]
            pub fn $name<H, T>(self, path: &str, handler: H) -> Self
            where
                H: Handler<T, S>,
                T: 'static,
            {
                self.route(Method::$method, path, handler)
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
        get => Get,
        post => Post,
        put => Put,
        patch => Patch,
        delete => Delete,
        head => Head,
        options => Options,
        trace => Trace,
    }

    #[must_use]
    pub fn route<H, T>(mut self, method: Method, path: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        let route = RoutePath::nested(&self.prefix, path);
        self.router = self
            .router
            .route(route.raw(), method_router(method, handler));
        self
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
