use axum::response::{IntoResponse, Response};
use axum_autodoc::ApiRouter;

struct Protobuf;

impl IntoResponse for Protobuf {
    fn into_response(self) -> Response {
        Response::new(axum::body::Body::empty())
    }
}

async fn export() -> Protobuf {
    Protobuf
}

fn main() {
    let _ = ApiRouter::<()>::new().get("/export", export);
}
