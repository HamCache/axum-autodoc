use super::context::DocContext;
use super::input::binary_schema;
use super::responses::{Created, NoContent};
use super::status::{describe_moved, describe_redirect};
use crate::domain::{Json as Schema, Operation, ResponseHeader};
use axum::body::{Body, Bytes};
use axum::extract::Extension;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, Html, Redirect, Response};
use axum::Json;
use schemars::JsonSchema;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::convert::Infallible;

pub trait DocOutput {
    fn describe(cx: &mut DocContext<'_>);
}

pub trait DocError {
    fn responses() -> Vec<(u16, &'static str)>;

    fn describe(cx: &mut DocContext<'_>) {
        for (status, description) in Self::responses() {
            cx.response(status, description);
        }
    }
}

pub trait DocPart {
    fn add_headers(_headers: &mut BTreeMap<String, ResponseHeader>) {}
}

pub(crate) fn header(headers: &mut BTreeMap<String, ResponseHeader>, name: &str, required: bool) {
    ResponseHeader {
        description: None,
        required,
        schema: Schema::object([("type", Schema::string("string"))]),
    }
    .insert_into(headers, name);
}

pub(crate) fn describe_with_headers<T: DocOutput>(
    cx: &mut DocContext<'_>,
    target: Option<u16>,
    add: impl Fn(&mut BTreeMap<String, ResponseHeader>),
) {
    let saved = std::mem::take(&mut cx.operation().responses);
    match target {
        Some(target) => describe_moved::<T>(cx, target),
        None => T::describe(cx),
    }
    let added = std::mem::replace(&mut cx.operation().responses, saved);
    for (status, mut response) in added {
        if (200..400).contains(&status) || Some(status) == target {
            add(&mut response.headers);
        }
        cx.operation().add_response(status, response);
    }
}

impl DocPart for HeaderMap {}
impl<K, V, const N: usize> DocPart for [(K, V); N] {}
impl<I> DocPart for AppendHeaders<I> {}
impl<E> DocPart for Extension<E> {}

fn octet_stream(cx: &mut DocContext<'_>) {
    cx.raw_response(200, "application/octet-stream", binary_schema());
}

impl<T: JsonSchema> DocOutput for Json<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<T>(200, "application/json");
    }
}

impl<T: JsonSchema> DocOutput for Created<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<T>(201, "application/json");
    }
}

impl DocOutput for NoContent {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(204, "");
    }
}

impl DocOutput for () {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl DocOutput for Infallible {
    fn describe(_cx: &mut DocContext<'_>) {}
}

impl DocOutput for String {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/plain");
    }
}

impl DocOutput for &'static str {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/plain");
    }
}

impl DocOutput for Cow<'static, str> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/plain");
    }
}

impl DocOutput for Box<str> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/plain");
    }
}

impl<T> DocOutput for Html<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/html");
    }
}

impl DocOutput for Bytes {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for Vec<u8> {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for Box<[u8]> {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for Cow<'static, [u8]> {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for &'static [u8] {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl<const N: usize> DocOutput for &'static [u8; N] {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl<const N: usize> DocOutput for [u8; N] {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for Body {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl DocOutput for HeaderMap {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl<K, V, const N: usize> DocOutput for [(K, V); N] {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl<I> DocOutput for AppendHeaders<I> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl<E> DocOutput for Extension<E> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl<E, T: DocOutput> DocOutput for (Extension<E>, T) {
    fn describe(cx: &mut DocContext<'_>) {
        T::describe(cx);
    }
}

impl<E, T: DocOutput> DocOutput for (StatusCode, Extension<E>, T) {
    fn describe(cx: &mut DocContext<'_>) {
        describe_moved::<T>(cx, Operation::DEFAULT_STATUS);
    }
}

macro_rules! impl_part_tuples {
    ($($part:ident),+) => {
        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for ($($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                describe_with_headers::<T>(cx, None, |headers| {
                    $($part::add_headers(headers);)+
                });
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for (StatusCode, $($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                describe_with_headers::<T>(cx, Some(Operation::DEFAULT_STATUS), |headers| {
                    $($part::add_headers(headers);)+
                });
            }
        }
    };
}

impl_part_tuples!(P1, P2);
impl_part_tuples!(P1, P2, P3);
impl_part_tuples!(P1, P2, P3, P4);

impl<T: DocOutput, E: DocError> DocOutput for Result<T, E> {
    fn describe(cx: &mut DocContext<'_>) {
        T::describe(cx);
        E::describe(cx);
    }
}

impl DocError for StatusCode {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.response(Operation::DEFAULT_STATUS, "");
    }
}

impl<T: DocOutput> DocError for (StatusCode, T) {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        describe_moved::<T>(cx, Operation::DEFAULT_STATUS);
        cx.response(Operation::DEFAULT_STATUS, "");
    }
}

impl DocError for Infallible {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}

impl DocError for Redirect {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(303, "Redirect"), (307, "Redirect"), (308, "Redirect")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        describe_redirect(cx);
    }
}

impl DocError for Response {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.response(Operation::DEFAULT_STATUS, "");
    }
}

impl DocOutput for bytes::BytesMut {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

impl<T: JsonSchema> DocOutput for axum::Form<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<T>(200, "application/x-www-form-urlencoded");
    }
}
