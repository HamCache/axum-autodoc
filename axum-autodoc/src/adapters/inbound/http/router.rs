use super::config::{Detail, OpenApi};
use super::context::DocContext;
use super::handler::DocHandler;
use super::routing::method_router;
use crate::adapters::outbound::{FsArtifactWriter, JsonSpecSerializer, Schemas};
use crate::application::{DocumentService, ExportClientError, PublishService};
use crate::domain::{
    ClientRenderer, Document, Endpoint, EndpointMeta, Method, RoutePath, SerializeError,
};
use axum::body::Bytes;
use axum::handler::Handler;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::routing::{self, MethodRouter};
use axum::Router;
use std::any::type_name;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FinishError {
    #[error(transparent)]
    Serialize(#[from] SerializeError),
    #[error(transparent)]
    Export(#[from] ExportClientError),
}

#[derive(Debug, Clone, Default)]
struct Scope {
    prefix: String,
    meta: EndpointMeta,
}

#[derive(Debug)]
pub struct ApiRouter<S = ()> {
    router: Router<S>,
    schemas: Schemas,
    endpoints: Vec<Endpoint>,
    last: Vec<usize>,
    openapi: OpenApi,
    scope: Scope,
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
            pub fn $name<H, T, D>(self, path: &str, handler: H) -> Self
            where
                H: Handler<T, S> + DocHandler<D>,
                T: 'static,
            {
                self.route(Method::$method, path, handler)
            }
        )*
    };
}

impl<S: Clone + Send + Sync + 'static> ApiRouter<S> {
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            schemas: Schemas::new(),
            endpoints: Vec::new(),
            last: Vec::new(),
            openapi: OpenApi::default(),
            scope: Scope::default(),
        }
    }

    #[must_use]
    pub fn openapi(mut self, openapi: OpenApi) -> Self {
        self.openapi = openapi;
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
    pub fn route<H, T, D>(mut self, method: Method, path: &str, handler: H) -> Self
    where
        H: Handler<T, S> + DocHandler<D>,
        T: 'static,
    {
        let route = RoutePath::nested(&self.scope.prefix, path);
        let mut cx = DocContext::new(method, &route, &mut self.schemas);
        H::describe(&mut cx);
        let (operation, security_schemes) = cx.finish();

        let handler_name = type_name::<H>();
        let mut endpoint = Endpoint::new(method, route.clone(), operation);
        endpoint.handler = Some(handler_name.to_string());
        endpoint.security_schemes = security_schemes;
        endpoint.meta = self.scope.meta.clone();
        #[cfg(feature = "macros")]
        if let Some(meta) = super::meta::lookup(handler_name) {
            endpoint.meta.merge(meta);
        }

        self.last = vec![self.endpoints.len()];
        self.endpoints.push(endpoint);
        self.router = self
            .router
            .route(route.raw(), method_router(method, handler));
        self
    }

    #[must_use]
    pub fn detail(mut self, detail: &Detail) -> Self {
        for index in &self.last {
            if let Some(endpoint) = self.endpoints.get_mut(*index) {
                endpoint.meta.merge(detail.0.clone());
            }
        }
        self
    }

    #[must_use]
    pub fn tag(mut self, tag: &str) -> Self {
        self.scope.meta.merge(EndpointMeta {
            tags: vec![tag.to_string()],
            ..EndpointMeta::default()
        });
        self
    }

    #[must_use]
    pub fn guard(mut self, detail: Detail) -> Self {
        self.scope.meta.merge(detail.0);
        self
    }

    #[must_use]
    pub fn group(mut self, prefix: &str, build: impl FnOnce(Self) -> Self) -> Self {
        let outer = self.scope.clone();
        self.scope.prefix = RoutePath::nested(&outer.prefix, prefix).raw().to_string();
        let start = self.endpoints.len();
        let mut inner = build(self);
        inner.scope = outer;
        inner.last = (start..inner.endpoints.len()).collect();
        inner
    }

    #[must_use]
    pub fn map_router(mut self, map: impl FnOnce(Router<S>) -> Router<S>) -> Self {
        self.router = map(self.router);
        self
    }

    pub fn document(&self) -> Document {
        let registry = self.schemas.registry();
        let mut endpoints = self.endpoints.clone();
        for endpoint in &mut endpoints {
            endpoint
                .operation
                .for_each_schema_mut(|schema| registry.rewrite(schema));
        }
        DocumentService::new(self.openapi.document.clone())
            .assemble(endpoints, registry.into_components())
    }

    pub fn finish(self, state: S) -> Router {
        let (router, outcome) = self.build(state);
        if let Err(error) = outcome {
            eprintln!("axum-autodoc: {error}");
        }
        router
    }

    pub fn try_finish(self, state: S) -> Result<Router, FinishError> {
        let (router, outcome) = self.build(state);
        outcome.map(|()| router)
    }

    #[cfg(feature = "test-client")]
    pub fn test_client(self, state: S) -> super::test_client::TestClient {
        let routes = self
            .document()
            .operations()
            .map(|(path, method, operation)| {
                super::test_client::TestRoute::new(
                    method.as_str(),
                    path,
                    operation.responses.keys().copied(),
                )
            })
            .collect();
        super::test_client::TestClient::new(self.finish(state), routes)
    }

    fn build(self, state: S) -> (Router, Result<(), FinishError>) {
        if !self.openapi.enabled {
            return (self.router.with_state(state), Ok(()));
        }
        let document = self.document();
        let publish = PublishService::new(
            Arc::new(JsonSpecSerializer),
            self.openapi.provider.renderer(),
            client_renderer(),
            Arc::new(FsArtifactWriter),
        );
        let mut router = self.router;
        let spec_path = self.openapi.resolved_spec_path();
        let spec = match publish.spec(&document) {
            Ok(spec) => spec,
            Err(error) => return (router.with_state(state), Err(error.into())),
        };
        router = router.route(&spec_path, static_text(spec, "application/json"));

        if let Some(page) = publish.docs_page(&document, &spec_path, self.openapi.embed_spec) {
            router = router.route(
                &self.openapi.path,
                static_text(page, "text/html; charset=utf-8"),
            );
        }

        if let (Some(path), Ok(client)) = (&self.openapi.client_path, publish.client(&document)) {
            router = router.route(path, static_text(client, "text/plain; charset=utf-8"));
        }

        let outcome = match &self.openapi.export_ts {
            Some(target) if cfg!(debug_assertions) => publish
                .export_client(&document, target)
                .map_err(FinishError::from),
            Some(_) | None => Ok(()),
        };
        (router.with_state(state), outcome)
    }
}

fn static_text<S: Clone + Send + Sync + 'static>(
    body: String,
    content_type: &'static str,
) -> MethodRouter<S> {
    let body = Bytes::from(body);
    routing::get(move || {
        let body = body.clone();
        async move { ([(CONTENT_TYPE, content_type)], body).into_response() }
    })
}

#[cfg(feature = "ts")]
#[allow(clippy::unnecessary_wraps)]
fn client_renderer() -> Option<Arc<dyn ClientRenderer>> {
    Some(Arc::new(crate::adapters::outbound::TypeScriptRenderer))
}

#[cfg(not(feature = "ts"))]
#[allow(clippy::unnecessary_wraps)]
fn client_renderer() -> Option<Arc<dyn ClientRenderer>> {
    None
}
