use super::dto::ErrorResponse;
use crate::application::{CreateUserError, DeleteUserError, FindUserError, ListUsersError};
use crate::domain::RepoError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_autodoc::error::SignTokenError;
use axum_autodoc::{DocContext, DocError};

fn reply(status: StatusCode, error: &str, message: String) -> Response {
    let body = ErrorResponse {
        error: error.to_string(),
        message,
    };
    (status, Json(body)).into_response()
}

fn repo(error: &RepoError) -> Response {
    reply(
        StatusCode::INTERNAL_SERVER_ERROR,
        "storage",
        error.to_string(),
    )
}

impl IntoResponse for ListUsersError {
    fn into_response(self) -> Response {
        match self {
            Self::Repo(e) => repo(&e),
        }
    }
}

impl DocError for ListUsersError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(500, "storage failure")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}

impl IntoResponse for FindUserError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound(e) => reply(StatusCode::NOT_FOUND, "not_found", e.to_string()),
            Self::Repo(e) => repo(&e),
        }
    }
}

impl DocError for FindUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "user not found"), (500, "storage failure")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}

impl IntoResponse for CreateUserError {
    fn into_response(self) -> Response {
        match self {
            Self::InvalidName(e) => reply(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_name",
                e.to_string(),
            ),
            Self::InvalidEmail(e) => reply(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_email",
                e.to_string(),
            ),
            Self::EmailTaken(e) => reply(StatusCode::CONFLICT, "email_taken", e.to_string()),
            Self::Repo(e) => repo(&e),
        }
    }
}

impl DocError for CreateUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![
            (409, "email already used"),
            (422, "name or email rejected by the domain"),
            (500, "storage failure"),
        ]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}

impl IntoResponse for DeleteUserError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound(e) => reply(StatusCode::NOT_FOUND, "not_found", e.to_string()),
            Self::Repo(e) => repo(&e),
        }
    }
}

impl DocError for DeleteUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "user not found"), (500, "storage failure")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}

#[derive(Debug, thiserror::Error)]
pub enum IssueTokenError {
    #[error(transparent)]
    Sign(#[from] SignTokenError),
}

impl IntoResponse for IssueTokenError {
    fn into_response(self) -> Response {
        match self {
            Self::Sign(e) => reply(StatusCode::INTERNAL_SERVER_ERROR, "token", e.to_string()),
        }
    }
}

impl DocError for IssueTokenError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(500, "token could not be signed")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}
