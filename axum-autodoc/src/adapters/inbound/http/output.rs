use super::context::DocContext;
use super::input::{
    BAD_REQUEST_REJECTIONS, BODY_REJECTIONS, PATH_REJECTIONS, RAW_FORM_REJECTIONS,
    SERVER_REJECTIONS, TEXT_REJECTIONS, binary_schema,
};
use super::responses::Created;
#[allow(deprecated)]
use super::responses::NoContent;
use super::status::{describe_moved, describe_redirect};
use crate::domain::{Json as Schema, Operation, ResponseHeader};
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::Extension;
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::http::response::Parts as ResponseParts;
use axum::http::{Extensions, HeaderMap, Response as HttpResponse, StatusCode};
use axum::response::{AppendHeaders, ErrorResponse, Html, Redirect, Response};
use bytes::buf::Chain;
use schemars::JsonSchema;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::convert::Infallible;

/// A handler return type that describes its responses: the output of a documented route.
///
/// The crate implements it for axum's responses (`Json<T>`, `Html<T>`, `String`, `Redirect`,
/// `(StatusCode, T)`, response tuples, `Result<T, E>` with a typed error `E`, and more). Implement
/// it for your own `IntoResponse` type; [`Documented`](crate::Documented) documents a response
/// you cannot implement it for.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::{IntoResponse, Response};
/// use axum_autodoc::{ApiRouter, DocContext, DocOutput};
///
/// struct Teapot;
///
/// impl IntoResponse for Teapot {
///     fn into_response(self) -> Response {
///         (StatusCode::IM_A_TEAPOT, "short and stout").into_response()
///     }
/// }
///
/// impl DocOutput for Teapot {
///     fn describe(cx: &mut DocContext<'_>) {
///         cx.content_response::<String>(418, "text/plain");
///     }
/// }
///
/// async fn brew() -> Teapot {
///     Teapot
/// }
///
/// let document = ApiRouter::<()>::new().get("/brew", brew).document();
/// let (_, _, operation) = document.operations().next().unwrap();
/// assert!(operation.responses.contains_key(&418));
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be documented as a response",
    label = "this return type has no response documentation",
    note = "a handler's return type is documented when it implements `DocOutput`; `Json<T>`, `StatusCode`, `String`, `Html<T>` and tuples of them already do",
    note = "for your own response type, document it by implementing `DocOutput` for it, or by returning it wrapped in `Documented`; with the `macros` feature, `#[api(response(.., body = ..))]` documents it",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocOutput {
    /// Adds this output's responses to the operation.
    fn describe(cx: &mut DocContext<'_>);
}

/// A typed error: the `E` of a `Result<T, E>` handler, which lists its statuses once in
/// `responses()` so every handler returning it gets them.
///
/// With the `macros` feature, `#[derive(DocError)]` writes the implementation for an enum.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::{IntoResponse, Response};
/// use axum_autodoc::{ApiRouter, DocError};
///
/// enum FindUserError {
///     NotFound,
/// }
///
/// impl IntoResponse for FindUserError {
///     fn into_response(self) -> Response {
///         match self {
///             Self::NotFound => StatusCode::NOT_FOUND.into_response(),
///         }
///     }
/// }
///
/// impl DocError for FindUserError {
///     fn responses() -> Vec<(u16, &'static str)> {
///         vec![(404, "No user has this id")]
///     }
/// }
///
/// async fn find_user() -> Result<String, FindUserError> {
///     Err(FindUserError::NotFound)
/// }
///
/// let document = ApiRouter::<()>::new().get("/user", find_user).document();
/// let (_, _, operation) = document.operations().next().unwrap();
/// assert_eq!(operation.responses[&404].description, "No user has this id");
/// ```
pub trait DocError {
    /// The statuses this error answers with, each with its description; an empty description
    /// becomes the status's reason phrase.
    fn responses() -> Vec<(u16, &'static str)>;

    /// Adds this error's responses to the operation: by default one response with no content per
    /// entry of [`responses`](Self::responses). Override it to document bodies.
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
    add_part_headers(cx, saved, target, &add);
}

fn add_part_headers(
    cx: &mut DocContext<'_>,
    saved: BTreeMap<u16, crate::domain::Response>,
    target: Option<u16>,
    add: &dyn Fn(&mut BTreeMap<String, ResponseHeader>),
) {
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
impl DocPart for Extensions {}
impl DocPart for () {}

impl<P: DocPart> DocPart for Option<P> {
    fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
        let mut added = BTreeMap::new();
        P::add_headers(&mut added);
        for (name, mut header) in added {
            header.required = false;
            header.insert_into(headers, &name);
        }
    }
}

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

#[allow(deprecated)]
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

impl DocOutput for Extensions {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(200, "");
    }
}

impl<T, U> DocOutput for Chain<T, U> {
    fn describe(cx: &mut DocContext<'_>) {
        octet_stream(cx);
    }
}

fn adds_headers(add: fn(&mut BTreeMap<String, ResponseHeader>)) -> bool {
    let mut probe = BTreeMap::new();
    add(&mut probe);
    !probe.is_empty()
}

fn describe_one_part<T: DocOutput>(
    cx: &mut DocContext<'_>,
    target: Option<u16>,
    add: fn(&mut BTreeMap<String, ResponseHeader>),
) {
    if adds_headers(add) {
        describe_with_headers::<T>(cx, target, add);
        return;
    }
    match target {
        Some(target) => describe_moved::<T>(cx, target),
        None => T::describe(cx),
    }
}

macro_rules! impl_part_tuples {
    ($describe:ident; $($part:ident),+) => {
        impl<$($part: DocPart,)+> DocPart for ($($part,)+) {
            fn add_headers(headers: &mut BTreeMap<String, ResponseHeader>) {
                $($part::add_headers(headers);)+
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for ($($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                $describe::<T>(cx, None, <($($part,)+) as DocPart>::add_headers);
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for (StatusCode, $($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                $describe::<T>(
                    cx,
                    Some(Operation::DEFAULT_STATUS),
                    <($($part,)+) as DocPart>::add_headers,
                );
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for (ResponseParts, $($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                <(StatusCode, $($part,)+ T) as DocOutput>::describe(cx);
            }
        }

        impl<$($part: DocPart,)+ T: DocOutput> DocOutput for (HttpResponse<()>, $($part,)+ T) {
            fn describe(cx: &mut DocContext<'_>) {
                <(StatusCode, $($part,)+ T) as DocOutput>::describe(cx);
            }
        }
    };
}

impl_part_tuples!(describe_one_part; P1);
impl_part_tuples!(describe_with_headers; P1, P2);
impl_part_tuples!(describe_with_headers; P1, P2, P3);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12);
impl_part_tuples!(describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13);
impl_part_tuples!(
    describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14
);
impl_part_tuples!(
    describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14, P15
);
impl_part_tuples!(
    describe_with_headers; P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14, P15, P16
);

impl<T: DocOutput> DocOutput for (StatusCode, T) {
    fn describe(cx: &mut DocContext<'_>) {
        describe_moved::<T>(cx, Operation::DEFAULT_STATUS);
    }
}

impl<T: DocOutput> DocOutput for (ResponseParts, T) {
    fn describe(cx: &mut DocContext<'_>) {
        <(StatusCode, T) as DocOutput>::describe(cx);
    }
}

impl<T: DocOutput> DocOutput for (HttpResponse<()>, T) {
    fn describe(cx: &mut DocContext<'_>) {
        <(StatusCode, T) as DocOutput>::describe(cx);
    }
}

impl<T: DocOutput> DocOutput for (T,) {
    fn describe(cx: &mut DocContext<'_>) {
        T::describe(cx);
    }
}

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

impl DocError for ErrorResponse {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.response(Operation::DEFAULT_STATUS, "");
    }
}

macro_rules! text_errors {
    ($($text:ty),+) => {
        $(impl DocError for $text {
            fn responses() -> Vec<(u16, &'static str)> {
                Vec::new()
            }

            fn describe(cx: &mut DocContext<'_>) {
                cx.content_response::<String>(200, "text/plain");
            }
        })+
    };
}

text_errors!(String, &'static str, Box<str>, Cow<'static, str>);

impl<E: JsonSchema> DocError for Json<E> {
    fn responses() -> Vec<(u16, &'static str)> {
        Vec::new()
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<E>(200, "application/json");
    }
}

macro_rules! plain_errors {
    ($($rejection:ty => $statuses:expr;)+) => {
        $(impl DocError for $rejection {
            fn responses() -> Vec<(u16, &'static str)> {
                $statuses.iter().map(|status| (*status, "")).collect()
            }

            fn describe(cx: &mut DocContext<'_>) {
                $crate::adapters::inbound::http::input::plain_rejections(cx, &$statuses);
            }
        })+
    };
}

#[cfg(feature = "extra")]
pub(crate) use plain_errors;

plain_errors! {
    JsonRejection => BODY_REJECTIONS;
    FormRejection => BODY_REJECTIONS;
    RawFormRejection => RAW_FORM_REJECTIONS;
    QueryRejection => BAD_REQUEST_REJECTIONS;
    PathRejection => PATH_REJECTIONS;
    RawPathParamsRejection => PATH_REJECTIONS;
    BytesRejection => TEXT_REJECTIONS;
    StringRejection => TEXT_REJECTIONS;
    ExtensionRejection => SERVER_REJECTIONS;
    MatchedPathRejection => SERVER_REJECTIONS;
    NestedPathRejection => SERVER_REJECTIONS;
}

#[cfg(feature = "multipart")]
plain_errors! {
    axum::extract::multipart::MultipartRejection => BAD_REQUEST_REJECTIONS;
    axum::extract::multipart::MultipartError => super::input::MULTIPART_ERRORS;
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
