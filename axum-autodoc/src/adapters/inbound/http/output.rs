use super::context::DocContext;
use super::responses::{Created, NoContent};
use axum::response::Html;
use axum::Json;
use schemars::JsonSchema;

pub trait DocOutput {
    fn describe(cx: &mut DocContext<'_>);
}

pub trait DocError {
    fn responses() -> Vec<(u16, &'static str)>;

    fn describe(cx: &mut DocContext<'_>) {
        for (status, description) in Self::responses() {
            cx.response(status, description);
        }
    }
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

impl<T> DocOutput for Html<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.content_response::<String>(200, "text/html");
    }
}

impl<T: DocOutput, E: DocError> DocOutput for Result<T, E> {
    fn describe(cx: &mut DocContext<'_>) {
        T::describe(cx);
        E::describe(cx);
    }
}
