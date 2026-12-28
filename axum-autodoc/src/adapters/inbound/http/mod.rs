mod api_key;
#[cfg(feature = "jwt")]
mod auth;
#[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
mod body_check;
mod cookies;
#[cfg(feature = "extra")]
mod extra;
#[cfg(any(feature = "garde", feature = "validator"))]
mod header_fields;
#[cfg(feature = "multipart")]
mod multipart;
#[cfg(any(feature = "garde", feature = "validator"))]
mod reading;
mod rejection;
mod responses;
pub(crate) mod routing;
#[cfg(feature = "sse")]
mod sse;
mod status;
#[cfg(feature = "test-client")]
mod test_client;
#[cfg(all(feature = "extra", not(autodoc_disabled)))]
mod typed_routing;
#[cfg(feature = "garde")]
mod validated;
#[cfg(feature = "validator")]
pub mod with_validator;
#[cfg(feature = "ws")]
mod ws;

#[cfg(not(autodoc_disabled))]
mod config;
#[cfg(not(autodoc_disabled))]
mod context;
#[cfg(not(autodoc_disabled))]
mod documented;
#[cfg(not(autodoc_disabled))]
mod handler;
#[cfg(not(autodoc_disabled))]
mod input;
#[cfg(all(feature = "macros", not(autodoc_disabled)))]
mod meta;
#[cfg(not(autodoc_disabled))]
mod output;
#[cfg(not(autodoc_disabled))]
mod router;

#[cfg(autodoc_disabled)]
mod disabled;

pub use api_key::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiKeyRejection, api_key_matches};
#[cfg(feature = "jwt")]
pub use auth::Auth;
#[cfg(feature = "multipart")]
pub use multipart::File;
#[cfg(any(feature = "garde", feature = "validator"))]
pub use reading::{BodyRejection, InputRejection};
pub use rejection::{RejectionKind, RequestIssue, RequestRejection};
pub use responses::Created;
#[cfg(feature = "sse")]
pub use sse::EventStream;
pub use status::Status;
#[cfg(feature = "test-client")]
pub use test_client::{TestClient, TestRequest, TestResponse};
#[cfg(feature = "multipart")]
pub use validated::Upload;
#[cfg(feature = "garde")]
pub use validated::{Body, Cookies, Headers, Params, Query};
#[cfg(feature = "ws")]
pub use ws::{Socket, SocketConnection, SocketError, SocketUpgrade};

pub use crate::adapters::outbound::{ScalarRenderer, SwaggerRenderer};
#[cfg(not(autodoc_disabled))]
pub use config::{Detail, OpenApi, Provider};
#[cfg(not(autodoc_disabled))]
pub use context::DocContext;
#[cfg(not(autodoc_disabled))]
pub use documented::Documented;
#[cfg(all(feature = "macros", not(autodoc_disabled)))]
pub use documented::describe_response;
#[cfg(not(autodoc_disabled))]
pub use handler::DocHandler;
#[cfg(not(autodoc_disabled))]
pub use input::DocInput;
#[cfg(all(feature = "macros", not(autodoc_disabled)))]
pub use meta::{RouteMeta, example_value, scope_key};
#[cfg(not(autodoc_disabled))]
pub use output::{DocError, DocOutput};
#[cfg(not(autodoc_disabled))]
pub use router::{ApiRouter, FinishError};
#[cfg(all(feature = "extra", not(autodoc_disabled)))]
pub use typed_routing::DocTypedHandler;

#[cfg(all(feature = "extra", autodoc_disabled))]
pub use disabled::DocTypedHandler;
#[cfg(all(feature = "macros", autodoc_disabled))]
pub use disabled::describe_response;
#[cfg(autodoc_disabled)]
pub use disabled::{
    ApiRouter, Detail, DocContext, DocError, DocHandler, DocInput, DocOutput, Documented,
    FinishError, OpenApi, Provider,
};
