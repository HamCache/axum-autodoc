#![allow(clippy::type_complexity, clippy::too_many_lines)]

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::extract::{
    ConnectInfo, Extension, Form, MatchedPath, NestedPath, OriginalUri, Path, Query, RawForm,
    RawPathParams, RawQuery, Request, State,
};
use axum::http::Extensions;
use axum::http::request::Parts as RequestParts;
use axum::http::response::Parts;
use axum::http::{HeaderMap, Method, Response, StatusCode, Uri, Version};
use axum::response::{AppendHeaders, ErrorResponse, Html, Redirect};
use axum_autodoc::{DocError, DocInput, DocOutput};
use bytes::BytesMut;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::convert::Infallible;
use std::net::SocketAddr;

#[derive(Serialize, Deserialize, JsonSchema)]
struct User {
    name: String,
}

type OneTuple = (Json<User>,);

const ROWS: &[&str] = &[
    "Json<T>",
    "Form<T>",
    "Path<T>",
    "Query<T>",
    "String",
    "Bytes",
    "Body",
    "RawForm",
    "RawPathParams",
    "Multipart",
    "WebSocketUpgrade",
    "State",
    "Extension",
    "ConnectInfo",
    "HeaderMap",
    "Method",
    "Uri",
    "OriginalUri",
    "MatchedPath",
    "NestedPath",
    "RawQuery",
    "Request",
    "Parts",
    "Version",
    "Option<T>",
    "Result<T, T::Rejection>",
    "axum_extra::TypedHeader<H>",
    "CookieJar",
    "SignedCookieJar<K>",
    "PrivateCookieJar<K>",
    "axum_extra::extract::Host",
    "axum_extra::extract::{Query<T>, OptionalQuery<T>, Form<T>}",
    "axum_extra::extract::WithRejection<E, R>",
    "JsonLines<S>",
    "Either",
    "Either8",
    "Html<T>",
    "&'static str",
    "Cow<'static, str>",
    "Box<str>",
    "BytesMut",
    "Vec<u8>",
    "Box<[u8]>",
    "Cow<'static, [u8]>",
    "&'static [u8]",
    "[u8; N]",
    "[(K, V); N]",
    "AppendHeaders<I>",
    "Extension<T>",
    "Extensions",
    "Chain<T, U>",
    "(Extension<T>, U)",
    "U",
    "StatusCode",
    "(Parts, P1.., U)",
    "(Response<()>, P1.., U)",
    "Result<T, E>",
    "E",
    "(StatusCode, String)",
    "(StatusCode, &'static str)",
    "(StatusCode, Json<U>)",
    "Infallible",
    "Response",
    "Redirect",
    "ErasedJson",
    "Attachment<T>",
    "axum::response::NoContent",
    "JavaScript<T>",
    "Css<T>",
    "Wasm<T>",
    "Response<B>",
    "ErrorResponse",
    "Result<T, String>",
    "Result<T, &'static str>",
    "Result<T, Box<str>>",
    "Result<T, Cow<'static, str>>",
    "Result<T, Json<E>>",
    "JsonRejection",
    "FormRejection",
    "RawFormRejection",
    "QueryRejection",
    "PathRejection",
    "RawPathParamsRejection",
    "BytesRejection",
    "StringRejection",
    "ExtensionRejection",
    "MatchedPathRejection",
    "NestedPathRejection",
    "MultipartRejection",
    "MultipartError",
    "axum_extra::typed_header::TypedHeaderRejection",
    "axum_extra::extract::QueryRejection",
    "axum_extra::extract::OptionalQueryRejection",
    "axum_extra::extract::FormRejection",
    "(T,)",
];

fn input<T: DocInput>() {}

fn output<T: DocOutput>() {}

fn error<E: DocError>() {}

macro_rules! bind {
    (@ input $ty:ty) => {
        input::<$ty>()
    };
    (@ output $ty:ty) => {
        output::<$ty>()
    };
    (@ error $ty:ty) => {
        error::<$ty>()
    };
    ($names:ident, $cfg:meta, $name:literal $(, $kind:ident $ty:ty)* $(,)?) => {
        $names.push($name);
        #[cfg($cfg)]
        {
            $(bind!(@ $kind $ty);)*
        }
    };
}

macro_rules! ladder_bare {
    ([$($acc:ty,)*];) => {};
    ([$($acc:ty,)*]; $next:ty, $($rest:ty,)*) => {
        output::<($($acc,)* $next, Json<User>)>();
        ladder_bare!([$($acc,)* $next,]; $($rest,)*);
    };
}

macro_rules! ladder {
    ($lead:ty; [$($acc:ty,)*];) => {};
    ($lead:ty; [$($acc:ty,)*]; $next:ty, $($rest:ty,)*) => {
        output::<($lead, $($acc,)* $next, Json<User>)>();
        ladder!($lead; [$($acc,)* $next,]; $($rest,)*);
    };
}

macro_rules! sixteen_parts {
    ($ladder:ident $(($lead:ty))?) => {
        $ladder!($($lead;)? [];
            HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap,
            HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap, HeaderMap,
        )
    };
}

fn lead_forms() {
    sixteen_parts!(ladder_bare);
    sixteen_parts!(ladder(StatusCode));
    sixteen_parts!(ladder(Parts));
    sixteen_parts!(ladder(Response<()>));
}

fn bound_rows() -> Vec<&'static str> {
    let mut n = Vec::new();
    bind!(n, all(), "Json<T>", input Json<User>, output Json<User>);
    bind!(n, all(), "Form<T>", input Form<User>, output Form<User>);
    bind!(n, all(), "Path<T>", input Path<u32>);
    bind!(n, all(), "Query<T>", input Query<User>);
    bind!(n, all(), "String", input String, output String);
    bind!(n, all(), "Bytes", input Bytes, output Bytes);
    bind!(n, all(), "Body", input Body, output Body);
    bind!(n, all(), "RawForm", input RawForm);
    bind!(n, all(), "RawPathParams", input RawPathParams);
    bind!(n, feature = "multipart", "Multipart", input axum::extract::Multipart);
    bind!(n, feature = "ws", "WebSocketUpgrade", input axum::extract::WebSocketUpgrade);
    bind!(n, all(), "State", input State<()>);
    bind!(n, all(), "Extension", input Extension<User>);
    bind!(n, all(), "ConnectInfo", input ConnectInfo<SocketAddr>);
    bind!(n, all(), "HeaderMap", input HeaderMap, output HeaderMap);
    bind!(n, all(), "Method", input Method);
    bind!(n, all(), "Uri", input Uri);
    bind!(n, all(), "OriginalUri", input OriginalUri);
    bind!(n, all(), "MatchedPath", input MatchedPath);
    bind!(n, all(), "NestedPath", input NestedPath);
    bind!(n, all(), "RawQuery", input RawQuery);
    bind!(n, all(), "Request", input Request);
    bind!(n, all(), "Parts", input RequestParts, output Parts);
    bind!(n, all(), "Version", input Version);
    bind!(n, all(), "Option<T>", input Option<Json<User>>);
    bind!(n, all(), "Result<T, T::Rejection>", input Result<Json<User>, JsonRejection>);
    bind!(
        n, feature = "extra", "axum_extra::TypedHeader<H>",
        input axum_extra::TypedHeader<axum_extra::headers::ETag>,
        output axum_extra::TypedHeader<axum_extra::headers::ETag>
    );
    bind!(
        n, feature = "extra", "CookieJar",
        input axum_extra::extract::cookie::CookieJar,
        output axum_extra::extract::cookie::CookieJar
    );
    bind!(
        n, feature = "extra", "SignedCookieJar<K>",
        input axum_extra::extract::cookie::SignedCookieJar,
        output axum_extra::extract::cookie::SignedCookieJar
    );
    bind!(
        n, feature = "extra", "PrivateCookieJar<K>",
        input axum_extra::extract::cookie::PrivateCookieJar,
        output axum_extra::extract::cookie::PrivateCookieJar
    );
    #[allow(deprecated)]
    {
        bind!(
            n, feature = "extra", "axum_extra::extract::Host",
            input axum_extra::extract::Host
        );
    }
    bind!(
        n, feature = "extra", "axum_extra::extract::{Query<T>, OptionalQuery<T>, Form<T>}",
        input axum_extra::extract::Query<User>,
        input axum_extra::extract::OptionalQuery<User>,
        input axum_extra::extract::Form<User>
    );
    bind!(
        n, feature = "extra", "axum_extra::extract::WithRejection<E, R>",
        input axum_extra::extract::WithRejection<Json<User>, JsonRejection>
    );
    bind!(
        n, feature = "extra", "JsonLines<S>",
        input axum_extra::extract::JsonLines<User, axum_extra::json_lines::AsExtractor>,
        output axum_extra::extract::JsonLines<
            futures_util::stream::Empty<Result<User, Infallible>>,
            axum_extra::json_lines::AsResponse,
        >
    );
    bind!(
        n, feature = "extra", "Either",
        input axum_extra::either::Either<Json<User>, String>,
        output axum_extra::either::Either<Json<User>, String>
    );
    bind!(
        n, feature = "extra", "Either8",
        input axum_extra::either::Either8<
            Json<User>, String, Bytes, Body, Option<Json<User>>, RawQuery, Method, Uri,
        >,
        output axum_extra::either::Either8<
            Json<User>, String, Bytes, StatusCode, Redirect, Html<String>, Body, (),
        >
    );
    bind!(n, all(), "Html<T>", output Html<String>);
    bind!(n, all(), "&'static str", output &'static str);
    bind!(n, all(), "Cow<'static, str>", output Cow<'static, str>);
    bind!(n, all(), "Box<str>", output Box<str>);
    bind!(n, all(), "BytesMut", output BytesMut);
    bind!(n, all(), "Vec<u8>", output Vec<u8>);
    bind!(n, all(), "Box<[u8]>", output Box<[u8]>);
    bind!(n, all(), "Cow<'static, [u8]>", output Cow<'static, [u8]>);
    bind!(n, all(), "&'static [u8]", output &'static [u8]);
    bind!(n, all(), "[u8; N]", output [u8; 4], output &'static [u8; 4]);
    bind!(n, all(), "[(K, V); N]", output [(&'static str, &'static str); 2]);
    bind!(n, all(), "AppendHeaders<I>", output AppendHeaders<[(&'static str, &'static str); 1]>);
    bind!(n, all(), "Extension<T>", output Extension<User>);
    bind!(n, all(), "Extensions", output Extensions);
    bind!(n, all(), "Chain<T, U>", output bytes::buf::Chain<Bytes, Bytes>);
    bind!(
        n,
        all(),
        "(Extension<T>, U)",
        output(Extension<User>, Json<User>)
    );
    bind!(n, all(), "U", output Json<User>);
    bind!(n, all(), "StatusCode", output StatusCode, error StatusCode);
    n.push("(Parts, P1.., U)");
    n.push("(Response<()>, P1.., U)");
    lead_forms();
    bind!(n, all(), "Result<T, E>", output Result<Json<User>, StatusCode>);
    bind!(n, all(), "E", error StatusCode);
    bind!(
        n, all(), "(StatusCode, String)",
        output (StatusCode, String),
        output Result<Json<User>, (StatusCode, String)>,
        error (StatusCode, String)
    );
    bind!(
        n, all(), "(StatusCode, &'static str)",
        output Result<Json<User>, (StatusCode, &'static str)>,
        error (StatusCode, &'static str)
    );
    bind!(
        n, all(), "(StatusCode, Json<U>)",
        output Result<Json<User>, (StatusCode, Json<User>)>,
        error (StatusCode, Json<User>)
    );
    bind!(n, all(), "Infallible", output Infallible, error Infallible);
    bind!(
        n, all(), "Response",
        output axum::response::Response,
        error axum::response::Response
    );
    bind!(n, all(), "Redirect", output Redirect, error Redirect);
    bind!(
        n, feature = "extra", "ErasedJson",
        output axum_extra::response::ErasedJson
    );
    bind!(
        n, feature = "extra", "Attachment<T>",
        output axum_extra::response::Attachment<String>
    );
    bind!(n, all(), "axum::response::NoContent", output axum::response::NoContent);
    bind!(
        n, feature = "extra", "JavaScript<T>",
        output axum_extra::response::JavaScript<String>
    );
    bind!(n, feature = "extra", "Css<T>", output axum_extra::response::Css<String>);
    bind!(n, feature = "extra", "Wasm<T>", output axum_extra::response::Wasm<Bytes>);
    bind!(
        n, all(), "Response<B>",
        output Response<String>,
        output Response<Body>,
        output Response<()>
    );
    bind!(n, all(), "ErrorResponse", error ErrorResponse);
    bind!(n, all(), "Result<T, String>", output Result<Json<User>, String>, error String);
    bind!(
        n, all(), "Result<T, &'static str>",
        output Result<Json<User>, &'static str>,
        error &'static str
    );
    bind!(n, all(), "Result<T, Box<str>>", output Result<Json<User>, Box<str>>, error Box<str>);
    bind!(
        n, all(), "Result<T, Cow<'static, str>>",
        output Result<Json<User>, Cow<'static, str>>,
        error Cow<'static, str>
    );
    bind!(
        n, all(), "Result<T, Json<E>>",
        output Result<Json<User>, Json<User>>,
        error Json<User>
    );
    bind!(n, all(), "JsonRejection", error JsonRejection);
    bind!(n, all(), "FormRejection", error FormRejection);
    bind!(n, all(), "RawFormRejection", error RawFormRejection);
    bind!(n, all(), "QueryRejection", error QueryRejection);
    bind!(n, all(), "PathRejection", error PathRejection);
    bind!(n, all(), "RawPathParamsRejection", error RawPathParamsRejection);
    bind!(n, all(), "BytesRejection", error BytesRejection);
    bind!(n, all(), "StringRejection", error StringRejection);
    bind!(n, all(), "ExtensionRejection", error ExtensionRejection);
    bind!(n, all(), "MatchedPathRejection", error MatchedPathRejection);
    bind!(n, all(), "NestedPathRejection", error NestedPathRejection);
    bind!(
        n, feature = "multipart", "MultipartRejection",
        error axum::extract::multipart::MultipartRejection
    );
    bind!(
        n, feature = "multipart", "MultipartError",
        error axum::extract::multipart::MultipartError
    );
    bind!(
        n, feature = "extra", "axum_extra::typed_header::TypedHeaderRejection",
        error axum_extra::typed_header::TypedHeaderRejection
    );
    bind!(
        n, feature = "extra", "axum_extra::extract::QueryRejection",
        error axum_extra::extract::QueryRejection
    );
    bind!(
        n, feature = "extra", "axum_extra::extract::OptionalQueryRejection",
        error axum_extra::extract::OptionalQueryRejection
    );
    bind!(
        n, feature = "extra", "axum_extra::extract::FormRejection",
        error axum_extra::extract::FormRejection
    );
    bind!(n, all(), "(T,)", output OneTuple);
    n
}

#[test]
fn every_row_is_bound_once() {
    let bound = bound_rows();
    assert_eq!(bound, ROWS);
}

#[test]
fn rows_have_no_duplicates() {
    let set: BTreeSet<&str> = ROWS.iter().copied().collect();
    assert_eq!(set.len(), ROWS.len());
}
