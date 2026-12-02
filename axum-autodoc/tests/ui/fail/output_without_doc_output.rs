use axum::response::{IntoResponse, Response};
use axum_autodoc::DocOutput;

struct Protobuf;

impl IntoResponse for Protobuf {
    fn into_response(self) -> Response {
        Response::new(axum::body::Body::empty())
    }
}

fn output<T: DocOutput>() {}

fn main() {
    output::<Protobuf>();
}
