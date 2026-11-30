use super::docs::{DocError, DocInput, DocOutput};
use crate::adapters::inbound::http::{Created, NoContent};
use axum::body::Bytes;
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, OriginalUri, Path, Query, RawQuery, Request, State,
};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Html;
use axum::Json;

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
impl DocInput for HeaderMap {}
impl DocInput for Method {}
impl DocInput for Uri {}
impl DocInput for OriginalUri {}
impl DocInput for MatchedPath {}
impl DocInput for RawQuery {}
impl DocInput for Request {}

impl<T> DocOutput for Json<T> {}
impl<T> DocOutput for Created<T> {}
impl DocOutput for NoContent {}
impl DocOutput for () {}
impl DocOutput for String {}
impl DocOutput for &'static str {}
impl<T> DocOutput for Html<T> {}
impl<T: DocOutput, E: DocError> DocOutput for Result<T, E> {}
