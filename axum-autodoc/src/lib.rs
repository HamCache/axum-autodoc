//! Generate an `OpenAPI` 3.2 document, a Scalar or Swagger UI docs page and a typed TypeScript
//! client from plain axum handlers, with no per-handler annotations.
//!
//! Build the API on [`ApiRouter`], configure the document with [`OpenApi`] and call
//! [`finish`](ApiRouter::finish) with the state to get the `axum::Router` that serves your
//! routes and the docs routes. Each handler's inputs, output and typed error describe
//! themselves through [`DocInput`], [`DocOutput`] and [`DocError`].
//!
//! # A complete program
//!
//! Plain handlers, no annotations. This is `examples/hello.rs`:
//!
//! ```no_run
//! use axum::{Json, extract::Path};
//! use axum_autodoc::ApiRouter;
//! use schemars::JsonSchema;
//! use serde::Serialize;
//!
//! #[derive(Serialize, JsonSchema)]
//! struct User {
//!     id: u32,
//!     name: &'static str,
//! }
//!
//! async fn list_users() -> Json<Vec<User>> {
//!     Json(vec![User { id: 1, name: "Ann" }])
//! }
//!
//! async fn get_user(Path(id): Path<u32>) -> Json<User> {
//!     Json(User { id, name: "Ann" })
//! }
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let app = ApiRouter::new()
//!         .get("/users", list_users)
//!         .get("/users/{id}", get_user)
//!         .finish(());
//!     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
//!     axum::serve(listener, app).await?;
//!     Ok(())
//! }
//! ```
//!
//! Run it and open <http://localhost:3000/openapi>: the page lists both routes, with their
//! parameters and response shapes read from the handler signatures. The same router serves the
//! document at `/openapi/json`, and the TypeScript client at `/client.ts` with the `ts` feature.
//!
//! # The document without a server
//!
//! [`document`](ApiRouter::document) (absent in the disabled build) assembles the document from the routes, so a test or a build
//! step can read it without serving anything:
//!
//! ```
//! use axum::Json;
//! use axum_autodoc::{ApiRouter, OpenApi};
//!
//! async fn list_users() -> Json<Vec<String>> {
//!     Json(Vec::new())
//! }
//!
//! let api = ApiRouter::<()>::new()
//!     .openapi(OpenApi::new().title("Users").version("1.0.0"))
//!     .get("/users", list_users);
//!
//! # #[cfg(not(autodoc_disabled))]
//! # {
//! let document = api.document();
//! assert!(document.paths.contains_key("/users"));
//! # }
//!
//! let app: axum::Router = api.finish(());
//! ```
//!
//! # Where to go next
//!
//! - [`ApiRouter`] holds the routes: [`group`](ApiRouter::group), [`guard`](ApiRouter::guard),
//!   [`nest`](ApiRouter::nest) and [`merge`](ApiRouter::merge) organize them.
//! - [`OpenApi`] configures the document, the docs routes and the exports; [`Detail`] adds a
//!   summary, tags, security and examples to a route.
//! - [`error`] lists the error types, [`openapi`] the document types and [`routing`] the method
//!   routers.
//! - The guide is at <https://axum-autodoc.hamcache.work/>.
//!
//! # Features
//!
//! `macros` and `ts` are on by default. `garde`, `validator`, `jwt`, `multipart`, `sse`, `ws`,
//! `test-client`, `check-bodies` and `extra` add the items behind them; each is marked with its
//! feature on docs.rs.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, doc(auto_cfg(hide(autodoc_disabled))))]
#![warn(missing_docs)]

#[cfg(all(feature = "macros", autodoc_disabled))]
use inventory as _;

mod adapters;
mod application;
mod domain;

#[cfg(feature = "extra")]
pub use adapters::inbound::http::DocTypedHandler;
pub use adapters::inbound::http::{
    ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, Created, Detail, DocContext, DocError,
    DocHandler, DocInput, DocOutput, Documented, OpenApi, Provider, RejectionKind, RequestIssue,
    RequestRejection, ScalarRenderer, Status, SwaggerRenderer, api_key_matches,
};
pub use domain::{DocsPage, DocsRenderer, Method, OpenApiVersion, SecurityScheme};

pub mod openapi {
    //! The `OpenAPI` document as typed values: what [`ApiRouter::document`](crate::ApiRouter)
    //! returns and what an input, output or typed error writes through
    //! [`DocContext`](crate::DocContext).
    //!
    //! In the disabled build only the types that configuration also uses are here.
    #[cfg(not(autodoc_disabled))]
    pub use crate::domain::{
        Components, Contact, Document, Example, ExternalDocs, Info, Json, License, MediaType,
        Operation, Parameter, PathItem, RequestBody, Response, ResponseHeader, SecurityRequirement,
        Server, Tag,
    };
    pub use crate::domain::{Method, OAuthFlow, OAuthFlows, ParameterLocation, SecurityScheme};
}

pub mod routing {
    //! Method routers for [`ApiRouter::route`](crate::ApiRouter::route), shaped like
    //! `axum::routing`: `get(handler)`, `post(handler).put(other)`, `on(filter, handler)`,
    //! and the `*_service` forms, which serve a service without documenting it.
    //!
    //! ```
    //! use axum_autodoc::ApiRouter;
    //! use axum_autodoc::routing::{self, ApiMethodRouter, MethodFilter};
    //!
    //! async fn list_users() -> &'static str {
    //!     "[]"
    //! }
    //!
    //! async fn create_user() -> &'static str {
    //!     "created"
    //! }
    //!
    //! async fn sync_users() -> &'static str {
    //!     "synced"
    //! }
    //!
    //! async fn echo() -> &'static str {
    //!     "echo"
    //! }
    //!
    //! let users: ApiMethodRouter = routing::get(list_users).post(create_user);
    //! let sync = routing::on(MethodFilter::PUT.or(MethodFilter::PATCH), sync_users);
    //!
    //! let app: axum::Router = ApiRouter::new()
    //!     .route("/users", users)
    //!     .route("/sync", sync)
    //!     .route("/echo", routing::any(echo))
    //!     .finish(());
    //! ```
    pub use crate::adapters::inbound::http::routing::{
        ApiMethodRouter, MethodFilter, any, any_service, connect, connect_service, delete,
        delete_service, get, get_service, head, head_service, on, on_service, options,
        options_service, patch, patch_service, post, post_service, put, put_service, trace,
        trace_service,
    };
}

pub mod error {
    //! The error types the crate returns or answers requests with.
    #[cfg(feature = "ws")]
    pub use crate::adapters::inbound::http::SocketError;
    pub use crate::adapters::inbound::http::{ApiKeyRejection, FinishError};
    #[cfg(any(feature = "garde", feature = "validator"))]
    pub use crate::adapters::inbound::http::{BodyRejection, InputRejection};
    #[cfg(feature = "jwt")]
    pub use crate::adapters::outbound::{InvalidJwks, InvalidJwtSecret, SignTokenError};
    pub use crate::application::AuthenticateError;
    #[cfg(not(autodoc_disabled))]
    pub use crate::application::{ClientDisabled, ExportClientError};
    #[cfg(not(autodoc_disabled))]
    pub use crate::domain::{ArtifactWriteError, SerializeError};
    pub use crate::domain::{
        InvalidToken, Issue, MalformedRequest, MissingCredentials, PayloadTooLarge,
        UnknownOpenApiVersion, UnsupportedMediaType, ValidationError,
    };
}

#[cfg(feature = "validator")]
pub mod with_validator {
    //! The validated extractors for types that derive `Validate` from the
    //! [`validator`](https://docs.rs/validator) crate.
    //!
    //! They read, document and refuse a request exactly as the extractors at the crate root,
    //! which use garde. Pick the module when your types already use validator.
    //!
    //! A failed rule answers 400 with one issue per rule. Its `path` is the field, such as
    //! `addresses[0].city`, and its `message` the rule's `message` or, without one, the rule and
    //! its limits, such as `length (min: 3)`. The value that was sent is never repeated.
    pub use crate::adapters::inbound::http::with_validator::*;
}

/// `true` in a normal build and `false` in the disabled build, the one built with
/// `AXUM_AUTODOC_ENABLED=false`, where the documentation engine is left out.
///
/// ```
/// let port = 3000;
/// if axum_autodoc::ENABLED {
///     eprintln!("docs at http://localhost:{port}/openapi");
/// }
/// ```
pub const ENABLED: bool = cfg!(not(autodoc_disabled));

#[cfg(feature = "sse")]
pub use adapters::inbound::http::EventStream;
#[cfg(feature = "garde")]
pub use adapters::inbound::http::{Body, Cookies, Headers, Params, Query};
#[cfg(feature = "multipart")]
pub use adapters::inbound::http::{File, Upload};
#[cfg(feature = "ws")]
pub use adapters::inbound::http::{Socket, SocketConnection, SocketUpgrade};
#[cfg(feature = "test-client")]
pub use adapters::inbound::http::{TestClient, TestRequest, TestResponse};

#[cfg(feature = "jwt")]
pub use adapters::inbound::http::Auth;
#[cfg(feature = "jwt")]
pub use adapters::outbound::JwtKeys;
#[cfg(feature = "jwt")]
pub use jsonwebtoken;

#[cfg(feature = "macros")]
pub use axum_autodoc_macros::{DocError, api, api_impl};

/// Renders the TypeScript client for `document`, the same source the client route serves and
/// `export_ts` writes.
///
/// ```
/// use axum::Json;
/// use axum_autodoc::{ApiRouter, typescript_client};
///
/// async fn list_users() -> Json<Vec<String>> {
///     Json(Vec::new())
/// }
///
/// let document = ApiRouter::<()>::new().get("/users", list_users).document();
/// let client = typescript_client(&document);
/// assert!(client.contains("export const createClient"));
/// ```
#[cfg(all(feature = "ts", not(autodoc_disabled)))]
pub fn typescript_client(document: &openapi::Document) -> String {
    use domain::ClientRenderer;
    adapters::outbound::TypeScriptRenderer.render(document)
}

#[cfg(all(feature = "macros", not(autodoc_disabled)))]
#[doc(hidden)]
#[macro_export]
macro_rules! __route_meta {
    (handler: $handler:ident, $($rest:tt)*) => {
        $crate::__route_meta!(@emit {
            #[allow(deprecated)]
            fn __axum_autodoc_handler() -> &'static str {
                ::core::any::type_name_of_val(&$handler)
            }
        } $($rest)*);
    };
    (method: $handler:expr, $($rest:tt)*) => {
        $crate::__route_meta!(@emit {
            #[allow(deprecated)]
            fn __axum_autodoc_handler() -> &'static str {
                ::core::any::type_name_of_val(&$handler)
            }
        } $($rest)*);
    };
    (generic_method: $type_name:ident, $handler:ident, $($rest:tt)*) => {
        $crate::__route_meta!(@emit {
            fn __axum_autodoc_handler() -> &'static str {
                static KEY: ::std::sync::OnceLock<::std::string::String> =
                    ::std::sync::OnceLock::new();
                KEY.get_or_init(|| {
                    $crate::__private::scope_key(
                        ::core::any::type_name_of_val(&__axum_autodoc_handler),
                        ::core::concat!(
                            ::core::stringify!($type_name),
                            "::",
                            ::core::stringify!($handler)
                        ),
                    )
                })
                .as_str()
            }
        } $($rest)*);
    };
    (generic: $handler:ident, $($rest:tt)*) => {
        $crate::__route_meta!(@emit {
            fn __axum_autodoc_handler() -> &'static str {
                static KEY: ::std::sync::OnceLock<::std::string::String> =
                    ::std::sync::OnceLock::new();
                KEY.get_or_init(|| {
                    $crate::__private::scope_key(
                        ::core::any::type_name_of_val(&__axum_autodoc_handler),
                        ::core::stringify!($handler),
                    )
                })
                .as_str()
            }
        } $($rest)*);
    };
    (
        @emit { $($handler_fn:tt)* }
        responses: [$(($status:expr, $response:expr)),* $(,)?],
        summary: $summary:expr,
        description: $description:expr,
        tags: [$($tag:expr),* $(,)?],
        operation_id: $operation_id:expr,
        deprecated: $deprecated:expr,
        hidden: $hidden:expr,
        detail: $detail:expr $(,)?
    ) => {
        const _: () = {
            $($handler_fn)*

            $crate::__private::inventory::submit! {
                $crate::__private::RouteMeta {
                    handler: __axum_autodoc_handler,
                    summary: $summary,
                    description: $description,
                    tags: &[$($tag),*],
                    operation_id: $operation_id,
                    deprecated: $deprecated,
                    hidden: $hidden,
                    responses: &[$(($status, $response)),*],
                    detail: $detail,
                }
            }
        };
    };
}

#[cfg(all(feature = "macros", autodoc_disabled))]
#[doc(hidden)]
#[macro_export]
macro_rules! __route_meta {
    ($($tokens:tt)*) => {};
}

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "macros")]
    pub use crate::__route_meta as route_meta;
    #[cfg(feature = "macros")]
    pub use crate::adapters::inbound::http::describe_response;
    #[cfg(all(feature = "macros", not(autodoc_disabled)))]
    pub use crate::adapters::inbound::http::{RouteMeta, example_value, scope_key};
    #[cfg(all(feature = "macros", not(autodoc_disabled)))]
    pub use inventory;

    #[cfg(all(feature = "macros", not(autodoc_disabled)))]
    pub fn describe_response_header<T: schemars::JsonSchema + ?Sized>(
        cx: &mut crate::DocContext<'_>,
        status: u16,
        name: &str,
        description: &str,
    ) {
        let schema = cx.output_schema::<T>();
        let response = cx
            .operation()
            .responses
            .entry(status)
            .or_insert_with(|| crate::domain::Response::empty(""));
        crate::domain::ResponseHeader {
            description: Some(description.to_string()),
            required: false,
            schema,
        }
        .insert_into(&mut response.headers, name);
    }

    #[cfg(all(feature = "macros", autodoc_disabled))]
    pub fn describe_response_header<T: ?Sized>(
        _cx: &mut crate::DocContext<'_>,
        _status: u16,
        _name: &str,
        _description: &str,
    ) {
    }
}
