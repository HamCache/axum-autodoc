#![allow(clippy::panic)]

use crate::domain::{Document, Json, Response, component_name};
use axum::http::{Method, StatusCode};
use jsonschema::error::ValidationErrorKind;
use jsonschema::{Draft, ValidationError, Validator};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

const DEFAULT_STATUS: u16 = 0;
const SHOWN_FAILURES: usize = 10;
const SHOWN_FAILURE_BYTES: usize = 300;
const SHOWN_BODY_BYTES: usize = 1_000;

type Schemas = Arc<BTreeMap<String, Json>>;

#[derive(Debug)]
pub(crate) struct DocumentedBody {
    status: u16,
    media: String,
    written: String,
    schema: Json,
    components: Schemas,
    validator: OnceLock<Result<Validator, String>>,
}

pub(crate) struct Answer<'a> {
    pub(crate) method: &'a Method,
    pub(crate) path: &'a str,
    pub(crate) status: StatusCode,
    pub(crate) content_type: Option<&'a str>,
    pub(crate) content_encoding: Option<&'a str>,
    pub(crate) body: &'a [u8],
}

pub(crate) fn component_schemas(document: &Document) -> Schemas {
    Arc::new(document.components.schemas.clone())
}

pub(crate) fn documented_bodies(
    responses: &BTreeMap<u16, Response>,
    components: &Schemas,
) -> Vec<DocumentedBody> {
    responses
        .iter()
        .flat_map(|(status, response)| {
            response
                .content
                .iter()
                .map(|(media, content)| DocumentedBody {
                    status: *status,
                    media: essence(media),
                    written: without_spaces(media),
                    schema: content.schema.clone(),
                    components: Arc::clone(components),
                    validator: OnceLock::new(),
                })
        })
        .filter(|body| is_json(&body.media))
        .collect()
}

pub(crate) fn assert_matches(bodies: &[DocumentedBody], statuses: &[u16], answer: &Answer<'_>) {
    let Some(content_type) = answer.content_type else {
        return;
    };
    if answer.has_no_body_by_design() || answer.is_encoded() {
        return;
    }
    let status = answer.status.as_u16();
    let entry = if statuses.contains(&status) {
        status
    } else {
        DEFAULT_STATUS
    };
    let media = essence(content_type);
    let written = without_spaces(content_type);
    let mut candidates: Vec<_> = bodies
        .iter()
        .filter(|body| body.status == entry && body.media == media)
        .collect();
    if let Some(exact) = candidates.iter().find(|body| body.written == written) {
        candidates = vec![*exact];
    }
    let mut first = None;
    for body in candidates {
        match body.check(answer) {
            Ok(()) => return,
            Err(message) => first = first.or(Some(message)),
        }
    }
    if let Some(message) = first {
        panic!("{message}");
    }
}

impl Answer<'_> {
    fn is_encoded(&self) -> bool {
        self.content_encoding
            .is_some_and(|encoding| !encoding.eq_ignore_ascii_case("identity"))
    }

    fn has_no_body_by_design(&self) -> bool {
        self.body.is_empty()
            && (self.method == Method::HEAD
                || matches!(
                    self.status,
                    StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT | StatusCode::NOT_MODIFIED
                ))
    }
}

impl DocumentedBody {
    fn check(&self, answer: &Answer<'_>) -> Result<(), String> {
        let Answer { method, path, .. } = answer;
        let entry = self.entry();
        let validator = self
            .validator
            .get_or_init(|| self.compile())
            .as_ref()
            .map_err(|reason| {
                format!(
                    "cannot check the response body of {method} {path}: the schema documented for \
                     {entry} cannot be read: {reason}"
                )
            })?;
        let shown = shown_body(answer.body);
        let value: Value = serde_json::from_slice(answer.body).map_err(|error| {
            format!(
                "response body of {method} {path}, documented for {entry}, is not JSON: \
                 {error}\nbody: {shown}"
            )
        })?;
        match failures(validator, &value) {
            None => Ok(()),
            Some(failures) => Err(format!(
                "response body of {method} {path} does not match the schema documented for \
                 {entry}:\n{failures}body: {shown}"
            )),
        }
    }

    fn entry(&self) -> String {
        match self.status {
            DEFAULT_STATUS => format!("the default response, {}", self.media),
            status => format!("status {status}, {}", self.media),
        }
    }

    fn compile(&self) -> Result<Validator, String> {
        let root = json!({
            "$ref": "#/body",
            "body": any_of_the_documented(&self.schema),
            "components": { "schemas": self.reachable_components() },
        });
        jsonschema::options()
            .with_draft(Draft::Draft202012)
            .offline()
            .build(&root)
            .map_err(|error| cut(&error.to_string(), SHOWN_FAILURE_BYTES))
    }

    fn reachable_components(&self) -> BTreeMap<&str, &Json> {
        let mut reached = BTreeMap::new();
        let mut waiting = self.schema.refs();
        while let Some(reference) = waiting.pop() {
            if let Some(name) = component_name(reference)
                && let Some((name, schema)) = self.components.get_key_value(&name)
                && reached.insert(name.as_str(), schema).is_none()
            {
                waiting.extend(schema.refs());
            }
        }
        reached
    }
}

fn any_of_the_documented(schema: &Json) -> Json {
    match schema.as_object() {
        Some(keys) if keys.len() == 1 => match keys.get("oneOf") {
            Some(documented) => Json::object([("anyOf", documented.clone())]),
            None => schema.clone(),
        },
        _ => schema.clone(),
    }
}

fn failures(validator: &Validator, value: &Value) -> Option<String> {
    let mut text = String::new();
    let mut count = 0_usize;
    let errors: Vec<ValidationError<'_>> = validator.iter_errors(value).collect();
    for error in errors.iter().flat_map(closest) {
        count += 1;
        if count <= SHOWN_FAILURES {
            let place = match error.instance_path().as_str() {
                "" => "the root",
                place => place,
            };
            let _ = writeln!(text, "  at {place}: {}", reason(error));
        }
    }
    if count > SHOWN_FAILURES {
        let _ = writeln!(text, "  and {} more", count - SHOWN_FAILURES);
    }
    (count > 0).then_some(text)
}

fn closest<'e, 'v>(error: &'e ValidationError<'v>) -> Vec<&'e ValidationError<'v>>
where
    'static: 'v,
{
    let (ValidationErrorKind::AnyOf { context } | ValidationErrorKind::OneOfNotValid { context }) =
        error.kind()
    else {
        return vec![error];
    };
    let mut branches: Vec<_> = context
        .iter()
        .filter(|branch| !branch.iter().any(|inner| is_another_type(error, inner)))
        .collect();
    branches.sort_by_key(|branch| branch.len());
    match branches.as_slice() {
        [only] => only.iter().flat_map(closest).collect(),
        [first, second, ..] if first.len() < second.len() => {
            first.iter().flat_map(closest).collect()
        }
        _ => vec![error],
    }
}

fn is_another_type(outer: &ValidationError<'_>, inner: &ValidationError<'_>) -> bool {
    matches!(inner.kind(), ValidationErrorKind::Type { .. })
        && inner.instance_path() == outer.instance_path()
}

fn reason(error: &ValidationError<'_>) -> String {
    let text = error.to_string();
    if text.len() <= SHOWN_FAILURE_BYTES {
        return text;
    }
    cut(&error.masked().to_string(), SHOWN_FAILURE_BYTES)
}

fn essence(media: &str) -> String {
    let essence = media.split(';').next().unwrap_or(media);
    essence.trim().to_ascii_lowercase()
}

fn without_spaces(media: &str) -> String {
    media.to_ascii_lowercase().replace(' ', "")
}

fn is_json(essence: &str) -> bool {
    essence == "application/json" || essence.ends_with("+json")
}

fn shown_body(body: &[u8]) -> String {
    if body.is_empty() {
        return "(empty)".to_string();
    }
    cut(&String::from_utf8_lossy(body), SHOWN_BODY_BYTES)
}

fn cut(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let kept: String = text
        .char_indices()
        .take_while(|(start, letter)| start + letter.len_utf8() <= limit)
        .map(|(_, letter)| letter)
        .collect();
    format!("{kept}... ({} bytes)", text.len())
}
