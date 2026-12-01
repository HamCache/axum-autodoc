use axum_autodoc_macros::api;

trait IntoResponse {}

impl IntoResponse for &'static str {}

#[api(response(200, "ok"))]
async fn greet() -> impl IntoResponse {
    "hello"
}

fn main() {}
