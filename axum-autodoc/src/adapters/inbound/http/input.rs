use super::context::DocContext;
use crate::domain::{Json, ParameterLocation};
use axum::body::Bytes;
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, OriginalUri, Path, Query, RawQuery, Request, State,
};
use axum::http::{HeaderMap, Method, Uri};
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
        if cx.method().accepts_body() {
            cx.body::<T>("application/x-www-form-urlencoded");
            plain_rejections(cx, &[400, 413, 415, 422]);
        } else {
            cx.query_params_from::<T>();
            plain_rejections(cx, &[400]);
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

impl DocInput for Bytes {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body(
            "application/octet-stream",
            Json::object([
                ("type", Json::string("string")),
                ("contentMediaType", Json::string("application/octet-stream")),
            ]),
        );
        plain_rejections(cx, &[413]);
    }
}

impl<T: DocInput> DocInput for Option<T> {
    fn describe(cx: &mut DocContext<'_>) {
        let had_body = cx.operation().request_body.is_some();
        let had_security = cx.operation().security.is_some();
        let before = cx.operation().parameters.len();
        T::describe(cx);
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
        if !had_security && operation.security.is_some() {
            operation.allow_anonymous();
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
