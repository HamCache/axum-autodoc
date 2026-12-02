use axum::Json;
use axum::extract::multipart::{MultipartError, MultipartRejection};
use axum::response::IntoResponse;
use axum_autodoc::ApiRouter;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

async fn fails<E: IntoResponse>() -> Result<Json<User>, E> {
    unimplemented!()
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/multipart_rejection", fails::<MultipartRejection>)
        .get("/multipart_error", fails::<MultipartError>);
}
