use super::json::Json;
use super::primitives::{Method, ParameterLocation, SecurityScheme};
use serde::Serialize;
use std::cell::Cell;
use std::collections::BTreeMap;

pub const OPENAPI_VERSION: &str = "3.2.0";

const EVENT_STREAM: &str = "text/event-stream";

const SEQUENTIAL_JSON: [&str; 3] = [
    "application/jsonl",
    "application/x-ndjson",
    "application/json-seq",
];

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
#[serde(remote = "Self")]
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

impl Serialize for Document {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let _version = ItemSchemaVersion::enter(has_item_schema_field(&self.openapi));
        Document::serialize(self, serializer)
    }
}

thread_local! {
    static ITEM_SCHEMA_FIELD: Cell<bool> = const { Cell::new(false) };
}

struct ItemSchemaVersion {
    outer: bool,
}

impl ItemSchemaVersion {
    fn enter(standard: bool) -> Self {
        Self {
            outer: ITEM_SCHEMA_FIELD.replace(standard),
        }
    }
}

impl Drop for ItemSchemaVersion {
    fn drop(&mut self) {
        ITEM_SCHEMA_FIELD.set(self.outer);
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
    #[serde(serialize_with = "serialize_responses")]
    pub responses: BTreeMap<u16, Response>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
    #[serde(flatten)]
    pub extensions: BTreeMap<String, Json>,
}

fn merge_requirements(
    base: &SecurityRequirement,
    other: &SecurityRequirement,
) -> SecurityRequirement {
    let mut merged = base.clone();
    for (scheme, scopes) in other {
        merged
            .entry(scheme.clone())
            .or_default()
            .extend(scopes.iter().cloned());
    }
    for scopes in merged.values_mut() {
        scopes.sort();
        scopes.dedup();
    }
    merged
}

fn serialize_responses<S: serde::Serializer>(
    responses: &BTreeMap<u16, Response>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = serializer.serialize_map(Some(responses.len()))?;
    for (status, response) in responses {
        if *status == Operation::DEFAULT_STATUS {
            map.serialize_entry("default", response)?;
        } else {
            map.serialize_entry(&status.to_string(), response)?;
        }
    }
    map.end()
}

impl Operation {
    pub const DEFAULT_STATUS: u16 = 0;

    pub fn set_extension(&mut self, name: &str, value: Json) {
        self.extensions.insert(name.to_string(), value);
    }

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
            content: BTreeMap::from([(content_type.to_string(), MediaType::new(schema))]),
        });
    }

    pub fn add_response(&mut self, status: u16, response: Response) {
        self.responses.entry(status).or_insert(response);
    }

    pub fn require_security(&mut self, scheme: &str) {
        let required = SecurityRequirement::from([(scheme.to_string(), Vec::new())]);
        self.require_one_of(&[required]);
    }

    pub fn require_one_of(&mut self, alternatives: &[SecurityRequirement]) {
        if alternatives.iter().all(SecurityRequirement::is_empty) {
            return;
        }
        let current = self
            .security
            .take()
            .filter(|security| !security.is_empty())
            .unwrap_or_else(|| vec![SecurityRequirement::new()]);
        let mut combined: Vec<SecurityRequirement> = current
            .iter()
            .flat_map(|base| {
                alternatives
                    .iter()
                    .map(move |alternative| merge_requirements(base, alternative))
            })
            .collect();
        combined.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
        combined.dedup();
        self.security = Some(combined);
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
            if let Some(item) = &media.item_schema {
                visit(item);
            }
        }
        for media in self.responses.values().flat_map(|r| r.content.values()) {
            visit(&media.schema);
            if let Some(item) = &media.item_schema {
                visit(item);
            }
        }
        for value in self.extensions.values() {
            visit(value);
        }
    }

    pub fn for_each_schema_mut(&mut self, mut visit: impl FnMut(&mut Json)) {
        for parameter in &mut self.parameters {
            visit(&mut parameter.schema);
        }
        if let Some(body) = self.request_body.as_mut() {
            for media in body.content.values_mut() {
                visit(&mut media.schema);
                if let Some(item) = media.item_schema.as_mut() {
                    visit(item);
                }
            }
        }
        for response in self.responses.values_mut() {
            for media in response.content.values_mut() {
                visit(&mut media.schema);
                if let Some(item) = media.item_schema.as_mut() {
                    visit(item);
                }
            }
        }
        for value in self.extensions.values_mut() {
            visit(value);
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

    pub fn cookie(name: &str, schema: Json, required: bool) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Cookie,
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
    #[serde(serialize_with = "serialize_content")]
    pub content: BTreeMap<String, MediaType>,
}

fn has_item_schema_field(version: &str) -> bool {
    let mut parts = version.split('.').map(str::parse::<u32>);
    matches!(
        (parts.next(), parts.next()),
        (Some(Ok(3)), Some(Ok(minor))) if minor >= 2
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemSchemaForm {
    Extension,
    Standard,
    Sequence,
    EventStream,
}

impl ItemSchemaForm {
    fn of(content_type: &str) -> Self {
        match (ITEM_SCHEMA_FIELD.get(), content_type) {
            (false, _) => Self::Extension,
            (true, EVENT_STREAM) => Self::EventStream,
            (true, sequential) if SEQUENTIAL_JSON.contains(&sequential) => Self::Sequence,
            (true, _) => Self::Standard,
        }
    }
}

fn serialize_content<S: serde::Serializer>(
    content: &BTreeMap<String, MediaType>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = serializer.serialize_map(Some(content.len()))?;
    for (content_type, media) in content {
        let form = ItemSchemaForm::of(content_type);
        map.serialize_entry(content_type, &FormedMedia { media, form })?;
    }
    map.end()
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MediaType {
    pub schema: Json,
    pub item_schema: Option<Json>,
}

impl Serialize for MediaType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let form = ItemSchemaForm::Extension;
        FormedMedia { media: self, form }.serialize(serializer)
    }
}

struct FormedMedia<'a> {
    media: &'a MediaType,
    form: ItemSchemaForm,
}

impl Serialize for FormedMedia<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let MediaType {
            schema,
            item_schema,
        } = self.media;
        let mut map = serializer.serialize_map(None)?;
        match (self.form, item_schema) {
            (ItemSchemaForm::EventStream, item) => {
                map.serialize_entry("itemSchema", &event_schema(item.as_ref()))?;
            }
            (ItemSchemaForm::Sequence, Some(item)) => {
                map.serialize_entry("itemSchema", item)?;
            }
            (ItemSchemaForm::Standard, Some(item)) => {
                map.serialize_entry("schema", schema)?;
                map.serialize_entry("itemSchema", item)?;
            }
            (ItemSchemaForm::Extension, Some(item)) => {
                map.serialize_entry("schema", schema)?;
                map.serialize_entry("x-autodoc-item-schema", item)?;
            }
            (_, None) => map.serialize_entry("schema", schema)?,
        }
        map.end()
    }
}

fn event_schema(item: Option<&Json>) -> Json {
    let string = || Json::object([("type", Json::string("string"))]);
    let data = match item {
        Some(item) => Json::object([
            ("type", Json::string("string")),
            ("contentMediaType", Json::string("application/json")),
            ("contentSchema", item.clone()),
        ]),
        None => string(),
    };
    Json::object([
        ("type", Json::string("object")),
        ("required", Json::Array(vec![Json::string("data")])),
        (
            "properties",
            Json::object([
                ("data", data),
                ("event", string()),
                ("id", string()),
                (
                    "retry",
                    Json::object([("type", Json::string("integer")), ("minimum", Json::Int(0))]),
                ),
            ]),
        ),
    ])
}

impl MediaType {
    pub fn new(schema: Json) -> Self {
        Self {
            schema,
            item_schema: None,
        }
    }

    #[must_use]
    pub fn with_item_schema(mut self, item_schema: Json) -> Self {
        self.item_schema = Some(item_schema);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Response {
    pub description: String,
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_content"
    )]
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
            content: BTreeMap::from([(content_type.to_string(), MediaType::new(schema))]),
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
    fn sorts_and_deduplicates_scopes() {
        let alternative = |scopes: &[&str]| {
            SecurityRequirement::from([(
                "oauth".to_string(),
                scopes.iter().map(ToString::to_string).collect(),
            )])
        };
        let mut op = Operation::default();
        op.require_one_of(&[alternative(&["write", "read", "write"])]);
        op.require_one_of(&[alternative(&["read", "read"])]);
        assert_eq!(op.security, Some(vec![alternative(&["read", "write"])]));
        let mut other = Operation::default();
        other.require_one_of(&[alternative(&["b", "a"]), alternative(&["a", "b"])]);
        assert_eq!(other.security, Some(vec![alternative(&["a", "b"])]));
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

    #[test]
    fn serializes_default_response_item_schema_and_extensions() {
        let mut op = Operation::default();
        op.add_response(200, Response::empty("ok"));
        op.add_response(
            Operation::DEFAULT_STATUS,
            Response {
                description: "any".to_string(),
                content: BTreeMap::from([(
                    "text/event-stream".to_string(),
                    MediaType::new(Json::Null).with_item_schema(Json::Bool(true)),
                )]),
            },
        );
        op.set_extension("x-autodoc-websocket", Json::Bool(true));
        let json = serde_json::to_value(&op).unwrap_or_default();
        assert_eq!(json["responses"]["200"]["description"], "ok");
        assert_eq!(
            json["responses"]["default"]["content"]["text/event-stream"]["x-autodoc-item-schema"],
            true
        );
        assert_eq!(json["x-autodoc-websocket"], true);
        let mut seen = 0;
        op.for_each_schema(|_| seen += 1);
        assert_eq!(seen, 3);
    }

    fn streaming_document(version: &str) -> Document {
        let media = |item: bool| MediaType::new(Json::Null).with_item_schema(Json::Bool(item));
        let mut op = Operation::default();
        op.add_response(
            200,
            Response {
                description: "ok".to_string(),
                content: BTreeMap::from([
                    (EVENT_STREAM.to_string(), media(true)),
                    ("application/jsonl".to_string(), media(false)),
                    ("application/x-ndjson".to_string(), media(false)),
                    ("application/json-seq".to_string(), media(false)),
                    ("multipart/mixed".to_string(), media(false)),
                ]),
            },
        );
        let mut document = Document::new(Info::default());
        document.openapi = version.to_string();
        document
            .paths
            .insert("/s".to_string(), BTreeMap::from([(Method::Get, op)]));
        document
    }

    fn content(document: &Document) -> serde_json::Value {
        let json = serde_json::to_value(document).unwrap_or_default();
        json["paths"]["/s"]["get"]["responses"]["200"]["content"].clone()
    }

    #[test]
    fn defaults_to_openapi_3_2_0() {
        assert_eq!(Document::new(Info::default()).openapi, "3.2.0");
    }

    #[test]
    fn uses_the_item_schema_field_from_3_2_on() {
        for version in ["3.2.0", "3.2.1", "3.10.0"] {
            let content = content(&streaming_document(version));
            assert_eq!(
                content["application/jsonl"],
                serde_json::json!({"itemSchema": false}),
                "{version}"
            );
            assert!(content[EVENT_STREAM].get("schema").is_none(), "{version}");
            assert!(
                content[EVENT_STREAM].get("itemSchema").is_some(),
                "{version}"
            );
        }
    }

    #[test]
    fn keeps_the_extension_before_3_2_and_for_unknown_versions() {
        for version in [
            "3.1.0", "3.1.1", "3.0.3", "2.0", "2.2", "4.2.0", "three", "",
        ] {
            let content = content(&streaming_document(version));
            assert_eq!(
                content[EVENT_STREAM],
                serde_json::json!({"schema": null, "x-autodoc-item-schema": true}),
                "{version}"
            );
            assert_eq!(
                content["application/jsonl"],
                serde_json::json!({"schema": null, "x-autodoc-item-schema": false}),
                "{version}"
            );
        }
    }

    #[test]
    fn describes_sequential_json_by_its_item_schema_alone_under_3_2() {
        let content = content(&streaming_document("3.2.0"));
        for sequential in [
            "application/jsonl",
            "application/x-ndjson",
            "application/json-seq",
        ] {
            assert_eq!(
                content[sequential],
                serde_json::json!({"itemSchema": false}),
                "{sequential}"
            );
        }
        assert_eq!(
            content["multipart/mixed"],
            serde_json::json!({"schema": null, "itemSchema": false})
        );
    }

    #[test]
    fn serializes_the_form_of_the_version_set_last() {
        let mut document = streaming_document("3.1.0");
        document.openapi = "3.2.0".to_string();
        assert_eq!(
            content(&document)["application/jsonl"],
            serde_json::json!({"itemSchema": false})
        );
        document.openapi = "3.1.0".to_string();
        assert_eq!(
            content(&document)["application/jsonl"],
            serde_json::json!({"schema": null, "x-autodoc-item-schema": false})
        );
    }

    #[test]
    fn serializes_each_item_schema_form() {
        let content = content(&streaming_document("3.2.0"));
        let event = &content[EVENT_STREAM];
        assert!(event.get("schema").is_none());
        assert_eq!(
            event["itemSchema"]["properties"]["data"],
            serde_json::json!({
                "type": "string",
                "contentMediaType": "application/json",
                "contentSchema": true
            })
        );
        assert_eq!(event["itemSchema"]["required"], serde_json::json!(["data"]));
    }

    #[test]
    fn visits_the_item_schema_of_a_request_body() {
        let mut op = Operation {
            request_body: Some(RequestBody {
                required: true,
                content: BTreeMap::from([(
                    "application/jsonl".to_string(),
                    MediaType::new(Json::Null).with_item_schema(Json::Bool(true)),
                )]),
            }),
            ..Operation::default()
        };
        let mut seen = Vec::new();
        op.for_each_schema(|schema| seen.push(schema.clone()));
        assert_eq!(seen, vec![Json::Null, Json::Bool(true)]);
        op.for_each_schema_mut(|schema| *schema = Json::Bool(false));
        let item = op
            .request_body
            .as_ref()
            .and_then(|body| body.content.get("application/jsonl"))
            .and_then(|media| media.item_schema.clone());
        assert_eq!(item, Some(Json::Bool(false)));
    }
}
