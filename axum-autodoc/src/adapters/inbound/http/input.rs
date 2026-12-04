use super::context::{DocContext, SecurityPart};
use crate::domain::{Json, Method as DocMethod, Parameter, ParameterLocation};
use axum::Json as JsonBody;
use axum::body::{Body, Bytes};
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, NestedPath, OriginalUri, Path, Query, RawForm,
    RawPathParams, RawQuery, Request, State,
};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, Uri, Version};
use schemars::JsonSchema;

/// A handler argument that describes itself to the document: an input of a documented route.
///
/// The crate implements it for axum's and axum-extra's extractors, the validated extractors and
/// `Auth`. Implement it for your own extractor; the default `describe` adds nothing, for an
/// extractor the document should not show.
///
/// ```
/// use axum::extract::FromRequestParts;
/// use axum::http::StatusCode;
/// use axum::http::request::Parts;
/// use axum_autodoc::openapi::ParameterLocation;
/// use axum_autodoc::{ApiRouter, DocContext, DocInput, SecurityScheme};
///
/// struct ApiKey(String);
///
/// impl<S: Send + Sync> FromRequestParts<S> for ApiKey {
///     type Rejection = StatusCode;
///
///     async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, StatusCode> {
///         parts
///             .headers
///             .get("x-api-key")
///             .and_then(|value| value.to_str().ok())
///             .map(|key| Self(key.to_string()))
///             .ok_or(StatusCode::UNAUTHORIZED)
///     }
/// }
///
/// impl DocInput for ApiKey {
///     fn describe(cx: &mut DocContext<'_>) {
///         let scheme = SecurityScheme::ApiKey {
///             name: "x-api-key".to_string(),
///             location: ParameterLocation::Header,
///         };
///         cx.security_scheme("apiKey", scheme);
///         cx.response(401, "No API key");
///     }
/// }
///
/// async fn secret(ApiKey(_key): ApiKey) -> &'static str {
///     "42"
/// }
///
/// let document = ApiRouter::<()>::new().get("/secret", secret).document();
/// assert!(document.components.security_schemes.contains_key("apiKey"));
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be documented as a request input",
    label = "this argument has no request documentation",
    note = "a handler argument is documented when it implements `DocInput`; axum extractors such as `Path`, `Query`, `Json` and `State` already do",
    note = "for your own extractor, implement `DocInput` for it, or wrap it in one of the documented extractors",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocInput {
    /// Adds this input's parameters, body, responses and security requirements to the operation.
    fn describe(_cx: &mut DocContext<'_>) {}
}

fn string_schema() -> Json {
    Json::object([("type", Json::string("string"))])
}

pub(crate) const BODY_REJECTIONS: [u16; 4] = [400, 413, 415, 422];
pub(crate) const RAW_FORM_REJECTIONS: [u16; 3] = [400, 413, 415];
pub(crate) const TEXT_REJECTIONS: [u16; 2] = [400, 413];
pub(crate) const BAD_REQUEST_REJECTIONS: [u16; 1] = [400];
pub(crate) const PATH_REJECTIONS: [u16; 2] = [400, 500];
pub(crate) const SERVER_REJECTIONS: [u16; 1] = [500];
#[cfg(feature = "multipart")]
pub(crate) const MULTIPART_ERRORS: [u16; 3] = [400, 413, 500];

pub(crate) fn plain_rejections(cx: &mut DocContext<'_>, statuses: &[u16]) {
    for status in statuses {
        cx.raw_response(*status, "text/plain", string_schema());
    }
}

impl<T: JsonSchema> DocInput for JsonBody<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.body::<T>("application/json");
        plain_rejections(cx, &BODY_REJECTIONS);
    }
}

impl<T: JsonSchema> DocInput for Form<T> {
    fn describe(cx: &mut DocContext<'_>) {
        if matches!(cx.method(), DocMethod::Get | DocMethod::Head) {
            cx.query_params_from::<T>();
            plain_rejections(cx, &BAD_REQUEST_REJECTIONS);
        } else {
            cx.body::<T>("application/x-www-form-urlencoded");
            plain_rejections(cx, &BODY_REJECTIONS);
        }
    }
}

impl<T: JsonSchema> DocInput for Path<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.path_params_from::<T>();
        plain_rejections(cx, &BAD_REQUEST_REJECTIONS);
    }
}

impl<T: JsonSchema> DocInput for Query<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.query_params_from::<T>();
        plain_rejections(cx, &BAD_REQUEST_REJECTIONS);
    }
}

impl DocInput for String {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body("text/plain", string_schema());
        plain_rejections(cx, &TEXT_REJECTIONS);
    }
}

pub(crate) fn binary_schema() -> Json {
    Json::object([
        ("type", Json::string("string")),
        ("format", Json::string("binary")),
        ("contentMediaType", Json::string("application/octet-stream")),
    ])
}

impl DocInput for Bytes {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body("application/octet-stream", binary_schema());
        plain_rejections(cx, &[413]);
    }
}

impl DocInput for bytes::BytesMut {
    fn describe(cx: &mut DocContext<'_>) {
        <Bytes as DocInput>::describe(cx);
    }
}

impl DocInput for Body {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body("application/octet-stream", binary_schema());
    }
}

impl DocInput for RawForm {
    fn describe(cx: &mut DocContext<'_>) {
        if cx.method() != DocMethod::Get {
            cx.raw_body(
                "application/x-www-form-urlencoded",
                Json::object([("type", Json::string("object"))]),
            );
            plain_rejections(cx, &RAW_FORM_REJECTIONS);
        }
    }
}

impl DocInput for RawPathParams {
    fn describe(cx: &mut DocContext<'_>) {
        for name in cx.path_params().to_vec() {
            cx.operation()
                .add_parameter(Parameter::path(&name, string_schema()));
        }
        plain_rejections(cx, &BAD_REQUEST_REJECTIONS);
    }
}

impl<T: DocInput, E> DocInput for Result<T, E> {
    fn describe(cx: &mut DocContext<'_>) {
        let saved = std::mem::take(&mut cx.operation().responses);
        T::describe(cx);
        let added = std::mem::replace(&mut cx.operation().responses, saved);
        for (status, response) in added {
            if !(400..500).contains(&status) {
                cx.operation().add_response(status, response);
            }
        }
    }
}

impl<T: DocInput> DocInput for Option<T> {
    fn describe(cx: &mut DocContext<'_>) {
        let had_body = cx.operation().request_body.is_some();
        let before = cx.operation().parameters.len();
        let security = cx.isolate_security(T::describe);
        cx.add_alternative_security([security, SecurityPart::default()]);
        let operation = cx.operation();
        if !had_body && let Some(body) = operation.request_body.as_mut() {
            body.required = false;
        }
        for parameter in operation.parameters.iter_mut().skip(before) {
            if parameter.location != ParameterLocation::Path {
                parameter.required = false;
            }
        }
    }
}

impl<S> DocInput for State<S> {}
impl<T> DocInput for Extension<T> {}
impl<T> DocInput for ConnectInfo<T> {}
impl DocInput for HeaderMap {}
impl DocInput for Method {}
impl DocInput for Uri {}
impl DocInput for OriginalUri {}
impl DocInput for MatchedPath {}
impl DocInput for RawQuery {}
impl DocInput for Request {}
impl DocInput for Version {}
impl DocInput for Parts {}
impl DocInput for NestedPath {}
