use super::DocContext;
use crate::domain::{
    Issue, MalformedRequest, PayloadTooLarge, UnsupportedMediaType, ValidationError,
};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use schemars::JsonSchema;
use serde::Serialize;

/// The `error` field of a request rejection: which kind of failure it reports.
///
/// | Variant | Written as | Status |
/// | --- | --- | --- |
/// | `Validation` | `validation` | 400, a validation rule failed |
/// | `Malformed` | `malformed` | 400, a request part could not be parsed |
/// | `UnsupportedMediaType` | `unsupported_media_type` | 415 |
/// | `PayloadTooLarge` | `payload_too_large` | 413 |
/// | `Unauthorized` | `unauthorized` | 401, from `Auth` or `ApiKey` |
///
/// ```
/// use axum_autodoc::RejectionKind;
///
/// let written = serde_json::to_string(&RejectionKind::PayloadTooLarge).unwrap();
/// assert_eq!(written, "\"payload_too_large\"");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "")]
#[allow(
    missing_docs,
    reason = "a variant's doc comment would turn the published enum schema into a oneOf"
)]
#[non_exhaustive]
pub enum RejectionKind {
    Validation,
    Malformed,
    UnsupportedMediaType,
    PayloadTooLarge,
    Unauthorized,
}

/// One failure inside a request rejection.
///
/// A failure with no place in the request, such as an unsupported content type, has an empty
/// `path`.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::UnsupportedMediaType;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let response = UnsupportedMediaType("application/json".to_string()).into_response();
/// assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
///
/// let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
/// let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
/// assert_eq!(body["issues"][0]["path"], "");
/// assert_eq!(
///     body["issues"][0]["message"],
///     "unsupported media type, expected application/json"
/// );
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(description = "")]
#[non_exhaustive]
pub struct RequestIssue {
    /// Where the failure is, for example `address.city`; empty when the whole request failed.
    #[schemars(description = "")]
    pub path: String,
    /// What failed, in words.
    #[schemars(description = "")]
    pub message: String,
}

/// The JSON body validated extractors, `Auth` and `ApiKey` answer a failed request with, published in
/// the document.
///
/// A client that sends a body the extractor cannot parse gets the status and this body, here
/// the 400 of a `Body` extractor:
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::MalformedRequest;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let response = MalformedRequest("expected a number".to_string()).into_response();
/// assert_eq!(response.status(), StatusCode::BAD_REQUEST);
///
/// let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
/// assert_eq!(
///     bytes,
///     r#"{"error":"malformed","issues":[{"path":"","message":"expected a number"}]}"#
/// );
/// # }
/// ```
///
/// A failed validation rule is the same body with `"error": "validation"` and one issue per rule:
///
/// ```json
/// { "error": "validation", "issues": [{ "path": "email", "message": "not a valid email" }] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(description = "")]
#[non_exhaustive]
pub struct RequestRejection {
    /// The kind of failure, which decides the status.
    #[schemars(description = "")]
    pub error: RejectionKind,
    /// Every failure found, one entry each.
    #[schemars(description = "")]
    pub issues: Vec<RequestIssue>,
}

impl RequestRejection {
    pub(crate) fn new(error: RejectionKind, issues: Vec<RequestIssue>) -> Self {
        Self { error, issues }
    }

    pub(crate) fn message(error: RejectionKind, message: String) -> Self {
        Self::new(
            error,
            vec![RequestIssue {
                path: String::new(),
                message,
            }],
        )
    }

    pub(crate) fn respond(self, status: StatusCode) -> Response {
        (status, Json(self)).into_response()
    }

    /// Documents a request rejection as the `application/json` response for `status`, for
    /// your own extractor that answers with one.
    ///
    /// ```
    /// use axum::extract::FromRequestParts;
    /// use axum::http::request::Parts;
    /// use axum::response::{IntoResponse, Response};
    /// use axum_autodoc::error::MalformedRequest;
    /// use axum_autodoc::{ApiRouter, DocContext, DocInput, RequestRejection};
    ///
    /// struct Page(u32);
    ///
    /// impl<S: Send + Sync> FromRequestParts<S> for Page {
    ///     type Rejection = Response;
    ///
    ///     async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Response> {
    ///         let page = parts.uri.query().and_then(|query| query.strip_prefix("page="));
    ///         match page.and_then(|page| page.parse().ok()) {
    ///             Some(page) => Ok(Self(page)),
    ///             None => Err(MalformedRequest("page is not a number".to_string()).into_response()),
    ///         }
    ///     }
    /// }
    ///
    /// impl DocInput for Page {
    ///     fn describe(cx: &mut DocContext<'_>) {
    ///         RequestRejection::document(cx, 400);
    ///     }
    /// }
    ///
    /// async fn list(Page(page): Page) -> String {
    ///     format!("page {page}")
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/users", list).finish(());
    /// # #[cfg(not(autodoc_disabled))]
    /// # {
    /// let document = ApiRouter::<()>::new().get("/users", list).document();
    /// let (_, _, operation) = document.operations().next().unwrap();
    /// assert!(operation.responses[&400].content.contains_key("application/json"));
    /// # }
    /// ```
    pub fn document(cx: &mut DocContext<'_>, status: u16) {
        cx.content_response::<RequestRejection>(status, "application/json");
    }
}

impl From<Issue> for RequestIssue {
    fn from(issue: Issue) -> Self {
        Self {
            path: issue.path,
            message: issue.message,
        }
    }
}

impl IntoResponse for ValidationError {
    fn into_response(self) -> Response {
        let issues = self.issues.into_iter().map(RequestIssue::from).collect();
        RequestRejection::new(RejectionKind::Validation, issues).respond(StatusCode::BAD_REQUEST)
    }
}

impl IntoResponse for MalformedRequest {
    fn into_response(self) -> Response {
        RequestRejection::message(RejectionKind::Malformed, self.0).respond(StatusCode::BAD_REQUEST)
    }
}

impl IntoResponse for PayloadTooLarge {
    fn into_response(self) -> Response {
        RequestRejection::message(RejectionKind::PayloadTooLarge, self.to_string())
            .respond(StatusCode::PAYLOAD_TOO_LARGE)
    }
}

impl IntoResponse for UnsupportedMediaType {
    fn into_response(self) -> Response {
        RequestRejection::message(RejectionKind::UnsupportedMediaType, self.to_string())
            .respond(StatusCode::UNSUPPORTED_MEDIA_TYPE)
    }
}
