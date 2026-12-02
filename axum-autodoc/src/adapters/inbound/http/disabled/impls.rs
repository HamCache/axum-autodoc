use super::docs::{DocError, DocInput, DocOutput};
use crate::adapters::inbound::http::Status;
use crate::adapters::inbound::http::{Created, NoContent};
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, NestedPath, OriginalUri, Path, Query, RawForm,
    RawPathParams, RawQuery, Request, State,
};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode, Uri, Version};
use axum::response::{AppendHeaders, Html, Redirect, Response};
use std::borrow::Cow;
use std::convert::Infallible;

impl<T> DocInput for Json<T> {}
impl<T> DocInput for Form<T> {}
impl<T> DocInput for Path<T> {}
impl<T> DocInput for Query<T> {}
impl<T: DocInput> DocInput for Option<T> {}
impl<S> DocInput for State<S> {}
impl<T> DocInput for Extension<T> {}
impl<T> DocInput for ConnectInfo<T> {}
impl DocInput for String {}
impl DocInput for Bytes {}
impl DocInput for bytes::BytesMut {}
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
impl DocInput for RawForm {}
impl DocInput for RawPathParams {}
impl DocInput for Body {}
impl<T: DocInput, E> DocInput for Result<T, E> {}

impl<T> DocOutput for Json<T> {}
impl<T> DocOutput for Created<T> {}
impl DocOutput for NoContent {}
impl DocOutput for () {}
impl DocOutput for String {}
impl DocOutput for &'static str {}
impl<T> DocOutput for Html<T> {}
impl<T: DocOutput, E: DocError> DocOutput for Result<T, E> {}
impl<const CODE: u16, T> DocOutput for Status<CODE, T> {}
impl DocOutput for StatusCode {}
impl DocOutput for Redirect {}
impl DocOutput for Response {}
impl DocOutput for Infallible {}
impl DocOutput for Cow<'static, str> {}
impl DocOutput for Box<str> {}
impl DocOutput for Vec<u8> {}
impl DocOutput for Box<[u8]> {}
impl DocOutput for Cow<'static, [u8]> {}
impl DocOutput for &'static [u8] {}
impl<const N: usize> DocOutput for &'static [u8; N] {}
impl<const N: usize> DocOutput for [u8; N] {}
impl DocOutput for Body {}
impl DocOutput for Bytes {}
impl DocOutput for bytes::BytesMut {}
impl<T> DocOutput for Form<T> {}
impl DocOutput for HeaderMap {}
impl<K, V, const N: usize> DocOutput for [(K, V); N] {}
impl<I> DocOutput for AppendHeaders<I> {}
impl<E> DocOutput for Extension<E> {}

macro_rules! impl_tuples {
    ($($first:ident $(, $rest:ident)*;)+) => {
        $(impl<$first, $($rest),*> DocOutput for ($first, $($rest),*) {})+
    };
}

impl_tuples! {
    A, B;
    A, B, C;
    A, B, C, D;
    A, B, C, D, E;
    A, B, C, D, E, F;
}

impl DocError for StatusCode {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}

impl<T> DocError for (StatusCode, T) {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}

impl DocError for Infallible {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}

impl DocError for Redirect {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}

impl DocError for Response {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }
}
