use axum_autodoc_macros::api_impl;

trait IntoResponse {}

impl IntoResponse for &'static str {}

struct Users;

#[api_impl]
impl Users {
    #[api(response(200, "ok"))]
    async fn greet() -> impl IntoResponse {
        "hello"
    }
}

fn main() {}
