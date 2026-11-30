use crate::domain::SecurityScheme;
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScalarRenderer {
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl ScalarRenderer {
    #[must_use]
    pub fn version(self, _version: &str) -> Self {
        self
    }

    #[must_use]
    pub fn cdn(self, _url: &str) -> Self {
        self
    }

    #[must_use]
    pub fn config(self, _key: &str, _value: impl Into<Value>) -> Self {
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SwaggerRenderer {
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl SwaggerRenderer {
    #[must_use]
    pub fn version(self, _version: &str) -> Self {
        self
    }

    #[must_use]
    pub fn cdn(self, _url: &str) -> Self {
        self
    }

    #[must_use]
    pub fn option(self, _key: &str, _value: impl Into<Value>) -> Self {
        self
    }

    #[must_use]
    pub fn theme(self, _stylesheet: &str) -> Self {
        self
    }

    #[must_use]
    pub fn dark_theme(self, _stylesheet: &str) -> Self {
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Provider {
    Scalar(ScalarRenderer),
    SwaggerUi(SwaggerRenderer),
    None,
}

impl Provider {
    pub fn scalar() -> Self {
        Self::Scalar(ScalarRenderer::default())
    }

    pub fn swagger_ui() -> Self {
        Self::SwaggerUi(SwaggerRenderer::default())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenApi {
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
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Detail {
    private: (),
}

#[allow(clippy::unused_self)]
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
    pub fn response(self, _status: u16, _description: &str) -> Self {
        self
    }
}
