use crate::adapters::outbound::{ScalarRenderer, SwaggerRenderer};
use crate::domain::{DocsRenderer, SecurityScheme};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

#[derive(Clone)]
#[non_exhaustive]
pub enum Provider {
    Scalar(ScalarRenderer),
    SwaggerUi(SwaggerRenderer),
    Custom(Arc<dyn DocsRenderer>),
    None,
}

impl std::fmt::Debug for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Scalar(renderer) => f.debug_tuple("Scalar").field(renderer).finish(),
            Self::SwaggerUi(renderer) => f.debug_tuple("SwaggerUi").field(renderer).finish(),
            Self::Custom(_) => f.write_str("Custom(..)"),
            Self::None => f.write_str("None"),
        }
    }
}

impl Provider {
    pub fn scalar() -> Self {
        Self::Scalar(ScalarRenderer::default())
    }

    pub fn swagger_ui() -> Self {
        Self::SwaggerUi(SwaggerRenderer::default())
    }

    pub fn custom(renderer: impl DocsRenderer + 'static) -> Self {
        Self::Custom(Arc::new(renderer))
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpenApi {
    #[allow(dead_code)]
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl OpenApi {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn enabled(self, _enabled: bool) -> Self {
        self
    }

    #[must_use]
    pub fn title(self, _title: &str) -> Self {
        self
    }

    #[must_use]
    pub fn version(self, _version: &str) -> Self {
        self
    }

    #[must_use]
    pub fn description(self, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn openapi_version(self, _version: &str) -> Self {
        self
    }

    #[must_use]
    pub fn license(self, _spdx: &str) -> Self {
        self
    }

    #[must_use]
    pub fn license_url(self, _name: &str, _url: &str) -> Self {
        self
    }

    #[must_use]
    pub fn terms_of_service(self, _url: &str) -> Self {
        self
    }

    #[must_use]
    pub fn contact(self, _name: &str, _url: Option<&str>, _email: Option<&str>) -> Self {
        self
    }

    #[must_use]
    pub fn external_docs(self, _url: &str, _description: Option<&str>) -> Self {
        self
    }

    #[must_use]
    pub fn extension(self, _name: &str, _value: impl Into<Value>) -> Self {
        self
    }

    #[must_use]
    pub fn embed_spec(self, _embed: bool) -> Self {
        self
    }

    #[must_use]
    pub fn server(self, _url: &str) -> Self {
        self
    }

    #[must_use]
    pub fn tag(self, _name: &str, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn security_scheme(self, _name: &str, _scheme: SecurityScheme) -> Self {
        self
    }

    #[must_use]
    pub fn security_scheme_description(self, _name: &str, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn exclude_paths<I, P>(self, _paths: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<str>,
    {
        self
    }

    #[must_use]
    pub fn exclude_methods<I, M>(self, _methods: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: AsRef<str>,
    {
        self
    }

    #[must_use]
    pub fn exclude_tags<I, T>(self, _tags: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self
    }

    #[must_use]
    pub fn path(self, _path: &str) -> Self {
        self
    }

    #[must_use]
    pub fn spec_path(self, _path: &str) -> Self {
        self
    }

    #[must_use]
    pub fn provider(self, _provider: Provider) -> Self {
        self
    }

    #[must_use]
    pub fn client_path(self, _path: Option<&str>) -> Self {
        self
    }

    #[must_use]
    pub fn export_ts(self, _target: &str) -> Self {
        self
    }

    #[must_use]
    pub fn export_spec(self, _target: &str) -> Self {
        self
    }

    #[must_use]
    pub fn export_in_release(self, _enabled: bool) -> Self {
        self
    }

    #[must_use]
    pub fn transform(self, _transform: impl Fn(&mut Value) + Send + Sync + 'static) -> Self {
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Detail {
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl Detail {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn summary(self, _summary: &str) -> Self {
        self
    }

    #[must_use]
    pub fn description(self, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn tag(self, _tag: &str) -> Self {
        self
    }

    #[must_use]
    pub fn operation_id(self, _id: &str) -> Self {
        self
    }

    #[must_use]
    pub fn deprecated(self) -> Self {
        self
    }

    #[must_use]
    pub fn hide(self) -> Self {
        self
    }

    #[must_use]
    pub fn security(self, _scheme: &str) -> Self {
        self
    }

    #[must_use]
    pub fn security_scopes<I, T>(self, _scheme: &str, _scopes: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self
    }

    #[must_use]
    pub fn response(self, _status: u16, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn response_with<T: ?Sized>(self, _status: u16, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn response_summary(self, _status: u16, _summary: &str) -> Self {
        self
    }

    #[must_use]
    pub fn response_header<T: ?Sized>(self, _status: u16, _name: &str, _description: &str) -> Self {
        self
    }

    #[must_use]
    pub fn request_example(self, _name: &str, _value: impl Serialize) -> Self {
        self
    }

    #[must_use]
    pub fn response_example(self, _status: u16, _name: &str, _value: impl Serialize) -> Self {
        self
    }
}
