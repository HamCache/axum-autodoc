use axum::response::{IntoResponse, Response};
use axum_autodoc::DocError;

struct Teapot;

impl IntoResponse for Teapot {
    fn into_response(self) -> Response {
        Response::new(axum::body::Body::empty())
    }
}

fn error<E: DocError>() {}

fn main() {
    error::<Teapot>();
}
