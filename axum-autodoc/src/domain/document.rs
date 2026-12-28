use super::json::Json;
use super::primitives::{Method, OAuthFlows, ParameterLocation, SecurityScheme};
use serde::Serialize;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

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

/// The `OpenAPI` document assembled from the documented routes.
///
/// It serializes with `serde_json`, shaped by `openapi`: `OpenAPI` 3.2.0 by default, 3.1.x or 3.0.x when set. A field that a version has no place for is left out of that version's output.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(remote = "Self")]
#[non_exhaustive]
pub struct Document {
    /// The `OpenAPI` version the document is written as, `3.2.0` unless `OpenApi` was given another version.
    pub openapi: String,
    /// The document's own URL, written as `$self`. Written only in a 3.2 document.
    #[serde(rename = "$self", skip_serializing_if = "skip_self_url")]
    pub self_url: Option<String>,
    /// The API's title, version and other facts.
    pub info: Info,
    /// The servers the API is served from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<Server>,
    /// The tags the document describes, in the order they are written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    /// The operations of each path, keyed by the path template, for example `/users/{id}`.
    #[serde(serialize_with = "serialize_paths")]
    pub paths: BTreeMap<String, PathItem>,
    /// The requests the API sends to its users' servers, keyed by the name given to
    /// `ApiRouter::webhook`. Written in a 3.1 or 3.2 document; 3.0 has no place for them.
    #[serde(
        skip_serializing_if = "skip_webhooks",
        serialize_with = "serialize_paths"
    )]
    pub webhooks: BTreeMap<String, PathItem>,
    /// The schemas and security schemes the operations refer to by name.
    #[serde(skip_serializing_if = "Components::is_empty")]
    pub components: Components,
    #[serde(
        skip_serializing_if = "skip_security",
        serialize_with = "serialize_security_requirements"
    )]
    pub(crate) security: Option<Vec<SecurityRequirement>>,
    /// A link to documentation outside the document.
    #[serde(rename = "externalDocs", skip_serializing_if = "Option::is_none")]
    pub external_docs: Option<ExternalDocs>,
    /// Extension fields written at the top level of the document, keyed by their `x-` names.
    #[serde(flatten)]
    pub extensions: BTreeMap<String, Json>,
}

impl Document {
    /// A document for `info` at `OpenAPI` 3.2.0, with no servers, tags, paths or components.
    pub fn new(info: Info) -> Self {
        Self {
            openapi: OPENAPI_VERSION.to_string(),
            self_url: None,
            info,
            servers: Vec::new(),
            tags: Vec::new(),
            paths: BTreeMap::new(),
            webhooks: BTreeMap::new(),
            components: Components::default(),
            security: None,
            external_docs: None,
            extensions: BTreeMap::new(),
        }
    }

    fn unwritable_schemes(&self, version: Option<Version>) -> BTreeSet<String> {
        if version.is_some_and(has_mutual_tls_scheme) {
            return BTreeSet::new();
        }
        self.components
            .security_schemes
            .iter()
            .filter(|(_, scheme)| matches!(scheme, SecurityScheme::MutualTls { .. }))
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Every operation with its path and method, in path order and then method order. Webhooks are
    /// not among them; read [`webhooks`](Self::webhooks).
    ///
    /// ```
    /// use axum::Json;
    /// use axum_autodoc::{ApiRouter, Method};
    /// use schemars::JsonSchema;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize, JsonSchema)]
    /// struct User {
    ///     id: u32,
    ///     name: String,
    /// }
    ///
    /// async fn list_users() -> Json<Vec<User>> {
    ///     Json(Vec::new())
    /// }
    ///
    /// async fn create_user(Json(user): Json<serde_json::Value>) -> Json<serde_json::Value> {
    ///     Json(user)
    /// }
    ///
    /// let document = ApiRouter::<()>::new()
    ///     .get("/users", list_users)
    ///     .post("/users", create_user)
    ///     .document();
    ///
    /// let routes: Vec<(&str, Method)> = document
    ///     .operations()
    ///     .map(|(path, method, _operation)| (path, method))
    ///     .collect();
    /// assert_eq!(routes, [("/users", Method::Get), ("/users", Method::Post)]);
    /// ```
    pub fn operations(&self) -> impl Iterator<Item = (&str, Method, &Operation)> {
        self.paths.iter().flat_map(|(path, item)| {
            item.iter()
                .map(move |(method, op)| (path.as_str(), *method, op))
        })
    }
}

impl Serialize for Document {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let version = Version::parse(&self.openapi);
        let _version = SerializedVersion::enter(version, self.unwritable_schemes(version));
        Document::serialize(self, serializer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Version {
    major: u32,
    minor: u32,
}

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(str::parse::<u32>);
        match (parts.next(), parts.next()) {
            (Some(Ok(major)), Some(Ok(minor))) => Some(Self { major, minor }),
            _ => None,
        }
    }

    fn is_3_0(self) -> bool {
        self.major == 3 && self.minor == 0
    }

    fn is_3_1_or_later(self) -> bool {
        self.major == 3 && self.minor >= 1
    }

    fn is_3_2_or_later(self) -> bool {
        self.major == 3 && self.minor >= 2
    }
}

fn writes_openapi_3_0_schemas(version: Version) -> bool {
    version.is_3_0()
}

fn has_license_identifier(version: Version) -> bool {
    !version.is_3_0()
}

fn has_item_schema_field(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_cookie_style(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_self_url(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_server_name(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_tag_hierarchy(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_response_summary(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_additional_operations(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_webhooks(version: Version) -> bool {
    version.is_3_1_or_later()
}

fn has_device_authorization(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_security_scheme_deprecated(version: Version) -> bool {
    version.is_3_2_or_later()
}

fn has_mutual_tls_scheme(version: Version) -> bool {
    version.is_3_1_or_later()
}

fn has_oauth2_metadata_url(version: Version) -> bool {
    version.is_3_2_or_later()
}

thread_local! {
    static SERIALIZED_VERSION: Cell<Option<Version>> = const { Cell::new(None) };
    static UNWRITABLE_SCHEMES: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

fn writes(rule: fn(Version) -> bool) -> bool {
    SERIALIZED_VERSION.get().is_some_and(rule)
}

struct SerializedVersion {
    outer: Option<Version>,
    outer_unwritable: BTreeSet<String>,
}

impl SerializedVersion {
    fn enter(version: Option<Version>, unwritable: BTreeSet<String>) -> Self {
        Self {
            outer: SERIALIZED_VERSION.replace(version),
            outer_unwritable: UNWRITABLE_SCHEMES.replace(unwritable),
        }
    }
}

impl Drop for SerializedVersion {
    fn drop(&mut self) {
        SERIALIZED_VERSION.set(self.outer);
        UNWRITABLE_SCHEMES.replace(std::mem::take(&mut self.outer_unwritable));
    }
}

struct SchemasOf<'a>(&'a BTreeMap<String, Json>);

impl Serialize for SchemasOf<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, schema) in self.0 {
            map.serialize_entry(name, &SchemaOf(schema))?;
        }
        map.end()
    }
}

struct SchemaOf<'a>(&'a Json);

impl Serialize for SchemaOf<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if writes(writes_openapi_3_0_schemas) {
            self.0.downgraded_to_openapi_3_0().serialize(serializer)
        } else {
            self.0.serialize(serializer)
        }
    }
}

fn serialize_schema<S: serde::Serializer>(schema: &Json, serializer: S) -> Result<S::Ok, S::Error> {
    SchemaOf(schema).serialize(serializer)
}

fn skip_license_identifier(identifier: Option<&str>) -> bool {
    identifier.is_none() || !writes(has_license_identifier)
}

fn skip_webhooks(webhooks: &BTreeMap<String, PathItem>) -> bool {
    webhooks.is_empty() || !writes(has_webhooks)
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to skip_serializing_if by reference"
)]
fn skip_self_url(url: &Option<String>) -> bool {
    url.is_none() || !writes(has_self_url)
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to skip_serializing_if by reference"
)]
fn skip_server_name(name: &Option<String>) -> bool {
    name.is_none() || !writes(has_server_name)
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to skip_serializing_if by reference"
)]
fn skip_tag_hierarchy_field(value: &Option<String>) -> bool {
    value.is_none() || !writes(has_tag_hierarchy)
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to skip_serializing_if by reference"
)]
fn skip_response_summary(summary: &Option<String>) -> bool {
    summary.is_none() || !writes(has_response_summary)
}

/// The operations of one path, by method.
pub type PathItem = BTreeMap<Method, Operation>;

fn serialize_paths<S: serde::Serializer>(
    paths: &BTreeMap<String, PathItem>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut map = serializer.serialize_map(Some(paths.len()))?;
    for (path, item) in paths {
        map.serialize_entry(path, &VersionedPathItem(item))?;
    }
    map.end()
}

fn is_additional_operation(method: Method) -> bool {
    method == Method::Connect
}

struct VersionedPathItem<'a>(&'a PathItem);

impl Serialize for VersionedPathItem<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let (additional, fixed): (Vec<_>, Vec<_>) = self
            .0
            .iter()
            .partition(|(method, _)| is_additional_operation(**method));
        let mut map = serializer.serialize_map(None)?;
        for (method, operation) in fixed {
            map.serialize_entry(method.as_str(), operation)?;
        }
        if !additional.is_empty() && writes(has_additional_operations) {
            let additional: BTreeMap<String, &Operation> = additional
                .into_iter()
                .map(|(method, operation)| (method.as_str().to_ascii_uppercase(), operation))
                .collect();
            map.serialize_entry("additionalOperations", &additional)?;
        }
        map.end()
    }
}

/// The API's title, version and descriptive facts. `Info::default()` is the title `API` at version `1.0.0`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Info {
    /// The API's title.
    pub title: String,
    /// The API's version, which is not the `OpenAPI` version.
    pub version: String,
    /// A description of the API. `CommonMark` is allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A URL of the API's terms of service.
    #[serde(rename = "termsOfService", skip_serializing_if = "Option::is_none")]
    pub terms_of_service: Option<String>,
    /// Who to contact about the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    /// The API's license.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
}

/// Contact details for the API.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Contact {
    /// The contact's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A URL of the contact's page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The contact's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// A link to documentation outside the document.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ExternalDocs {
    /// The documentation's URL.
    pub url: String,
    /// A description of the documentation.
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

/// The API's license.
///
/// A 3.1 or later document writes `identifier` as given. A 3.0 document has no identifier field, so it writes `url` instead, filling it with the SPDX page of a single SPDX identifier when no `url` is set.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct License {
    /// The license's name.
    pub name: String,
    /// An SPDX license identifier or expression.
    pub identifier: Option<String>,
    /// A URL of the license text.
    pub url: Option<String>,
}

#[derive(Serialize)]
struct LicenseOut<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
}

fn is_single_spdx_id(identifier: &str) -> bool {
    !identifier.is_empty()
        && !identifier.contains([' ', '(', ')'])
        && !identifier.starts_with("LicenseRef-")
        && !identifier.starts_with("DocumentRef-")
}

impl Serialize for License {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let identifier = self
            .identifier
            .as_deref()
            .filter(|_| !skip_license_identifier(self.identifier.as_deref()));
        let spdx_url = || {
            self.identifier
                .as_deref()
                .filter(|id| is_single_spdx_id(id))
                .filter(|_| writes(writes_openapi_3_0_schemas))
                .map(|id| format!("https://spdx.org/licenses/{id}.html"))
        };
        LicenseOut {
            name: &self.name,
            identifier,
            url: self.url.clone().or_else(spdx_url),
        }
        .serialize(serializer)
    }
}

/// A server the API is served from.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Server {
    /// The server's URL.
    pub url: String,
    /// A description of the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A name for the server. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "skip_server_name")]
    pub name: Option<String>,
}

/// A tag the document describes. Operations refer to it by `name`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Tag {
    /// The tag's name, as operations list it.
    pub name: String,
    /// A short summary of the tag. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "skip_tag_hierarchy_field")]
    pub summary: Option<String>,
    /// A description of the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The name of the tag this one sits under. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "skip_tag_hierarchy_field")]
    pub parent: Option<String>,
    /// What kind of tag this is, such as `nav` or `badge`. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "skip_tag_hierarchy_field")]
    pub kind: Option<String>,
}

/// The reusable parts of the document that operations refer to by name.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Components {
    /// The schemas, by component name: what `#/components/schemas/{name}` points to.
    pub schemas: BTreeMap<String, Json>,
    /// The security schemes, by name.
    pub security_schemes: BTreeMap<String, SecurityScheme>,
    /// A description for a security scheme, by scheme name, written into the scheme when it has none of its own. Written for OAuth 2.0, `OpenID` Connect, mutual TLS and the HTTP and API key schemes.
    pub security_scheme_descriptions: BTreeMap<String, String>,
}

impl Components {
    /// Whether the components hold no schemas and no security schemes. A document leaves an empty `components` out.
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty() && self.security_schemes.is_empty()
    }

    fn written_security_schemes(&self) -> BTreeMap<&str, WrittenScheme<'_>> {
        self.security_schemes
            .iter()
            .filter(|(_, scheme)| {
                writes(has_mutual_tls_scheme) || !matches!(scheme, SecurityScheme::MutualTls { .. })
            })
            .map(|(name, scheme)| {
                let described = self.security_scheme_descriptions.get(name);
                (name.as_str(), WrittenScheme::new(scheme, described))
            })
            .collect()
    }
}

impl Serialize for Components {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let schemes = self.written_security_schemes();
        let mut map = serializer.serialize_map(None)?;
        if !self.schemas.is_empty() {
            map.serialize_entry("schemas", &SchemasOf(&self.schemas))?;
        }
        if !schemes.is_empty() {
            map.serialize_entry("securitySchemes", &schemes)?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct WrittenScheme<'a> {
    #[serde(flatten)]
    scheme: Cow<'a, SecurityScheme>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'a str>,
}

impl<'a> WrittenScheme<'a> {
    fn new(scheme: &'a SecurityScheme, described: Option<&'a String>) -> Self {
        let (scheme, description) = match scheme {
            SecurityScheme::Http { .. } | SecurityScheme::ApiKey { .. } => {
                (Cow::Borrowed(scheme), described.map(String::as_str))
            }
            other => (scheme_for_version(other, described), None),
        };
        Self {
            scheme,
            description,
        }
    }
}

fn scheme_for_version<'a>(
    scheme: &'a SecurityScheme,
    described: Option<&String>,
) -> Cow<'a, SecurityScheme> {
    let fill = |own: &Option<String>| own.clone().or_else(|| described.cloned());
    match scheme {
        SecurityScheme::OAuth2 {
            flows,
            description,
            deprecated,
            oauth2_metadata_url,
        } => Cow::Owned(SecurityScheme::OAuth2 {
            flows: OAuthFlows {
                device_authorization: flows
                    .device_authorization
                    .clone()
                    .filter(|_| writes(has_device_authorization)),
                ..flows.clone()
            },
            description: fill(description),
            deprecated: *deprecated && writes(has_security_scheme_deprecated),
            oauth2_metadata_url: oauth2_metadata_url
                .clone()
                .filter(|_| writes(has_oauth2_metadata_url)),
        }),
        SecurityScheme::OpenIdConnect { url, description } => {
            Cow::Owned(SecurityScheme::OpenIdConnect {
                url: url.clone(),
                description: fill(description),
            })
        }
        SecurityScheme::MutualTls { description } => Cow::Owned(SecurityScheme::MutualTls {
            description: fill(description),
        }),
        other => Cow::Borrowed(other),
    }
}

/// One security requirement: scheme names mapped to the scopes each needs, every scheme in the map being needed together.
pub type SecurityRequirement = BTreeMap<String, Vec<String>>;

/// The document's entry for one route and method: parameters, body, responses, security, operation id, summary and tags.
///
/// Read one from the document a router assembles, for example in a test:
///
/// ```
/// use axum::Json;
/// use axum::extract::Path;
/// use axum_autodoc::{ApiRouter, Method};
/// use schemars::JsonSchema;
/// use serde::Serialize;
///
/// #[derive(Serialize, JsonSchema)]
/// struct User {
///     id: u32,
/// }
///
/// async fn find_user(Path(id): Path<u32>) -> Json<User> {
///     Json(User { id })
/// }
///
/// let document = ApiRouter::<()>::new().get("/users/{id}", find_user).document();
///
/// let (path, method, operation) = document.operations().next().expect("one operation");
/// assert_eq!((path, method), ("/users/{id}", Method::Get));
/// assert!(operation.responses.contains_key(&200));
/// assert!(!operation.deprecated);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Operation {
    /// The operation's tags, which group it in a docs page.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// A short summary of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// A longer description of the operation. `CommonMark` is allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The operation id, unique across the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// The operation's path, query, header and cookie parameters.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    /// The request body, when the operation takes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    /// The responses, keyed by status. The key `Operation::DEFAULT_STATUS` is the `default` response.
    #[serde(serialize_with = "serialize_responses")]
    pub responses: BTreeMap<u16, Response>,
    /// Whether the operation is deprecated.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
    /// The operation's security requirements: alternatives, any one of which is enough. `None` inherits the document's; `Some` of an empty list writes `security: []`, which makes the operation anonymous.
    #[serde(
        skip_serializing_if = "skip_security",
        serialize_with = "serialize_security_requirements"
    )]
    pub security: Option<Vec<SecurityRequirement>>,
    /// Extension fields written inside the operation, keyed by their `x-` names.
    #[serde(flatten)]
    pub extensions: BTreeMap<String, Json>,
}

fn writable_requirements(requirements: &[SecurityRequirement]) -> Vec<SecurityRequirement> {
    UNWRITABLE_SCHEMES.with_borrow(|unwritable| {
        requirements
            .iter()
            .filter_map(|requirement| {
                let kept: SecurityRequirement = requirement
                    .iter()
                    .filter(|(name, _)| !unwritable.contains(*name))
                    .map(|(name, scopes)| (name.clone(), scopes.clone()))
                    .collect();
                (!kept.is_empty() || requirement.is_empty()).then_some(kept)
            })
            .collect()
    })
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to skip_serializing_if by reference"
)]
fn skip_security(security: &Option<Vec<SecurityRequirement>>) -> bool {
    security.as_ref().is_none_or(|requirements| {
        !requirements.is_empty() && writable_requirements(requirements).is_empty()
    })
}

#[expect(
    clippy::ref_option,
    reason = "serde passes the field to serialize_with by reference"
)]
fn serialize_security_requirements<S: serde::Serializer>(
    security: &Option<Vec<SecurityRequirement>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match security {
        Some(requirements) => serializer.collect_seq(writable_requirements(requirements)),
        None => serializer.serialize_none(),
    }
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

fn merge_media(into: &mut Response, from: Response) {
    for (content_type, media) in from.content {
        match into.content.get_mut(&content_type) {
            None => {
                into.content.insert(content_type, media);
            }
            Some(existing) if existing.schema != media.schema => {
                existing.schema = one_of(&existing.schema, media.schema);
            }
            Some(_) => {}
        }
    }
}

fn one_of(existing: &Json, added: Json) -> Json {
    let mut options = match existing.get("oneOf").and_then(Json::as_array) {
        Some(options) => options.to_vec(),
        None => vec![existing.clone()],
    };
    if !options.contains(&added) {
        options.push(added);
    }
    Json::object([("oneOf", Json::Array(options))])
}

fn merge_headers(into: &mut Response, from: &Response) {
    for (name, header) in &mut into.headers {
        if !from
            .headers
            .iter()
            .any(|(other, value)| other.eq_ignore_ascii_case(name) && value.required)
        {
            header.required = false;
        }
    }
    for (name, header) in &from.headers {
        if !into
            .headers
            .keys()
            .any(|key| key.eq_ignore_ascii_case(name))
        {
            let mut added = header.clone();
            added.required = false;
            into.headers.insert(name.clone(), added);
        }
    }
}

impl Operation {
    /// The key of the `default` response in `Operation::responses`: status `0` stands for a response whose status is known only at run time.
    pub const DEFAULT_STATUS: u16 = 0;

    /// Sets the extension field `name`, which should start with `x-`, replacing an earlier value.
    pub fn set_extension(&mut self, name: &str, value: Json) {
        self.extensions.insert(name.to_string(), value);
    }

    /// Adds `parameter`, unless the operation already has one with the same name and location.
    pub fn add_parameter(&mut self, parameter: Parameter) {
        let exists = self
            .parameters
            .iter()
            .any(|p| p.name == parameter.name && p.location == parameter.location);
        if !exists {
            self.parameters.push(parameter);
        }
    }

    /// Sets the request body to one media type, `content_type`, described by `schema`, replacing any body the operation had.
    pub fn set_request_body(&mut self, content_type: &str, schema: Json, required: bool) {
        self.request_body = Some(RequestBody {
            required,
            content: BTreeMap::from([(content_type.to_string(), MediaType::new(schema))]),
        });
    }

    /// Adds the response for `status`. When one exists already, the new response's headers and media types are merged into it and its description replaces the old one unless empty; an empty new response changes nothing.
    pub fn add_response(&mut self, status: u16, response: Response) {
        let Some(existing) = self.responses.get_mut(&status) else {
            self.responses.insert(status, response);
            return;
        };
        if response.content.is_empty() && response.headers.is_empty() {
            return;
        }
        merge_headers(existing, &response);
        if !response.description.is_empty() {
            existing.description.clone_from(&response.description);
        }
        merge_media(existing, response);
    }

    /// Requires the security scheme `scheme` with no scopes, in addition to what the operation already requires.
    pub fn require_security(&mut self, scheme: &str) {
        let required = SecurityRequirement::from([(scheme.to_string(), Vec::new())]);
        self.require_one_of(&[required]);
    }

    /// Requires any one of `alternatives`, in addition to what the operation already requires: each existing alternative is combined with each new one. Does nothing when every alternative is empty.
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

    /// Makes the operation anonymous by writing an empty security list, unless it already has security. A requirement added later replaces the empty list.
    pub fn mark_public(&mut self) {
        self.security.get_or_insert_with(Vec::new);
    }

    /// Calls `visit` on every schema the operation holds: parameters, request body media types, response headers and response media types, their item schemas, and extension values.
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
        for header in self.responses.values().flat_map(|r| r.headers.values()) {
            visit(&header.schema);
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

    /// Calls `visit` on every schema the operation holds, as `for_each_schema` does, with mutable access.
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
        for value in self.extensions.values_mut() {
            visit(value);
        }
    }

    /// Adds `tag`, unless the operation already has it.
    pub fn add_tag(&mut self, tag: &str) {
        if !self.tags.iter().any(|t| t == tag) {
            self.tags.push(tag.to_string());
        }
    }
}

/// One parameter of an operation.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Parameter {
    /// The parameter's name.
    pub name: String,
    /// Where the request carries the parameter.
    pub location: ParameterLocation,
    /// Whether the request must carry the parameter. A path parameter is always required.
    pub required: bool,
    /// A description of the parameter.
    pub description: Option<String>,
    /// The schema of the parameter's value.
    pub schema: Json,
}

impl Serialize for Parameter {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("in", &self.location)?;
        map.serialize_entry("required", &self.required)?;
        if let Some(description) = &self.description {
            map.serialize_entry("description", description)?;
        }
        if self.location == ParameterLocation::Cookie && writes(has_cookie_style) {
            map.serialize_entry("style", "cookie")?;
        }
        map.serialize_entry("schema", &SchemaOf(&self.schema))?;
        map.end()
    }
}

impl Parameter {
    /// A required path parameter.
    pub fn path(name: &str, schema: Json) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Path,
            required: true,
            description: None,
            schema,
        }
    }

    /// A header parameter, required or not.
    pub fn header(name: &str, schema: Json, required: bool) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Header,
            required,
            description: None,
            schema,
        }
    }

    /// A query parameter, required or not.
    pub fn query(name: &str, schema: Json, required: bool) -> Self {
        Self {
            name: name.to_string(),
            location: ParameterLocation::Query,
            required,
            description: None,
            schema,
        }
    }

    /// A cookie parameter, required or not. A 3.2 document writes it with `style: cookie`.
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

/// The body an operation takes.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct RequestBody {
    /// Whether the request must carry a body.
    pub required: bool,
    /// The body's media types, keyed by content type.
    #[serde(serialize_with = "serialize_content")]
    pub content: BTreeMap<String, MediaType>,
}

impl RequestBody {
    pub(crate) fn json(schema: Json) -> Self {
        Self {
            required: true,
            content: BTreeMap::from([("application/json".to_string(), MediaType::new(schema))]),
        }
    }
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
        let essence = media_type_essence(content_type);
        match (writes(has_item_schema_field), essence.as_str()) {
            (false, _) => Self::Extension,
            (true, EVENT_STREAM) => Self::EventStream,
            (true, sequential) if SEQUENTIAL_JSON.contains(&sequential) => Self::Sequence,
            (true, _) => Self::Standard,
        }
    }
}

fn media_type_essence(content_type: &str) -> String {
    content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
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

/// What one content type of a body carries.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MediaType {
    /// The schema of the whole body.
    pub schema: Json,
    /// The schema of one item, for a stream: `text/event-stream` and the sequential JSON types. A 3.2 document writes it as `itemSchema`; an older one writes `x-autodoc-item-schema` beside `schema`.
    pub item_schema: Option<Json>,
    /// Examples of the body, keyed by name.
    pub examples: BTreeMap<String, Example>,
}

/// An example of a body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Example {
    /// A short summary of the example.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The example value.
    pub value: Json,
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
            examples,
        } = self.media;
        let mut map = serializer.serialize_map(None)?;
        match (self.form, item_schema) {
            (ItemSchemaForm::EventStream, item) => {
                map.serialize_entry("itemSchema", &SchemaOf(&event_schema(item.as_ref())))?;
            }
            (ItemSchemaForm::Sequence, Some(item)) => {
                map.serialize_entry("itemSchema", &SchemaOf(item))?;
            }
            (ItemSchemaForm::Standard, Some(item)) => {
                map.serialize_entry("schema", &SchemaOf(schema))?;
                map.serialize_entry("itemSchema", &SchemaOf(item))?;
            }
            (ItemSchemaForm::Extension, Some(item)) => {
                map.serialize_entry("schema", &SchemaOf(schema))?;
                map.serialize_entry("x-autodoc-item-schema", item)?;
            }
            (_, None) => map.serialize_entry("schema", &SchemaOf(schema))?,
        }
        if !examples.is_empty() {
            map.serialize_entry("examples", examples)?;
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
    /// A media type with `schema`, no item schema and no examples.
    pub fn new(schema: Json) -> Self {
        Self {
            schema,
            item_schema: None,
            examples: BTreeMap::new(),
        }
    }

    /// Sets the item schema of a stream's items.
    #[must_use]
    pub fn with_item_schema(mut self, item_schema: Json) -> Self {
        self.item_schema = Some(item_schema);
        self
    }
}

/// One response of an operation.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Response {
    /// A short summary of the response. Written only in a 3.2 document.
    #[serde(skip_serializing_if = "skip_response_summary")]
    pub summary: Option<String>,
    /// A description of the response.
    pub description: String,
    /// The headers the response carries, by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, ResponseHeader>,
    /// The response's media types, keyed by content type. Empty for a response with no body.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_content"
    )]
    pub content: BTreeMap<String, MediaType>,
}

/// A header a response carries.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ResponseHeader {
    /// A description of the header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the response always carries the header.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The schema of the header's value.
    #[serde(serialize_with = "serialize_schema")]
    pub schema: Json,
}

impl ResponseHeader {
    pub(crate) fn insert_into(mut self, headers: &mut BTreeMap<String, Self>, name: &str) {
        let existing = headers
            .keys()
            .find(|key| key.eq_ignore_ascii_case(name))
            .cloned();
        match existing.and_then(|key| headers.get_mut(&key)) {
            Some(current) => {
                self.required |= current.required;
                if self.description.is_none() {
                    self.description = current.description.take();
                }
                *current = self;
            }
            None => {
                headers.insert(name.to_string(), self);
            }
        }
    }
}

impl Response {
    /// A response with `description` and no body.
    pub fn empty(description: &str) -> Self {
        Self {
            summary: None,
            description: description.to_string(),
            headers: BTreeMap::new(),
            content: BTreeMap::new(),
        }
    }

    /// A response with `description` and one media type, `content_type`, described by `schema`.
    pub fn with_content(description: &str, content_type: &str, schema: Json) -> Self {
        Self {
            summary: None,
            description: description.to_string(),
            headers: BTreeMap::new(),
            content: BTreeMap::from([(content_type.to_string(), MediaType::new(schema))]),
        }
    }

    /// The schema of the first media type, in content type order; `None` for a response with no body.
    pub fn schema(&self) -> Option<&Json> {
        self.content.values().next().map(|m| &m.schema)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::primitives::OAuthFlow;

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
    fn last_non_empty_description_wins_on_a_repeated_status() {
        let mut op = Operation::default();
        op.add_response(
            200,
            Response::with_content("first", "application/json", Json::Null),
        );
        op.add_response(
            200,
            Response::with_content("second", "text/plain", Json::Null),
        );
        op.add_response(
            200,
            Response::with_content("", "application/json", Json::Null),
        );
        assert_eq!(op.responses[&200].description, "second");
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
                summary: None,
                description: "any".to_string(),
                headers: BTreeMap::new(),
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
                summary: None,
                description: "ok".to_string(),
                headers: BTreeMap::new(),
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

    fn versions_with(rule: fn(Version) -> bool) -> Vec<&'static str> {
        ["3.0.3", "3.1.1", "3.2.0"]
            .into_iter()
            .filter(|text| Version::parse(text).is_some_and(rule))
            .collect()
    }

    #[test]
    fn item_schema_field_from_3_2() {
        assert_eq!(versions_with(has_item_schema_field), ["3.2.0"]);
    }

    #[test]
    fn cookie_style_from_3_2() {
        assert_eq!(versions_with(has_cookie_style), ["3.2.0"]);
    }

    #[test]
    fn self_url_from_3_2() {
        assert_eq!(versions_with(has_self_url), ["3.2.0"]);
    }

    #[test]
    fn server_name_from_3_2() {
        assert_eq!(versions_with(has_server_name), ["3.2.0"]);
    }

    #[test]
    fn tag_hierarchy_from_3_2() {
        assert_eq!(versions_with(has_tag_hierarchy), ["3.2.0"]);
    }

    #[test]
    fn response_summary_from_3_2() {
        assert_eq!(versions_with(has_response_summary), ["3.2.0"]);
    }

    #[test]
    fn additional_operations_from_3_2() {
        assert_eq!(versions_with(has_additional_operations), ["3.2.0"]);
    }

    #[test]
    fn device_authorization_from_3_2() {
        assert_eq!(versions_with(has_device_authorization), ["3.2.0"]);
    }

    #[test]
    fn security_scheme_deprecated_from_3_2() {
        assert_eq!(versions_with(has_security_scheme_deprecated), ["3.2.0"]);
    }

    #[test]
    fn oauth2_metadata_url_from_3_2() {
        assert_eq!(versions_with(has_oauth2_metadata_url), ["3.2.0"]);
    }

    fn as_version(document: &Document, version: &str) -> serde_json::Value {
        let mut document = document.clone();
        document.openapi = version.to_string();
        serde_json::to_value(&document).unwrap_or_default()
    }

    #[test]
    fn writes_self_url_only_under_3_2() {
        let mut document = Document::new(Info::default());
        document.self_url = Some("https://api.example.com/openapi.json".to_string());

        assert_eq!(
            as_version(&document, "3.2.0")["$self"],
            "https://api.example.com/openapi.json"
        );
        assert!(as_version(&document, "3.1.1").get("$self").is_none());
        assert!(as_version(&document, "3.0.3").get("$self").is_none());
    }

    #[test]
    fn writes_server_name_only_under_3_2() {
        let mut document = Document::new(Info::default());
        document.servers.push(Server {
            url: "https://eu.example.com".to_string(),
            description: None,
            name: Some("Europe".to_string()),
        });

        assert_eq!(
            as_version(&document, "3.2.0")["servers"],
            serde_json::json!([{"url": "https://eu.example.com", "name": "Europe"}])
        );
        for version in ["3.1.1", "3.0.3"] {
            assert_eq!(
                as_version(&document, version)["servers"],
                serde_json::json!([{"url": "https://eu.example.com"}]),
                "{version}"
            );
        }
    }

    #[test]
    fn writes_tag_summary_parent_and_kind_only_under_3_2() {
        let mut document = Document::new(Info::default());
        document.tags.push(Tag {
            name: "Invoices".to_string(),
            summary: Some("Billing documents".to_string()),
            description: Some("Issued invoices".to_string()),
            parent: Some("Billing".to_string()),
            kind: Some("nav".to_string()),
        });

        assert_eq!(
            as_version(&document, "3.2.0")["tags"],
            serde_json::json!([{
                "name": "Invoices",
                "summary": "Billing documents",
                "description": "Issued invoices",
                "parent": "Billing",
                "kind": "nav"
            }])
        );
        for version in ["3.1.1", "3.0.3"] {
            assert_eq!(
                as_version(&document, version)["tags"],
                serde_json::json!([{"name": "Invoices", "description": "Issued invoices"}]),
                "{version}"
            );
        }
    }

    fn document_with_response(response: Response) -> Document {
        let mut op = Operation::default();
        op.add_response(200, response);
        let mut document = Document::new(Info::default());
        document
            .paths
            .insert("/s".to_string(), BTreeMap::from([(Method::Get, op)]));
        document
    }

    fn response_of(json: &serde_json::Value) -> serde_json::Value {
        json["paths"]["/s"]["get"]["responses"]["200"].clone()
    }

    #[test]
    fn writes_response_summary_only_under_3_2() {
        let mut response = Response::empty("The invoice");
        response.summary = Some("Invoice".to_string());
        let document = document_with_response(response);

        assert_eq!(
            response_of(&as_version(&document, "3.2.0")),
            serde_json::json!({"summary": "Invoice", "description": "The invoice"})
        );
        for version in ["3.1.1", "3.0.3"] {
            assert_eq!(
                response_of(&as_version(&document, version)),
                serde_json::json!({"description": "The invoice"}),
                "{version}"
            );
        }
    }

    fn rate_limit_header() -> ResponseHeader {
        ResponseHeader {
            description: Some("Requests left".to_string()),
            required: true,
            schema: Json::object([("type", Json::string("integer"))]),
        }
    }

    #[test]
    fn writes_response_headers_under_every_version() {
        let mut response = Response::empty("ok");
        response
            .headers
            .insert("x-rate-limit".to_string(), rate_limit_header());
        let document = document_with_response(response);

        for version in ["3.2.0", "3.1.1", "3.0.3"] {
            assert_eq!(
                response_of(&as_version(&document, version))["headers"],
                serde_json::json!({
                    "x-rate-limit": {
                        "description": "Requests left",
                        "required": true,
                        "schema": {"type": "integer"}
                    }
                }),
                "{version}"
            );
        }
    }

    #[test]
    fn visits_the_schema_of_a_response_header() {
        let mut response = Response::empty("ok");
        response
            .headers
            .insert("x-rate-limit".to_string(), rate_limit_header());
        let mut op = Operation::default();
        op.add_response(200, response);

        let mut seen = Vec::new();
        op.for_each_schema(|schema| seen.push(schema.clone()));
        op.for_each_schema_mut(|schema| *schema = Json::Bool(false));

        assert_eq!(seen, vec![rate_limit_header().schema]);
        assert_eq!(
            op.responses[&200].headers["x-rate-limit"].schema,
            Json::Bool(false)
        );
    }

    #[test]
    fn writes_named_media_examples_under_every_version() {
        let mut media = MediaType::new(Json::Null);
        media.examples.insert(
            "paid".to_string(),
            Example {
                summary: Some("A paid invoice".to_string()),
                value: Json::object([("status", Json::string("paid"))]),
            },
        );
        let mut response = Response::empty("ok");
        response
            .content
            .insert("application/json".to_string(), media);
        let document = document_with_response(response);

        for version in ["3.2.0", "3.1.1", "3.0.3"] {
            assert_eq!(
                response_of(&as_version(&document, version))["content"]["application/json"],
                serde_json::json!({
                    "schema": null,
                    "examples": {
                        "paid": {"summary": "A paid invoice", "value": {"status": "paid"}}
                    }
                }),
                "{version}"
            );
        }
    }

    fn scopes() -> BTreeMap<String, String> {
        BTreeMap::from([("read".to_string(), "Read invoices".to_string())])
    }

    fn document_with_scheme(scheme: SecurityScheme) -> Document {
        let mut document = Document::new(Info::default());
        document
            .components
            .security_schemes
            .insert("auth".to_string(), scheme);
        document
    }

    fn scheme_of(json: &serde_json::Value) -> serde_json::Value {
        json["components"]["securitySchemes"]["auth"].clone()
    }

    fn oauth2_with_device_flow() -> SecurityScheme {
        let token_url = Some("https://auth.example.com/token".to_string());
        SecurityScheme::OAuth2 {
            flows: OAuthFlows {
                authorization_code: Some(OAuthFlow {
                    authorization_url: Some("https://auth.example.com/authorize".to_string()),
                    token_url: token_url.clone(),
                    scopes: scopes(),
                    ..OAuthFlow::default()
                }),
                device_authorization: Some(OAuthFlow {
                    device_authorization_url: Some("https://auth.example.com/device".to_string()),
                    token_url,
                    scopes: scopes(),
                    ..OAuthFlow::default()
                }),
                ..OAuthFlows::default()
            },
            description: Some("Example identity provider".to_string()),
            deprecated: true,
            oauth2_metadata_url: Some(
                "https://auth.example.com/.well-known/oauth-authorization-server".to_string(),
            ),
        }
    }

    #[test]
    fn writes_oauth2_flows_with_device_authorization_and_3_2_fields_under_3_2() {
        let document = document_with_scheme(oauth2_with_device_flow());

        assert_eq!(
            scheme_of(&as_version(&document, "3.2.0")),
            serde_json::json!({
                "type": "oauth2",
                "description": "Example identity provider",
                "deprecated": true,
                "oauth2MetadataUrl":
                    "https://auth.example.com/.well-known/oauth-authorization-server",
                "flows": {
                    "authorizationCode": {
                        "authorizationUrl": "https://auth.example.com/authorize",
                        "tokenUrl": "https://auth.example.com/token",
                        "scopes": {"read": "Read invoices"}
                    },
                    "deviceAuthorization": {
                        "deviceAuthorizationUrl": "https://auth.example.com/device",
                        "tokenUrl": "https://auth.example.com/token",
                        "scopes": {"read": "Read invoices"}
                    }
                }
            })
        );
    }

    #[test]
    fn drops_device_authorization_deprecated_and_metadata_url_below_3_2() {
        let document = document_with_scheme(oauth2_with_device_flow());

        for version in ["3.1.1", "3.0.3"] {
            assert_eq!(
                scheme_of(&as_version(&document, version)),
                serde_json::json!({
                    "type": "oauth2",
                    "description": "Example identity provider",
                    "flows": {
                        "authorizationCode": {
                            "authorizationUrl": "https://auth.example.com/authorize",
                            "tokenUrl": "https://auth.example.com/token",
                            "scopes": {"read": "Read invoices"}
                        }
                    }
                }),
                "{version}"
            );
        }
    }

    #[test]
    fn writes_openid_connect_and_mutual_tls_schemes() {
        let openid = document_with_scheme(SecurityScheme::OpenIdConnect {
            url: "https://auth.example.com/.well-known/openid-configuration".to_string(),
            description: Some("Example OpenID provider".to_string()),
        });
        let mutual = document_with_scheme(SecurityScheme::MutualTls { description: None });

        assert_eq!(
            scheme_of(&as_version(&openid, "3.1.1")),
            serde_json::json!({
                "type": "openIdConnect",
                "openIdConnectUrl": "https://auth.example.com/.well-known/openid-configuration",
                "description": "Example OpenID provider"
            })
        );
        assert_eq!(
            scheme_of(&as_version(&mutual, "3.1.1")),
            serde_json::json!({"type": "mutualTLS"})
        );
    }

    fn requirement(names: &[&str]) -> SecurityRequirement {
        names
            .iter()
            .map(|name| ((*name).to_string(), Vec::new()))
            .collect()
    }

    fn document_with_mutual_tls_requirements() -> Document {
        let mut document = document_with_scheme(SecurityScheme::MutualTls { description: None });
        document.security = Some(vec![
            requirement(&["auth"]),
            requirement(&["auth", "other"]),
            requirement(&[]),
        ]);
        document
    }

    #[test]
    fn drops_document_requirements_naming_mutual_tls_under_3_0() {
        let json = as_version(&document_with_mutual_tls_requirements(), "3.0.3");

        assert_eq!(json["security"], serde_json::json!([{"other": []}, {}]));
    }

    #[test]
    fn omits_document_security_when_every_requirement_named_mutual_tls_under_3_0() {
        let mut document = document_with_mutual_tls_requirements();
        document.security = Some(vec![requirement(&["auth"])]);

        assert_eq!(as_version(&document, "3.0.3").get("security"), None);
    }

    #[test]
    fn keeps_document_requirements_naming_mutual_tls_from_3_1() {
        let document = document_with_mutual_tls_requirements();

        assert_eq!(
            as_version(&document, "3.1.1")["security"],
            serde_json::json!([{"auth": []}, {"auth": [], "other": []}, {}])
        );
    }

    #[test]
    fn mutual_tls_is_written_from_3_1() {
        assert_eq!(versions_with(has_mutual_tls_scheme), ["3.1.1", "3.2.0"]);
    }

    #[test]
    fn writes_an_http_scheme_description_from_the_components() {
        let mut document = document_with_scheme(SecurityScheme::Http {
            scheme: "basic".to_string(),
            bearer_format: None,
        });
        document
            .components
            .security_scheme_descriptions
            .insert("auth".to_string(), "Username and password".to_string());

        assert_eq!(
            scheme_of(&as_version(&document, "3.0.3")),
            serde_json::json!({
                "type": "http",
                "scheme": "basic",
                "description": "Username and password"
            })
        );
    }
}
