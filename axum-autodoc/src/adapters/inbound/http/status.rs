#[cfg(not(autodoc_disabled))]
use super::context::{DocContext, describe_status};
#[cfg(not(autodoc_disabled))]
use super::output::DocOutput;
use axum::http::StatusCode;
#[cfg(not(autodoc_disabled))]
use axum::http::{Response as HttpResponse, response::Parts as ResponseParts};
use axum::response::{IntoResponse, Response};
#[cfg(not(autodoc_disabled))]
use axum::response::{NoContent as AxumNoContent, Redirect};

/// Sends and documents `T` with the status `CODE` in place of its success status.
///
/// A success status of `T` (2xx) is replaced by `CODE` on the wire and in the document; an error
/// status `T` answers with is kept. `CODE` must lie between 100 and 999, checked at compile time.
///
/// ```
/// use axum::Json;
/// use axum_autodoc::{ApiRouter, Status};
///
/// async fn accept() -> Status<202, Json<u32>> {
///     Status(Json(7))
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/jobs", accept).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Status<const CODE: u16, T>(pub T);

impl<const CODE: u16, T: IntoResponse> IntoResponse for Status<CODE, T> {
    fn into_response(self) -> Response {
        const { assert!(CODE >= 100 && CODE <= 999) };
        let status = StatusCode::from_u16(CODE).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut response = self.0.into_response();
        if response.status().is_success() {
            *response.status_mut() = status;
        }
        response
    }
}

#[cfg(not(autodoc_disabled))]
pub(crate) fn describe_moved<T: DocOutput>(cx: &mut DocContext<'_>, target: u16) {
    let saved = std::mem::take(&mut cx.operation().responses);
    T::describe(cx);
    let added = std::mem::replace(&mut cx.operation().responses, saved);
    let phrase = StatusCode::from_u16(target)
        .ok()
        .and_then(|code| code.canonical_reason());
    for (status, mut response) in added {
        let key = if (200..300).contains(&status) {
            if let Some(phrase) = phrase
                && response.description == describe_status(status, "")
            {
                response.description = phrase.to_string();
            }
            target
        } else {
            status
        };
        cx.operation().add_response(key, response);
    }
}

#[cfg(not(autodoc_disabled))]
impl<const CODE: u16, T: DocOutput> DocOutput for Status<CODE, T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_moved::<T>(cx, CODE);
    }
}

#[cfg(not(autodoc_disabled))]
impl DocOutput for StatusCode {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(crate::domain::Operation::DEFAULT_STATUS, "");
    }
}

#[cfg(not(autodoc_disabled))]
pub(crate) fn describe_redirect(cx: &mut DocContext<'_>) {
    for status in [303, 307, 308] {
        cx.response(status, "Redirect");
        if let Some(response) = cx.operation().responses.get_mut(&status) {
            super::output::header(&mut response.headers, "Location", true);
        }
    }
}

#[cfg(not(autodoc_disabled))]
impl DocOutput for Redirect {
    fn describe(cx: &mut DocContext<'_>) {
        describe_redirect(cx);
    }
}

#[cfg(not(autodoc_disabled))]
impl<B> DocOutput for HttpResponse<B> {
    fn describe(_cx: &mut DocContext<'_>) {}
}

#[cfg(not(autodoc_disabled))]
impl DocOutput for ResponseParts {
    fn describe(_cx: &mut DocContext<'_>) {}
}

#[cfg(not(autodoc_disabled))]
impl DocOutput for AxumNoContent {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(204, "");
    }
}

#[cfg(not(autodoc_disabled))]
impl<T: DocOutput> DocOutput for (StatusCode, T) {
    fn describe(cx: &mut DocContext<'_>) {
        describe_moved::<T>(cx, crate::domain::Operation::DEFAULT_STATUS);
    }
}

#[cfg(not(autodoc_disabled))]
impl<T: DocOutput> DocOutput for (ResponseParts, T) {
    fn describe(cx: &mut DocContext<'_>) {
        <(StatusCode, T) as DocOutput>::describe(cx);
    }
}

#[cfg(not(autodoc_disabled))]
impl<T: DocOutput> DocOutput for (HttpResponse<()>, T) {
    fn describe(cx: &mut DocContext<'_>) {
        <(StatusCode, T) as DocOutput>::describe(cx);
    }
}
