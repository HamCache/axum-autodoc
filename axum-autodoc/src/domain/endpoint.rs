use super::document::Operation;
use super::primitives::{Method, SecurityScheme};
use super::route_path::RoutePath;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EndpointMeta {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub operation_id: Option<String>,
    pub deprecated: bool,
    pub hidden: bool,
    pub security: Vec<String>,
    pub responses: Vec<(u16, String)>,
}

impl EndpointMeta {
    pub fn merge(&mut self, other: EndpointMeta) {
        self.summary = other.summary.or(self.summary.take());
        self.description = other.description.or(self.description.take());
        self.operation_id = other.operation_id.or(self.operation_id.take());
        self.deprecated |= other.deprecated;
        self.hidden |= other.hidden;
        for tag in other.tags {
            if !self.tags.contains(&tag) {
                self.tags.push(tag);
            }
        }
        for scheme in other.security {
            if !self.security.contains(&scheme) {
                self.security.push(scheme);
            }
        }
        for (status, description) in other.responses {
            self.responses.retain(|(s, _)| *s != status);
            self.responses.push((status, description));
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub method: Method,
    pub path: RoutePath,
    pub operation: Operation,
    pub handler: Option<String>,
    pub meta: EndpointMeta,
    pub security_schemes: BTreeMap<String, SecurityScheme>,
}

impl Endpoint {
    pub fn new(method: Method, path: RoutePath, operation: Operation) -> Self {
        Self {
            method,
            path,
            operation,
            handler: None,
            meta: EndpointMeta::default(),
            security_schemes: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_prefers_newer_values_and_unions_lists() {
        let mut meta = EndpointMeta {
            summary: Some("old".into()),
            tags: vec!["A".into()],
            ..EndpointMeta::default()
        };
        meta.merge(EndpointMeta {
            summary: Some("new".into()),
            tags: vec!["A".into(), "B".into()],
            hidden: true,
            ..EndpointMeta::default()
        });
        assert_eq!(meta.summary.as_deref(), Some("new"));
        assert_eq!(meta.tags, vec!["A", "B"]);
        assert!(meta.hidden);
    }
}
