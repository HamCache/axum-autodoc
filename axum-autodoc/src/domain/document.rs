use super::json::Json;
use super::primitives::{Method, ParameterLocation, SecurityScheme};
use serde::Serialize;
use std::collections::BTreeMap;

pub const OPENAPI_VERSION: &str = "3.1.1";

const COMPONENTS_PREFIX: &str = "#/components/schemas/";

pub fn component_name(reference: &str) -> Option<String> {
    let encoded = reference.strip_prefix(COMPONENTS_PREFIX)?;
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut rest = encoded.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        match (byte, tail) {
            (b'%', [high, low, after @ ..]) => {
                let hex = std::str::from_utf8(&[*high, *low]).ok()?.to_string();
                bytes.push(u8::from_str_radix(&hex, 16).ok()?);
                rest = after;
            }
            (b'~', [b'0', after @ ..]) => {
                bytes.push(b'~');
                rest = after;
            }
            (b'~', [b'1', after @ ..]) => {
                bytes.push(b'/');
                rest = after;
            }
            (other, after) => {
                bytes.push(other);
                rest = after;
            }
        }
    }
    String::from_utf8(bytes).ok()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Document {
    pub openapi: String,
    pub info: Info,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<Server>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    pub paths: BTreeMap<String, PathItem>,
    #[serde(skip_serializing_if = "Components::is_empty")]
    pub components: Components,
    #[serde(rename = "externalDocs", skip_serializing_if = "Option::is_none")]
    pub external_docs: Option<ExternalDocs>,
    #[serde(flatten)]
    pub extensions: BTreeMap<String, Json>,
}

impl Document {
    pub fn new(info: Info) -> Self {
        Self {
            openapi: OPENAPI_VERSION.to_string(),
            info,
            servers: Vec::new(),
            tags: Vec::new(),
            paths: BTreeMap::new(),
            components: Components::default(),
            external_docs: None,
            extensions: BTreeMap::new(),
        }
    }

    pub fn operations(&self) -> impl Iterator<Item = (&str, Method, &Operation)> {
        self.paths.iter().flat_map(|(path, item)| {
            item.iter()
                .map(move |(method, op)| (path.as_str(), *method, op))
        })
    }
}

pub type PathItem = BTreeMap<Method, Operation>;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Info {
    pub title: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "termsOfService", skip_serializing_if = "Option::is_none")]
    pub terms_of_service: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Contact {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ExternalDocs {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Default for Info {
    fn default() -> Self {
        Self {
            title: "API".to_string(),
            version: "1.0.0".to_string(),
            description: None,
            terms_of_service: None,
            contact: None,
            license: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct License {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Server {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Tag {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Components {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub schemas: BTreeMap<String, Json>,
    #[serde(rename = "securitySchemes", skip_serializing_if = "BTreeMap::is_empty")]
    pub security_schemes: BTreeMap<String, SecurityScheme>,
}

impl Components {
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty() && self.security_schemes.is_empty()
    }
}

pub type SecurityRequirement = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Operation {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    pub responses: BTreeMap<u16, Response>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
}

impl Operation {
    pub fn add_parameter(&mut self, parameter: Parameter) {
        let exists = self
            .parameters
            .iter()
            .any(|p| p.name == parameter.name && p.location == parameter.location);
        if !exists {
            self.parameters.push(parameter);
        }
    }

    pub fn set_request_body(&mut self, content_type: &str, schema: Json, required: bool) {
        self.request_body = Some(RequestBody {
            required,
            content: BTreeMap::from([(content_type.to_string(), MediaType { schema })]),
        });
    }

    pub fn add_response(&mut self, status: u16, response: Response) {
        self.responses.entry(status).or_insert(response);
    }

    pub fn require_security(&mut self, scheme: &str) {
        let requirement = SecurityRequirement::from([(scheme.to_string(), Vec::new())]);
        let security = self.security.get_or_insert_with(Vec::new);
        if !security.contains(&requirement) {
            security.push(requirement);
        }
    }

    pub fn allow_anonymous(&mut self) {
        let anonymous = SecurityRequirement::new();
        let security = self.security.get_or_insert_with(Vec::new);
        if !security.contains(&anonymous) {
            security.insert(0, anonymous);
        }
    }

    pub fn mark_public(&mut self) {
        self.security.get_or_insert_with(Vec::new);
    }

    pub fn for_each_schema(&self, mut visit: impl FnMut(&Json)) {
        for parameter in &self.parameters {
            visit(&parameter.schema);
        }
        for media in self
            .request_body
            .iter()
            .flat_map(|body| body.content.values())
        {
            visit(&media.schema);
        }
        for media in self.responses.values().flat_map(|r| r.content.values()) {
            visit(&media.schema);
        }
    }

    pub fn for_each_schema_mut(&mut self, mut visit: impl FnMut(&mut Json)) {
        for parameter in &mut self.parameters {
            visit(&mut parameter.schema);
        }
        if let Some(body) = self.request_body.as_mut() {
            for media in body.content.values_mut() {
                visit(&mut media.schema);
            }
        }
        for response in self.responses.values_mut() {
            for media in response.content.values_mut() {
                visit(&mut media.schema);
            }
        }
    }

    pub fn add_tag(&mut self, tag: &str) {
        if !self.tags.iter().any(|t| t == tag) {
            self.tags.push(tag.to_string());
        }
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "in")]
    pub location: ParameterLocation,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub schema: Json,
}

impl Parameter {
    pub fn path(name: &str, schema: Json) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Path,
            required: true,
            description: None,
            schema,
        }
    }

    pub fn header(name: &str, schema: Json, required: bool) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Header,
            required,
            description: None,
            schema,
        }
    }

    #[must_use]
    pub fn describe(mut self, description: &str) -> Self {
        self.description = Some(description.to_string());
        self
    }

    pub fn query(name: &str, schema: Json, required: bool) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Query,
            required,
            description: None,
            schema,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct RequestBody {
    pub required: bool,
    pub content: BTreeMap<String, MediaType>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct MediaType {
    pub schema: Json,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Response {
    pub description: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub content: BTreeMap<String, MediaType>,
}

impl Response {
    pub fn empty(description: &str) -> Self {
        Self {
            description: description.to_string(),
            content: BTreeMap::new(),
        }
    }

    pub fn with_content(description: &str, content_type: &str, schema: Json) -> Self {
        Self {
            description: description.to_string(),
            content: BTreeMap::from([(content_type.to_string(), MediaType { schema })]),
        }
    }

    pub fn schema(&self) -> Option<&Json> {
        self.content.values().next().map(|m| &m.schema)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_component_names() {
        assert_eq!(
            component_name("#/components/schemas/Vec%3Cu8%3E"),
            Some("Vec<u8>".to_string())
        );
        assert_eq!(
            component_name("#/components/schemas/a~1b~0c"),
            Some("a/b~c".to_string())
        );
        assert_eq!(component_name("#/x-autodoc-input/User"), None);
    }

    #[test]
    fn keeps_first_response_for_a_status() {
        let mut op = Operation::default();
        op.add_response(200, Response::empty("first"));
        op.add_response(200, Response::empty("second"));
        assert_eq!(op.responses[&200].description, "first");
    }

    #[test]
    fn deduplicates_parameters_security_and_tags() {
        let mut op = Operation::default();
        op.add_parameter(Parameter::path("id", Json::Null));
        op.add_parameter(Parameter::path("id", Json::Null));
        op.require_security("bearerAuth");
        op.require_security("bearerAuth");
        op.add_tag("Users");
        op.add_tag("Users");
        assert_eq!(op.parameters.len(), 1);
        assert_eq!(op.security.map(|s| s.len()), Some(1));
        assert_eq!(op.tags, vec!["Users"]);
    }
}
