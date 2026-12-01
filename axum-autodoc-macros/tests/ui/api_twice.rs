use axum_autodoc_macros::api_impl;

struct Users;

#[api_impl]
impl Users {
    #[api(summary = "one")]
    #[api(summary = "two")]
    async fn list() -> &'static str {
        "[]"
    }
}

fn main() {}
