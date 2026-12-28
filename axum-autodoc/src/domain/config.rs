use super::document::{ExternalDocs, Info, Server, Tag};
use super::endpoint::Endpoint;
use super::json::Json;
use super::primitives::{Method, SecurityScheme};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathPattern {
    Exact(String),
    Prefix(String),
}

impl PathPattern {
    pub fn parse(pattern: &str) -> Self {
        match pattern.strip_suffix('*') {
            Some(prefix) => Self::Prefix(prefix.to_string()),
            None => Self::Exact(pattern.to_string()),
        }
    }

    pub fn matches(&self, path: &str) -> bool {
        match self {
            Self::Exact(p) => p == path,
            Self::Prefix(p) => path.starts_with(p.as_str()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exclusion {
    pub paths: Vec<PathPattern>,
    pub methods: Vec<Method>,
    pub tags: Vec<String>,
}

impl Exclusion {
    pub fn excludes(&self, endpoint: &Endpoint) -> bool {
        endpoint.meta.hidden
            || self.excludes_tag(&endpoint.meta.tags)
            || self.excludes_tag(&endpoint.operation.tags)
            || (endpoint.webhook.is_none() && self.excludes_route(endpoint))
    }

    fn excludes_tag(&self, tags: &[String]) -> bool {
        self.tags.iter().any(|tag| tags.contains(tag))
    }

    fn excludes_route(&self, endpoint: &Endpoint) -> bool {
        self.methods.contains(&endpoint.method)
            || self
                .paths
                .iter()
                .any(|p| p.matches(endpoint.path.raw()) || p.matches(endpoint.path.template()))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocumentConfig {
    pub info: Info,
    pub servers: Vec<Server>,
    pub tags: Vec<Tag>,
    pub security_schemes: BTreeMap<String, SecurityScheme>,
    pub security_scheme_descriptions: BTreeMap<String, String>,
    pub exclusion: Exclusion,
    pub openapi_version: Option<String>,
    pub external_docs: Option<ExternalDocs>,
    pub extensions: BTreeMap<String, Json>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Operation, RoutePath};

    fn endpoint(path: &str, method: Method, tags: &[&str]) -> Endpoint {
        let mut e = Endpoint::new(method, RoutePath::parse(path), Operation::default());
        e.meta.tags = tags.iter().map(ToString::to_string).collect();
        e
    }

    #[test]
    fn excludes_by_path_method_tag_and_hidden() {
        let exclusion = Exclusion {
            paths: vec![
                PathPattern::parse("/internal/*"),
                PathPattern::parse("/health"),
            ],
            methods: vec![Method::Options],
            tags: vec!["Admin".into()],
        };
        assert!(exclusion.excludes(&endpoint("/internal/x", Method::Get, &[])));
        assert!(exclusion.excludes(&endpoint("/health", Method::Get, &[])));
        assert!(exclusion.excludes(&endpoint("/users", Method::Options, &[])));
        assert!(exclusion.excludes(&endpoint("/users", Method::Get, &["Admin"])));
        assert!(!exclusion.excludes(&endpoint("/users", Method::Get, &["Users"])));

        let mut hidden = endpoint("/users", Method::Get, &[]);
        hidden.meta.hidden = true;
        assert!(exclusion.excludes(&hidden));
    }
}
