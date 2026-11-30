use super::context::DocContext;
use super::input::binary_schema;
use super::responses::{Created, NoContent};
use super::status::describe_moved;
use crate::domain::Operation;
use axum::body::{Body, Bytes};
use axum::extract::Extension;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, Html, Redirect, Response};
use axum::Json;
use schemars::JsonSchema;
use std::borrow::Cow;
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

pub trait DocPart {}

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
                T::describe(cx);
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for (StatusCode, $($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                describe_moved::<T>(cx, Operation::DEFAULT_STATUS);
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
}

impl DocError for Response {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.response(Operation::DEFAULT_STATUS, "");
    }
}
