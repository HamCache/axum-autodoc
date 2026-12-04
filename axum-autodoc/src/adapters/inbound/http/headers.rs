#[cfg(not(autodoc_disabled))]
use super::DocContext;
use super::DocInput;
#[cfg(not(autodoc_disabled))]
use super::rejection::RequestRejection;
use super::validated::InputRejection;
use crate::adapters::outbound::validate;
use crate::domain::MalformedRequest;
use axum::extract::FromRequestParts;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use garde::Validate;
use schemars::JsonSchema;
use schemars::generate::{SchemaGenerator, SchemaSettings};
use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use serde_json::Value;
use std::any::TypeId;
use std::collections::HashMap;
use std::fmt::{self, Write};
use std::future::{Future, ready};
use std::sync::{Arc, LazyLock, RwLock};

/// A validated extractor for request headers: reads `T`'s fields from the headers, matched to
/// the field names without regard to case, runs garde's validation, then calls the handler.
///
/// Documented as one header parameter per field, and a request rejection for 400. Name a field
/// the way the header is written with `#[serde(rename = "x-request-id")]`.
///
/// ```
/// use axum_autodoc::{ApiRouter, Headers};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Client {
///     #[serde(rename = "x-request-id")]
///     #[garde(length(min = 1))]
///     request_id: String,
/// }
///
/// async fn echo(Headers(client): Headers<Client>) -> String {
///     client.request_id
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/echo", echo).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Headers<T>(pub T);

/// A validated extractor for cookies: reads `T`'s fields from the `Cookie` header, runs garde's
/// validation, then calls the handler.
///
/// Documented as one cookie parameter per field, and a request rejection for 400.
///
/// ```
/// use axum_autodoc::{ApiRouter, Cookies};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Session {
///     #[garde(length(min = 1))]
///     session: String,
/// }
///
/// async fn whoami(Cookies(cookies): Cookies<Session>) -> String {
///     cookies.session
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/me", whoami).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cookies<T>(pub T);

struct FieldNames(&'static [&'static str]);

#[derive(Debug)]
struct Discovered(Option<&'static str>);

impl fmt::Display for Discovered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("field names discovered")
    }
}

impl std::error::Error for Discovered {}

impl de::Error for Discovered {
    fn custom<M: fmt::Display>(_message: M) -> Self {
        Self(None)
    }

    fn missing_field(field: &'static str) -> Self {
        Self(Some(field))
    }
}

struct Probe<'a>(&'a mut FieldNames);

impl<'de> Deserializer<'de> for Probe<'_> {
    type Error = Discovered;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        Err(Discovered(None))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.0.0 = fields;
        Err(Discovered(None))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier
        ignored_any
    }
}

fn field_names<T: DeserializeOwned>() -> &'static [&'static str] {
    let mut names = FieldNames(&[]);
    let _ = T::deserialize(Probe(&mut names));
    names.0
}

const MAX_FLATTENED_NAMES: usize = 64;

struct MapProbe<'a>(&'a [&'static str]);

struct KnownEntries<'a> {
    names: std::slice::Iter<'a, &'static str>,
}

struct Placeholder;

impl<'de> de::MapAccess<'de> for KnownEntries<'_> {
    type Error = Discovered;

    fn next_key_seed<K: de::DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        match self.names.next() {
            Some(name) => seed
                .deserialize(de::value::StrDeserializer::<Discovered>::new(name))
                .map(Some),
            None => Ok(None),
        }
    }

    fn next_value_seed<V: de::DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        seed.deserialize(Placeholder)
    }
}

impl<'de> Deserializer<'de> for MapProbe<'_> {
    type Error = Discovered;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        Err(Discovered(None))
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(KnownEntries {
            names: self.0.iter(),
        })
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct struct enum identifier
        ignored_any
    }
}

impl<'de> Deserializer<'de> for Placeholder {
    type Error = Discovered;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_str("")
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

fn flattened_names<T: DeserializeOwned>() -> Vec<&'static str> {
    let mut known = Vec::new();
    for _ in 0..MAX_FLATTENED_NAMES {
        match T::deserialize(MapProbe(&known)) {
            Err(Discovered(Some(name))) if !known.contains(&name) => known.push(name),
            _ => break,
        }
    }
    known
}

const MAX_SCHEMA_DEPTH: usize = 16;
const DEFINITIONS_PREFIX: &str = "#/$defs/";

fn collect_property_names(
    generator: &SchemaGenerator,
    schema: &Value,
    depth: usize,
    out: &mut Vec<String>,
) {
    if depth >= MAX_SCHEMA_DEPTH {
        return;
    }
    if let Some(target) = schema
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|reference| reference.strip_prefix(DEFINITIONS_PREFIX))
        .and_then(|name| generator.definitions().get(name))
    {
        collect_property_names(generator, target, depth + 1, out);
    }
    if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
        for name in properties.keys() {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
    }
    for key in ["allOf", "anyOf", "oneOf"] {
        if let Some(members) = schema.get(key).and_then(Value::as_array) {
            for member in members {
                collect_property_names(generator, member, depth + 1, out);
            }
        }
    }
}

fn schema_names<T: JsonSchema>() -> Vec<String> {
    let mut generator = SchemaSettings::draft2020_12()
        .for_deserialize()
        .into_generator();
    let schema = T::json_schema(&mut generator).to_value();
    let mut names = Vec::new();
    collect_property_names(&generator, &schema, 0, &mut names);
    names
}

type NameCache = RwLock<HashMap<TypeId, Arc<[String]>>>;

static FLATTENED_NAMES: LazyLock<NameCache> = LazyLock::new(NameCache::default);

fn discovered_names<T: DeserializeOwned + JsonSchema + 'static>() -> Arc<[String]> {
    let id = TypeId::of::<T>();
    let cached = FLATTENED_NAMES
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&id)
        .cloned();
    cached.unwrap_or_else(|| {
        let documented = schema_names::<T>();
        let names: Arc<[String]> = if documented.is_empty() {
            flattened_names::<T>()
                .into_iter()
                .map(str::to_string)
                .collect()
        } else {
            documented.into()
        };
        FLATTENED_NAMES
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(id)
            .or_insert(names)
            .clone()
    })
}

fn encode(raw: &str, out: &mut String) {
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
}

fn form_of<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)> + Clone) -> String {
    let mut form = String::with_capacity(pairs.clone().map(|(n, v)| n.len() + v.len() + 2).sum());
    for (name, value) in pairs {
        if !form.is_empty() {
            form.push('&');
        }
        encode(name, &mut form);
        form.push('=');
        encode(value, &mut form);
    }
    form
}

fn parse<T>(form: &str, source: &str) -> Result<T, InputRejection>
where
    T: DeserializeOwned + Validate,
    T::Context: Default,
{
    let value = serde_html_form::from_str::<T>(form)
        .map_err(|e| MalformedRequest(format!("Failed to deserialize {source}: {e}")))?;
    Ok(validate(value)?)
}

fn read_headers<T>(parts: &Parts) -> Result<Headers<T>, InputRejection>
where
    T: DeserializeOwned + Validate + JsonSchema + 'static,
    T::Context: Default,
{
    let declared = field_names::<T>();
    let exhaustive = !declared.is_empty();
    let discovered: Option<Arc<[String]>> = (!exhaustive).then(discovered_names::<T>);
    let canonical_of = |name: &str| -> Option<&str> {
        match &discovered {
            None => declared
                .iter()
                .rev()
                .copied()
                .find(|field| field.eq_ignore_ascii_case(name)),
            Some(names) => names
                .iter()
                .rev()
                .find(|field| field.eq_ignore_ascii_case(name))
                .map(String::as_str),
        }
    };
    let mut pairs = Vec::with_capacity(if exhaustive {
        declared.len()
    } else {
        parts.headers.len()
    });
    for (name, value) in &parts.headers {
        let canonical_name = canonical_of(name.as_str());
        if canonical_name.is_none() && exhaustive {
            continue;
        }
        let Ok(value) = std::str::from_utf8(value.as_bytes()) else {
            if canonical_name.is_some() {
                return Err(MalformedRequest(format!(
                    "Header {} is not valid UTF-8",
                    name.as_str()
                ))
                .into());
            }
            continue;
        };
        pairs.push((canonical_name.unwrap_or_else(|| name.as_str()), value));
    }
    parse(&form_of(pairs.into_iter()), "headers").map(Headers)
}

fn unquoted(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(value)
}

fn read_cookies<T>(parts: &Parts) -> Result<Cookies<T>, InputRejection>
where
    T: DeserializeOwned + Validate,
    T::Context: Default,
{
    let names = field_names::<T>();
    let mut pairs: Vec<(&str, &str)> = Vec::with_capacity(names.len());
    for header in parts.headers.get_all(COOKIE) {
        let Ok(header) = std::str::from_utf8(header.as_bytes()) else {
            continue;
        };
        for pair in header.split(';') {
            let Some((name, value)) = pair.split_once('=') else {
                continue;
            };
            let name = name.trim();
            if !names.is_empty() && !names.contains(&name) {
                continue;
            }
            if pairs.iter().any(|(seen, _)| *seen == name) {
                continue;
            }
            pairs.push((name, unquoted(value.trim())));
        }
    }
    parse(&form_of(pairs.into_iter()), "cookies").map(Cookies)
}

impl<S, T> FromRequestParts<S> for Headers<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + JsonSchema + Send + 'static,
    T::Context: Default,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(read_headers(parts))
    }
}

impl<S, T> FromRequestParts<S> for Cookies<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
    T::Context: Default,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(read_cookies(parts))
    }
}

#[cfg(not(autodoc_disabled))]
fn document_parameters<T: JsonSchema>(
    cx: &mut DocContext<'_>,
    parameter: fn(&str, crate::domain::Json, bool) -> crate::domain::Parameter,
) {
    let inline = cx.inline_input_schema::<T>();
    let required = inline.required_names();
    if let Some(properties) = inline
        .get("properties")
        .and_then(crate::domain::Json::as_object)
    {
        for (name, schema) in properties {
            let is_required = required.contains(&name.as_str());
            cx.operation()
                .add_parameter(parameter(name, schema.clone(), is_required));
        }
    }
}

#[cfg(not(autodoc_disabled))]
impl<T: JsonSchema> DocInput for Headers<T> {
    fn describe(cx: &mut DocContext<'_>) {
        document_parameters::<T>(cx, crate::domain::Parameter::header);
        RequestRejection::document(cx, 400);
    }
}

#[cfg(not(autodoc_disabled))]
impl<T: JsonSchema> DocInput for Cookies<T> {
    fn describe(cx: &mut DocContext<'_>) {
        document_parameters::<T>(cx, crate::domain::Parameter::cookie);
        RequestRejection::document(cx, 400);
    }
}

#[cfg(autodoc_disabled)]
impl<T: JsonSchema> DocInput for Headers<T> {}

#[cfg(autodoc_disabled)]
impl<T: JsonSchema> DocInput for Cookies<T> {}
