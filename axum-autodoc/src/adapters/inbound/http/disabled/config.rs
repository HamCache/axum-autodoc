use crate::adapters::outbound::{ScalarRenderer, SwaggerRenderer};
use crate::domain::{DocsRenderer, OpenApiVersion, SecurityScheme};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

/// The docs page renderer: which page the docs route serves.
///
/// `Provider::scalar()` is the default. `Provider::None` serves the document and the client but
/// no docs page.
#[derive(Clone)]
#[non_exhaustive]
pub enum Provider {
    /// Scalar's API reference page, pinned to a version the crate tested.
    Scalar(ScalarRenderer),
    /// Swagger UI, pinned to a version the crate tested.
    SwaggerUi(SwaggerRenderer),
    /// A page of your own, drawn by your `DocsRenderer`.
    Custom(Arc<dyn DocsRenderer>),
    /// No docs page: only the spec path and the client are served.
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
    /// Scalar with its default settings.
    pub fn scalar() -> Self {
        Self::Scalar(ScalarRenderer::default())
    }

    /// Swagger UI with its default settings.
    pub fn swagger_ui() -> Self {
        Self::SwaggerUi(SwaggerRenderer::default())
    }

    /// A docs page drawn by `renderer`.
    pub fn custom(renderer: impl DocsRenderer + 'static) -> Self {
        Self::Custom(Arc::new(renderer))
    }
}

/// The disabled build's `OpenApi` configuration: every method keeps its signature and changes
/// nothing, since the disabled build serves no document and no docs routes.
#[derive(Debug, Clone, Default)]
pub struct OpenApi {
    #[allow(dead_code)]
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl OpenApi {
    /// The default configuration, the same as `OpenApi::default()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Switches the docs routes on or off at run time; `true` by default.
    ///
    /// With `false`, `finish` serves only your routes. This is not the disabled build, which leaves
    /// the documentation engine out at compile time.
    #[must_use]
    pub fn enabled(self, _enabled: bool) -> Self {
        self
    }

    /// Sets the document's `info.title`.
    #[must_use]
    pub fn title(self, _title: &str) -> Self {
        self
    }

    /// Sets the document's `info.version`, the version of your API.
    #[must_use]
    pub fn version(self, _version: &str) -> Self {
        self
    }

    /// Sets the document's `info.description`.
    #[must_use]
    pub fn description(self, _description: &str) -> Self {
        self
    }

    /// Sets the `OpenAPI` version the document is written as: 3.2 by default. An older version
    /// changes what is written to fit it.
    #[must_use]
    pub fn spec_version(self, _version: OpenApiVersion) -> Self {
        self
    }

    /// Sets the document's `openapi` field: `3.2.0` by default, or a `3.1.x` or `3.0.x` version,
    /// which changes what is written to fit that version.
    #[deprecated(
        since = "0.3.6",
        note = "use `spec_version(OpenApiVersion::V3_1)`; removed in 0.4.0"
    )]
    #[must_use]
    pub fn openapi_version(self, _version: &str) -> Self {
        self
    }

    /// Sets the document's `info.license` from an SPDX identifier, such as `MIT`.
    #[must_use]
    pub fn license(self, _spdx: &str) -> Self {
        self
    }

    /// Sets the document's `info.license` from a license name and the URL of its text.
    #[must_use]
    pub fn license_url(self, _name: &str, _url: &str) -> Self {
        self
    }

    /// Sets the document's `info.termsOfService` URL.
    #[must_use]
    pub fn terms_of_service(self, _url: &str) -> Self {
        self
    }

    /// Sets the document's `info.contact`.
    #[must_use]
    pub fn contact(self, _name: &str, _url: Option<&str>, _email: Option<&str>) -> Self {
        self
    }

    /// Sets the document's top-level `externalDocs`.
    #[must_use]
    pub fn external_docs(self, _url: &str, _description: Option<&str>) -> Self {
        self
    }

    /// Adds a top-level `x-` field to the document; the `x-` prefix is added when `name` lacks
    /// it.
    #[must_use]
    pub fn extension(self, _name: &str, _value: impl Into<Value>) -> Self {
        self
    }

    /// Puts the document inside the docs page instead of having the page fetch it from the spec
    /// path; `false` by default.
    #[must_use]
    pub fn embed_spec(self, _embed: bool) -> Self {
        self
    }

    /// Adds an entry to the document's `servers`.
    #[must_use]
    pub fn server(self, _url: &str) -> Self {
        self
    }

    /// Adds an entry to the document's `tags`, with its description.
    #[must_use]
    pub fn tag(self, _name: &str, _description: &str) -> Self {
        self
    }

    /// Registers a security scheme under `components.securitySchemes`, for routes that require it
    /// with `Detail::security` or `Detail::security_scopes`.
    #[must_use]
    pub fn security_scheme(self, _name: &str, _scheme: SecurityScheme) -> Self {
        self
    }

    /// Writes `description` on the security scheme registered under `name`.
    #[must_use]
    pub fn security_scheme_description(self, _name: &str, _description: &str) -> Self {
        self
    }

    /// Leaves these paths out of the document: exact paths, or prefixes ending in `*`. The routes
    /// are still served.
    #[must_use]
    pub fn exclude_paths<I, P>(self, _paths: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<str>,
    {
        self
    }

    /// Leaves these methods out of the document, by name (`"OPTIONS"`); a name that is not a
    /// method is ignored. The routes are still served.
    #[must_use]
    pub fn exclude_methods<I, M>(self, _methods: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: AsRef<str>,
    {
        self
    }

    /// Leaves every route carrying one of these tags out of the document. The routes are still
    /// served.
    #[must_use]
    pub fn exclude_tags<I, T>(self, _tags: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self
    }

    /// Sets the docs page path; `/openapi` by default.
    #[must_use]
    pub fn path(self, _path: &str) -> Self {
        self
    }

    /// Sets the spec path, where the document is served as JSON; `{path}/json` by default.
    #[must_use]
    pub fn spec_path(self, _path: &str) -> Self {
        self
    }

    /// Chooses the docs page renderer; [`Provider::scalar`] by default.
    #[must_use]
    pub fn provider(self, _provider: Provider) -> Self {
        self
    }

    /// Sets the path the TypeScript client is served at; `/client.ts` by default, and `None` serves
    /// no client.
    #[must_use]
    pub fn client_path(self, _path: Option<&str>) -> Self {
        self
    }

    /// Writes the TypeScript client to the file `target` when the router is finished, in debug
    /// builds only unless [`export_in_release`](Self::export_in_release) says otherwise.
    #[must_use]
    pub fn export_ts(self, _target: &str) -> Self {
        self
    }

    /// Writes the served document, transforms included, to the file `target` when the router is
    /// finished, in debug builds only unless [`export_in_release`](Self::export_in_release) says
    /// otherwise.
    #[must_use]
    pub fn export_spec(self, _target: &str) -> Self {
        self
    }

    /// Lets both exports run in release builds too; `false` by default.
    #[must_use]
    pub fn export_in_release(self, _enabled: bool) -> Self {
        self
    }

    /// Rewrites the serialized document before it is served, exported or embedded, for what the
    /// crate does not model (webhooks, callbacks, `x-tagGroups`). Several run in the order they are
    /// added. The TypeScript client is rendered before the transforms and does not see them.
    #[must_use]
    pub fn transform(self, _transform: impl Fn(&mut Value) + Send + Sync + 'static) -> Self {
        self
    }
}

/// The disabled build's route details: every method keeps its signature and changes nothing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Detail {
    private: (),
}

#[allow(clippy::unused_self, clippy::needless_pass_by_value)]
impl Detail {
    /// Empty route details, the same as `Detail::default()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the operation's summary.
    #[must_use]
    pub fn summary(self, _summary: &str) -> Self {
        self
    }

    /// Sets the operation's description.
    #[must_use]
    pub fn description(self, _description: &str) -> Self {
        self
    }

    /// Adds a tag to the operation.
    #[must_use]
    pub fn tag(self, _tag: &str) -> Self {
        self
    }

    /// Sets the operation id, which wins over the one derived from the handler name.
    #[must_use]
    pub fn operation_id(self, _id: &str) -> Self {
        self
    }

    /// Marks the operation deprecated.
    #[must_use]
    pub fn deprecated(self) -> Self {
        self
    }

    /// Makes the route a hidden route: served, but left out of the document with every schema only
    /// it uses.
    #[must_use]
    pub fn hide(self) -> Self {
        self
    }

    /// Requires the security scheme registered under `scheme`, with no scopes.
    #[must_use]
    pub fn security(self, _scheme: &str) -> Self {
        self
    }

    /// Requires the security scheme registered under `scheme` with these scopes.
    #[must_use]
    pub fn security_scopes<I, T>(self, _scheme: &str, _scopes: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self
    }

    /// Adds a response for `status`, or sets its description when the route already has one.
    #[must_use]
    pub fn response(self, _status: u16, _description: &str) -> Self {
        self
    }

    /// Adds a response for `status` whose body and headers are those of the success response `T`
    /// documents, with this description.
    #[must_use]
    pub fn response_with<T: ?Sized>(self, _status: u16, _description: &str) -> Self {
        self
    }

    /// Sets the summary of the response for `status`.
    #[must_use]
    pub fn response_summary(self, _status: u16, _summary: &str) -> Self {
        self
    }

    /// Adds a header with `T`'s schema to the response for `status`.
    #[must_use]
    pub fn response_header<T: ?Sized>(self, _status: u16, _name: &str, _description: &str) -> Self {
        self
    }

    /// Adds a named example of the request body; a value that cannot be serialized is skipped.
    #[must_use]
    pub fn request_example(self, _name: &str, _value: impl Serialize) -> Self {
        self
    }

    /// Adds a named example to the response for `status`; a value that cannot be serialized is
    /// skipped.
    #[must_use]
    pub fn response_example(self, _status: u16, _name: &str, _value: impl Serialize) -> Self {
        self
    }
}
