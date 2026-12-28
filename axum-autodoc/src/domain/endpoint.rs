use super::document::{Example, MediaType, Operation, ResponseHeader, SecurityRequirement};
use super::json::Json;
use super::primitives::{Method, SecurityScheme};
use super::route_path::RoutePath;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EndpointMeta {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub operation_id: Option<String>,
    pub deprecated: bool,
    pub hidden: bool,
    pub security: SecurityRequirement,
    pub responses: Vec<ResponseMeta>,
    pub request_examples: BTreeMap<String, Example>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResponseMeta {
    pub status: u16,
    pub description: Option<String>,
    pub summary: Option<String>,
    pub content: BTreeMap<String, MediaType>,
    pub headers: BTreeMap<String, ResponseHeader>,
    pub examples: BTreeMap<String, Example>,
}

impl ResponseMeta {
    pub fn new(status: u16) -> Self {
        Self {
            status,
            description: None,
            summary: None,
            content: BTreeMap::new(),
            headers: BTreeMap::new(),
            examples: BTreeMap::new(),
        }
    }

    fn merge(&mut self, other: ResponseMeta) {
        self.description = other.description.or(self.description.take());
        self.summary = other.summary.or(self.summary.take());
        if !other.content.is_empty() {
            self.content = other.content;
        }
        for (name, header) in other.headers {
            header.insert_into(&mut self.headers, &name);
        }
        self.examples.extend(other.examples);
    }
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
        for (scheme, scopes) in other.security {
            let merged = self.security.entry(scheme).or_default();
            for scope in scopes {
                if !merged.contains(&scope) {
                    merged.push(scope);
                }
            }
        }
        for response in other.responses {
            self.response_mut(response.status).merge(response);
        }
        self.request_examples.extend(other.request_examples);
    }

    pub fn response_mut(&mut self, status: u16) -> &mut ResponseMeta {
        let index = self
            .responses
            .iter()
            .position(|r| r.status == status)
            .unwrap_or_else(|| {
                self.responses.push(ResponseMeta::new(status));
                self.responses.len() - 1
            });
        &mut self.responses[index]
    }

    pub fn for_each_schema_mut(&mut self, mut visit: impl FnMut(&mut Json)) {
        for response in &mut self.responses {
            for header in response.headers.values_mut() {
                visit(&mut header.schema);
            }
            for media in response.content.values_mut() {
                visit(&mut media.schema);
                if let Some(item) = media.item_schema.as_mut() {
                    visit(item);
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub method: Method,
    pub path: RoutePath,
    pub webhook: Option<String>,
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
            webhook: None,
            operation,
            handler: None,
            meta: EndpointMeta::default(),
            security_schemes: BTreeMap::new(),
        }
    }

    pub fn webhook(name: &str, operation: Operation) -> Self {
        Self {
            webhook: Some(name.to_string()),
            ..Self::new(Method::Post, RoutePath::parse("/"), operation)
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
