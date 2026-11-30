use crate::adapters::outbound::{to_domain_json, ScalarRenderer, SwaggerRenderer};
use crate::domain::{
    Contact, DocsRenderer, DocumentConfig, EndpointMeta, ExternalDocs, License, Method,
    PathPattern, SecurityScheme, Server, Tag,
};
use serde_json::Value;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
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

    pub(crate) fn renderer(&self) -> Option<Arc<dyn DocsRenderer>> {
        match self {
            Self::Scalar(r) => Some(Arc::new(r.clone())),
            Self::SwaggerUi(r) => Some(Arc::new(r.clone())),
            Self::None => None,
        }
    }
}

impl ScalarRenderer {
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn config(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.configuration.insert(key.to_string(), value.into());
        self
    }
}

impl SwaggerRenderer {
    #[must_use]
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    #[must_use]
    pub fn cdn(mut self, url: &str) -> Self {
        self.cdn = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn option(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.options.insert(key.to_string(), value.into());
        self
    }

    #[must_use]
    pub fn theme(mut self, stylesheet: &str) -> Self {
        self.theme = Some(stylesheet.to_string());
        self
    }

    #[must_use]
    pub fn dark_theme(mut self, stylesheet: &str) -> Self {
        self.dark_theme = Some(stylesheet.to_string());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenApi {
    pub(crate) enabled: bool,
    pub(crate) document: DocumentConfig,
    pub(crate) path: String,
    pub(crate) spec_path: Option<String>,
    pub(crate) provider: Provider,
    pub(crate) client_path: Option<String>,
    pub(crate) export_ts: Option<String>,
    pub(crate) embed_spec: bool,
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
        });
        self
    }

    #[must_use]
    pub fn tag(mut self, name: &str, description: &str) -> Self {
        self.document.tags.push(Tag {
            name: name.to_string(),
            description: Some(description.to_string()),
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

    pub(crate) fn resolved_spec_path(&self) -> String {
        self.spec_path
            .clone()
            .unwrap_or_else(|| format!("{}/json", self.path.trim_end_matches('/')))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Detail(pub(crate) EndpointMeta);

impl Detail {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn summary(mut self, summary: &str) -> Self {
        self.0.summary = Some(summary.to_string());
        self
    }

    #[must_use]
    pub fn description(mut self, description: &str) -> Self {
        self.0.description = Some(description.to_string());
        self
    }

    #[must_use]
    pub fn tag(mut self, tag: &str) -> Self {
        self.0.tags.push(tag.to_string());
        self
    }

    #[must_use]
    pub fn operation_id(mut self, id: &str) -> Self {
        self.0.operation_id = Some(id.to_string());
        self
    }

    #[must_use]
    pub fn deprecated(mut self) -> Self {
        self.0.deprecated = true;
        self
    }

    #[must_use]
    pub fn hide(mut self) -> Self {
        self.0.hidden = true;
        self
    }

    #[must_use]
    pub fn security(mut self, scheme: &str) -> Self {
        self.0.security.push(scheme.to_string());
        self
    }

    #[must_use]
    pub fn response(mut self, status: u16, description: &str) -> Self {
        self.0.responses.retain(|(s, _)| *s != status);
        self.0.responses.push((status, description.to_string()));
        self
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
