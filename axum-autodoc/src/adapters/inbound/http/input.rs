use super::context::{DocContext, SecurityPart};
use crate::domain::{Json, Method as DocMethod, Parameter, ParameterLocation};
use axum::body::{Body, Bytes};
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, NestedPath, OriginalUri, Path, Query, RawForm,
    RawPathParams, RawQuery, Request, State,
};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, Uri, Version};
use axum::Json as JsonBody;
use schemars::JsonSchema;

pub trait DocInput {
    fn describe(_cx: &mut DocContext<'_>) {}
}

fn string_schema() -> Json {
    Json::object([("type", Json::string("string"))])
}

fn plain_rejections(cx: &mut DocContext<'_>, statuses: &[u16]) {
    for status in statuses {
        cx.raw_response(*status, "text/plain", string_schema());
    }
}

impl<T: JsonSchema> DocInput for JsonBody<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.body::<T>("application/json");
        plain_rejections(cx, &[400, 413, 415, 422]);
    }
}

impl<T: JsonSchema> DocInput for Form<T> {
    fn describe(cx: &mut DocContext<'_>) {
        if matches!(cx.method(), DocMethod::Get | DocMethod::Head) {
            cx.query_params_from::<T>();
            plain_rejections(cx, &[400]);
        } else {
            cx.body::<T>("application/x-www-form-urlencoded");
            plain_rejections(cx, &[400, 413, 415, 422]);
        }
    }
}

impl<T: JsonSchema> DocInput for Path<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.path_params_from::<T>();
        plain_rejections(cx, &[400]);
    }
}

impl<T: JsonSchema> DocInput for Query<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.query_params_from::<T>();
        plain_rejections(cx, &[400]);
    }
}

impl DocInput for String {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body("text/plain", string_schema());
        plain_rejections(cx, &[400, 413]);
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
            plain_rejections(cx, &[400, 413, 415]);
        }
    }
}

impl DocInput for RawPathParams {
    fn describe(cx: &mut DocContext<'_>) {
        for name in cx.path_params().to_vec() {
            cx.operation()
                .add_parameter(Parameter::path(&name, string_schema()));
        }
        plain_rejections(cx, &[400]);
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
        if !had_body {
            if let Some(body) = operation.request_body.as_mut() {
                body.required = false;
            }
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
