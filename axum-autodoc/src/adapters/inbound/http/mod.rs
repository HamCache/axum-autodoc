#[cfg(feature = "jwt")]
mod auth;
#[cfg(feature = "extra")]
mod extra;
#[cfg(feature = "garde")]
mod headers;
#[cfg(feature = "multipart")]
mod multipart;
mod rejection;
mod responses;
mod routing;
#[cfg(feature = "sse")]
mod sse;
mod status;
#[cfg(feature = "test-client")]
mod test_client;
#[cfg(feature = "garde")]
mod validated;
#[cfg(feature = "ws")]
mod ws;

#[cfg(not(autodoc_disabled))]
mod config;
#[cfg(not(autodoc_disabled))]
mod context;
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

#[cfg(feature = "jwt")]
pub use auth::Auth;
#[cfg(feature = "garde")]
pub use headers::{Cookies, Headers};
#[cfg(feature = "multipart")]
pub use multipart::{File, Upload};
pub use rejection::{RejectionKind, RequestIssue, RequestRejection};
pub use responses::{Created, NoContent};
#[cfg(feature = "sse")]
pub use sse::EventStream;
pub use status::Status;
#[cfg(feature = "test-client")]
pub use test_client::{TestClient, TestRequest, TestResponse};
#[cfg(feature = "garde")]
pub use validated::{Body, BodyRejection, InputRejection, Params, Query};
#[cfg(feature = "ws")]
pub use ws::{Socket, SocketConnection, SocketError, SocketUpgrade};

#[cfg(not(autodoc_disabled))]
pub use crate::adapters::outbound::{ScalarRenderer, SwaggerRenderer};
#[cfg(not(autodoc_disabled))]
pub use config::{Detail, OpenApi, Provider};
#[cfg(not(autodoc_disabled))]
pub use context::DocContext;
#[cfg(not(autodoc_disabled))]
pub use handler::DocHandler;
#[cfg(not(autodoc_disabled))]
pub use input::DocInput;
#[cfg(all(feature = "macros", not(autodoc_disabled)))]
pub use meta::{scope_key, RouteMeta};
#[cfg(not(autodoc_disabled))]
pub use output::{DocError, DocOutput};
#[cfg(not(autodoc_disabled))]
pub use router::{ApiRouter, FinishError};

#[cfg(autodoc_disabled)]
pub use disabled::{
    ApiRouter, Detail, DocContext, DocError, DocHandler, DocInput, DocOutput, FinishError, OpenApi,
    Provider, ScalarRenderer, SwaggerRenderer,
};
