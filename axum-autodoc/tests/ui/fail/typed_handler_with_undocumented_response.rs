use axum::response::{IntoResponse, Response};
use axum_autodoc::ApiRouter;
use axum_extra::routing::TypedPath;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/users/{id}")]
struct UserPath {
    id: u32,
}

struct Protobuf;

impl IntoResponse for Protobuf {
    fn into_response(self) -> Response {
        Response::new(axum::body::Body::empty())
    }
}

async fn find_user(UserPath { id: _ }: UserPath) -> Protobuf {
    Protobuf
}

fn main() {
    let _ = ApiRouter::<()>::new().typed_get(find_user);
}
