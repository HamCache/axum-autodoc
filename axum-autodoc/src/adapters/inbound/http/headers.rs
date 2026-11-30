#[cfg(not(autodoc_disabled))]
use super::rejection::RequestRejection;
use super::validated::InputRejection;
#[cfg(not(autodoc_disabled))]
use super::DocContext;
use super::DocInput;
use crate::adapters::outbound::validate;
use crate::domain::MalformedRequest;
use axum::extract::FromRequestParts;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use garde::Validate;
use schemars::JsonSchema;
use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::future::{ready, Future};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Headers<T>(pub T);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cookies<T>(pub T);

struct FieldNames(&'static [&'static str]);

#[derive(Debug)]
struct Discovered;

impl fmt::Display for Discovered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("field names discovered")
    }
}

impl std::error::Error for Discovered {}

impl de::Error for Discovered {
    fn custom<M: fmt::Display>(_message: M) -> Self {
        Self
    }
}

struct Probe<'a>(&'a mut FieldNames);

impl<'de> Deserializer<'de> for Probe<'_> {
    type Error = Discovered;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        Err(Discovered)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.0 .0 = fields;
        Err(Discovered)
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

fn encode(raw: &str, out: &mut String) {
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
}

fn form_of<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let mut form = String::new();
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
    T: DeserializeOwned + Validate,
    T::Context: Default,
{
    let names = field_names::<T>();
    let canonical: BTreeMap<String, &str> = names
        .iter()
        .map(|name| (name.to_ascii_lowercase(), *name))
        .collect();
    let mut pairs = Vec::new();
    for (name, value) in &parts.headers {
        let canonical_name = canonical.get(name.as_str()).copied();
        if canonical_name.is_none() && !names.is_empty() {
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
    let mut pairs: Vec<(&str, &str)> = Vec::new();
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
    T: DeserializeOwned + Validate + Send,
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
