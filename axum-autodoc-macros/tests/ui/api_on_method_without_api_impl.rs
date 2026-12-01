use axum_autodoc_macros::api;

struct Users;

impl Users {
    #[api(summary = "Get")]
    async fn get(&self) -> &'static str {
        "user"
    }
}

fn main() {}
