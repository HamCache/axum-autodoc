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
/// | `Validation` | `validation` | 400, a garde rule failed |
/// | `Malformed` | `malformed` | 400, a request part could not be parsed |
/// | `UnsupportedMediaType` | `unsupported_media_type` | 415 |
/// | `PayloadTooLarge` | `payload_too_large` | 413 |
/// | `Unauthorized` | `unauthorized` | 401, from `Auth` |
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

/// The JSON body validated extractors and `Auth` answer a failed request with, published in
/// the document.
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
