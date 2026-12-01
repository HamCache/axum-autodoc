use axum_autodoc_macros::api;

#[api(example("{not json"))]
async fn create() -> &'static str {
    "created"
}

fn main() {}
