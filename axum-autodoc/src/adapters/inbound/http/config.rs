use super::context::{DocContext, describe_alone};
use super::output::DocOutput;
use crate::adapters::outbound::{ScalarRenderer, Schemas, SwaggerRenderer, to_domain_json};
use crate::domain::{
    Contact, DocsRenderer, DocumentConfig, EndpointMeta, Example, ExternalDocs, Json, License,
    Method, PathPattern, ResponseHeader, SecurityScheme, Server, Tag,
};
use schemars::JsonSchema;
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

    pub(crate) fn renderer(&self) -> Option<Arc<dyn DocsRenderer>> {
        match self {
            Self::Scalar(r) => Some(Arc::new(r.clone())),
            Self::SwaggerUi(r) => Some(Arc::new(r.clone())),
            Self::Custom(r) => Some(Arc::clone(r)),
            Self::None => None,
        }
    }
}

pub(crate) type Transform = Arc<dyn Fn(&mut Value) + Send + Sync>;

#[derive(Clone)]
pub struct OpenApi {
    pub(crate) enabled: bool,
    pub(crate) document: DocumentConfig,
    pub(crate) path: String,
    pub(crate) spec_path: Option<String>,
    pub(crate) provider: Provider,
    pub(crate) client_path: Option<String>,
    pub(crate) export_ts: Option<String>,
    pub(crate) export_spec: Option<String>,
    pub(crate) export_in_release: bool,
    pub(crate) transforms: Vec<Transform>,
    pub(crate) embed_spec: bool,
}

impl std::fmt::Debug for OpenApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenApi")
            .field("enabled", &self.enabled)
            .field("document", &self.document)
            .field("path", &self.path)
            .field("spec_path", &self.spec_path)
            .field("provider", &self.provider)
            .field("client_path", &self.client_path)
            .field("export_ts", &self.export_ts)
            .field("export_spec", &self.export_spec)
            .field("export_in_release", &self.export_in_release)
            .field("transforms", &self.transforms.len())
            .field("embed_spec", &self.embed_spec)
            .finish()
    }
}

impl Default for OpenApi {
    fn default() -> Self {
        Self {
            enabled: true,
            document: DocumentConfig::default(),
            path: "/openapi".to_string(),
            spec_path: None,
            provider: Provider::scalar(),
            client_path: Some("/client.ts".to_string()),
            export_ts: None,
            export_spec: None,
            export_in_release: false,
            transforms: Vec::new(),
            embed_spec: false,
        }
    }
}

impl OpenApi {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn title(mut self, title: &str) -> Self {
        self.document.info.title = title.to_string();
        self
    }

    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.document.info.version = version.to_string();
        self
    }

    #[must_use]
    pub fn description(mut self, description: &str) -> Self {
        self.document.info.description = Some(description.to_string());
        self
    }

    #[must_use]
    pub fn openapi_version(mut self, version: &str) -> Self {
        self.document.openapi_version = Some(version.to_string());
        self
    }

    /// Under 3.0 a single SPDX identifier is also written as a `url` on
    /// spdx.org, so it must be an exact, case-sensitive SPDX id or that url answers 404.
    #[must_use]
    pub fn license(mut self, spdx: &str) -> Self {
        self.document.info.license = Some(License {
            name: spdx.to_string(),
            identifier: Some(spdx.to_string()),
            url: None,
        });
        self
    }

    #[must_use]
    pub fn license_url(mut self, name: &str, url: &str) -> Self {
        self.document.info.license = Some(License {
            name: name.to_string(),
            identifier: None,
            url: Some(url.to_string()),
        });
        self
    }

    #[must_use]
    pub fn terms_of_service(mut self, url: &str) -> Self {
        self.document.info.terms_of_service = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn contact(mut self, name: &str, url: Option<&str>, email: Option<&str>) -> Self {
        self.document.info.contact = Some(Contact {
            name: Some(name.to_string()),
            url: url.map(str::to_string),
            email: email.map(str::to_string),
        });
        self
    }

    #[must_use]
    pub fn external_docs(mut self, url: &str, description: Option<&str>) -> Self {
        self.document.external_docs = Some(ExternalDocs {
            url: url.to_string(),
            description: description.map(str::to_string),
        });
        self
    }

    #[must_use]
    pub fn extension(mut self, name: &str, value: impl Into<Value>) -> Self {
        let key = if name.starts_with("x-") {
            name.to_string()
        } else {
            format!("x-{name}")
        };
        self.document
            .extensions
            .insert(key, to_domain_json(value.into()));
        self
    }

    #[must_use]
    pub fn embed_spec(mut self, embed: bool) -> Self {
        self.embed_spec = embed;
        self
    }

    #[must_use]
    pub fn server(mut self, url: &str) -> Self {
        self.document.servers.push(Server {
            url: url.to_string(),
            description: None,
            name: None,
        });
        self
    }

    #[must_use]
    pub fn tag(mut self, name: &str, description: &str) -> Self {
        self.document.tags.push(Tag {
            name: name.to_string(),
            summary: None,
            description: Some(description.to_string()),
            parent: None,
            kind: None,
        });
        self
    }

    #[must_use]
    pub fn security_scheme(mut self, name: &str, scheme: SecurityScheme) -> Self {
        self.document
            .security_schemes
            .insert(name.to_string(), scheme);
        self
    }

    /// Writes `description` on the scheme registered under `name`.
    ///
    /// For `Http` and `ApiKey` schemes, which carry no description of their own, this is the
    /// only way to set one. For `OAuth2`, `OpenIdConnect` and `MutualTls` the description on
    /// the variant wins and this text fills it only when the variant has none. A `name` with
    /// no registered scheme writes nothing. It applies to schemes an extractor registers
    /// through `DocContext` too, and to every served document version.
    #[must_use]
    pub fn security_scheme_description(mut self, name: &str, description: &str) -> Self {
        self.document
            .security_scheme_descriptions
            .insert(name.to_string(), description.to_string());
        self
    }

    #[must_use]
    pub fn exclude_paths<I, P>(mut self, paths: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<str>,
    {
        self.document
            .exclusion
            .paths
            .extend(paths.into_iter().map(|p| PathPattern::parse(p.as_ref())));
        self
    }

    #[must_use]
    pub fn exclude_methods<I, M>(mut self, methods: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: AsRef<str>,
    {
        self.document.exclusion.methods.extend(
            methods
                .into_iter()
                .filter_map(|m| Method::parse(m.as_ref())),
        );
        self
    }

    #[must_use]
    pub fn exclude_tags<I, T>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self.document
            .exclusion
            .tags
            .extend(tags.into_iter().map(|t| t.as_ref().to_string()));
        self
    }

    #[must_use]
    pub fn path(mut self, path: &str) -> Self {
        self.path = path.to_string();
        self
    }

    #[must_use]
    pub fn spec_path(mut self, path: &str) -> Self {
        self.spec_path = Some(path.to_string());
        self
    }

    #[must_use]
    pub fn provider(mut self, provider: Provider) -> Self {
        self.provider = provider;
        self
    }

    #[must_use]
    pub fn client_path(mut self, path: Option<&str>) -> Self {
        self.client_path = path.map(str::to_string);
        self
    }

    #[must_use]
    pub fn export_ts(mut self, target: &str) -> Self {
        self.export_ts = Some(target.to_string());
        self
    }

    #[must_use]
    pub fn export_spec(mut self, target: &str) -> Self {
        self.export_spec = Some(target.to_string());
        self
    }

    #[must_use]
    pub fn export_in_release(mut self, enabled: bool) -> Self {
        self.export_in_release = enabled;
        self
    }

    #[must_use]
    pub fn transform(mut self, transform: impl Fn(&mut Value) + Send + Sync + 'static) -> Self {
        self.transforms.push(Arc::new(transform));
        self
    }

    pub(crate) fn exports_enabled(&self, debug_build: bool) -> bool {
        debug_build || self.export_in_release
    }

    pub(crate) fn resolved_spec_path(&self) -> String {
        self.spec_path
            .clone()
            .unwrap_or_else(|| format!("{}/json", self.path.trim_end_matches('/')))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Detail {
    pub(crate) meta: EndpointMeta,
    described: Vec<Described>,
}

#[derive(Debug, Clone)]
enum Described {
    Body {
        status: u16,
        describe: fn(&mut DocContext<'_>),
    },
    Header {
        status: u16,
        name: String,
        description: String,
        schema: fn(&mut DocContext<'_>) -> Json,
    },
}

impl PartialEq for Described {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Body { status, describe },
                Self::Body {
                    status: other_status,
                    describe: other_describe,
                },
            ) => status == other_status && std::ptr::fn_addr_eq(*describe, *other_describe),
            (
                Self::Header {
                    status,
                    name,
                    description,
                    schema,
                },
                Self::Header {
                    status: other_status,
                    name: other_name,
                    description: other_description,
                    schema: other_schema,
                },
            ) => {
                status == other_status
                    && name == other_name
                    && description == other_description
                    && std::ptr::fn_addr_eq(*schema, *other_schema)
            }
            _ => false,
        }
    }
}

fn header_schema<T: JsonSchema>(cx: &mut DocContext<'_>) -> Json {
    cx.output_schema::<T>()
}

fn example(value: impl Serialize) -> Option<Example> {
    let value = serde_json::to_value(value).ok()?;
    Some(Example {
        summary: None,
        value: to_domain_json(value),
    })
}

impl Detail {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn summary(mut self, summary: &str) -> Self {
        self.meta.summary = Some(summary.to_string());
        self
    }

    #[must_use]
    pub fn description(mut self, description: &str) -> Self {
        self.meta.description = Some(description.to_string());
        self
    }

    #[must_use]
    pub fn tag(mut self, tag: &str) -> Self {
        self.meta.tags.push(tag.to_string());
        self
    }

    #[must_use]
    pub fn operation_id(mut self, id: &str) -> Self {
        self.meta.operation_id = Some(id.to_string());
        self
    }

    #[must_use]
    pub fn deprecated(mut self) -> Self {
        self.meta.deprecated = true;
        self
    }

    #[must_use]
    pub fn hide(mut self) -> Self {
        self.meta.hidden = true;
        self
    }

    #[must_use]
    pub fn security(mut self, scheme: &str) -> Self {
        self.meta.security.entry(scheme.to_string()).or_default();
        self
    }

    #[must_use]
    pub fn security_scopes<I, T>(mut self, scheme: &str, scopes: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        let scopes = scopes.into_iter().map(|s| s.as_ref().to_string()).collect();
        self.meta.security.insert(scheme.to_string(), scopes);
        self
    }

    #[must_use]
    pub fn response(mut self, status: u16, description: &str) -> Self {
        self.meta.response_mut(status).description = Some(description.to_string());
        self
    }

    #[must_use]
    pub fn response_with<T: DocOutput>(mut self, status: u16, description: &str) -> Self {
        self.meta.response_mut(status).description = Some(description.to_string());
        self.described.push(Described::Body {
            status,
            describe: T::describe,
        });
        self
    }

    #[must_use]
    pub fn response_summary(mut self, status: u16, summary: &str) -> Self {
        self.meta.response_mut(status).summary = Some(summary.to_string());
        self
    }

    #[must_use]
    pub fn response_header<T: JsonSchema>(
        mut self,
        status: u16,
        name: &str,
        description: &str,
    ) -> Self {
        self.described.push(Described::Header {
            status,
            name: name.to_string(),
            description: description.to_string(),
            schema: header_schema::<T>,
        });
        self
    }

    #[must_use]
    pub fn request_example(mut self, name: &str, value: impl Serialize) -> Self {
        if let Some(example) = example(value) {
            self.meta.request_examples.insert(name.to_string(), example);
        }
        self
    }

    #[must_use]
    pub fn response_example(mut self, status: u16, name: &str, value: impl Serialize) -> Self {
        if let Some(example) = example(value) {
            let response = self.meta.response_mut(status);
            response.examples.insert(name.to_string(), example);
        }
        self
    }

    pub(crate) fn resolve(self, schemas: &mut Schemas) -> EndpointMeta {
        let Self {
            mut meta,
            described,
        } = self;
        for entry in described {
            match entry {
                Described::Body { status, describe } => {
                    let ((), operation) = describe_alone(schemas, describe);
                    let (content, headers) = operation
                        .responses
                        .into_iter()
                        .find(|(status, _)| (200..300).contains(status))
                        .map(|(_, response)| (response.content, response.headers))
                        .unwrap_or_default();
                    let response = meta.response_mut(status);
                    response.content = content;
                    for (name, header) in headers {
                        header.insert_into(&mut response.headers, &name);
                    }
                }
                Described::Header {
                    status,
                    name,
                    description,
                    schema,
                } => {
                    let (schema, _) = describe_alone(schemas, schema);
                    let header = ResponseHeader {
                        description: Some(description),
                        required: false,
                        schema,
                    };
                    header.insert_into(&mut meta.response_mut(status).headers, &name);
                }
            }
        }
        meta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_elysia_defaults() {
        let config = OpenApi::new();
        assert_eq!(config.path, "/openapi");
        assert_eq!(config.resolved_spec_path(), "/openapi/json");
        assert!(matches!(config.provider, Provider::Scalar(_)));
        assert!(config.enabled);
    }

    #[test]
    fn spec_path_follows_custom_path() {
        assert_eq!(
            OpenApi::new().path("/docs/").resolved_spec_path(),
            "/docs/json"
        );
        assert_eq!(
            OpenApi::new().spec_path("/spec.json").resolved_spec_path(),
            "/spec.json"
        );
    }

    #[test]
    fn prefixes_extensions_and_sets_metadata() {
        let config = OpenApi::new()
            .extension("logo", "logo.svg")
            .extension("x-team", "core")
            .openapi_version("3.1.0")
            .contact("Team", Some("https://example.com"), None)
            .terms_of_service("https://example.com/terms")
            .external_docs("https://docs.example.com", Some("Guides"));
        let keys: Vec<_> = config.document.extensions.keys().cloned().collect();
        assert_eq!(keys, vec!["x-logo", "x-team"]);
        assert_eq!(config.document.openapi_version.as_deref(), Some("3.1.0"));
        assert!(config.document.info.contact.is_some());
        assert!(config.document.external_docs.is_some());
    }

    #[test]
    fn exports_run_in_debug_builds_and_in_release_only_when_asked() {
        assert!(OpenApi::new().exports_enabled(true));
        assert!(!OpenApi::new().exports_enabled(false));
        assert!(
            OpenApi::new()
                .export_in_release(true)
                .exports_enabled(false)
        );
    }

    #[test]
    fn debug_output_names_custom_provider_and_counts_transforms() {
        struct Plain;
        impl DocsRenderer for Plain {
            fn render(&self, _page: &crate::domain::DocsPage) -> String {
                String::new()
            }
        }
        let config = OpenApi::new()
            .provider(Provider::custom(Plain))
            .transform(|_| {})
            .transform(|_| {});
        let text = format!("{config:?}");
        assert!(text.contains("provider: Custom(..)"), "{text}");
        assert!(text.contains("transforms: 2"), "{text}");
    }

    #[test]
    fn builds_exclusions() {
        let config = OpenApi::new()
            .exclude_paths(["/health", "/internal/*"])
            .exclude_methods(["OPTIONS", "bogus"])
            .exclude_tags(["Admin"]);
        assert_eq!(config.document.exclusion.paths.len(), 2);
        assert_eq!(config.document.exclusion.methods, vec![Method::Options]);
        assert_eq!(config.document.exclusion.tags, vec!["Admin"]);
    }
}
