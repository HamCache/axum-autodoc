use super::DocContext;
use crate::domain::{
    Issue, MalformedRequest, PayloadTooLarge, UnsupportedMediaType, ValidationError,
};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum RejectionKind {
    Validation,
    Malformed,
    UnsupportedMediaType,
    PayloadTooLarge,
    Unauthorized,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct RequestIssue {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct RequestRejection {
    pub error: RejectionKind,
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
