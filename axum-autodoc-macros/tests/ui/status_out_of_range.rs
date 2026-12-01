use axum_autodoc_macros::{api, DocError};

#[api(response(700, "nope"))]
async fn greet() -> &'static str {
    "hello"
}

#[derive(DocError)]
enum Failure {
    #[doc_error(status = 99)]
    Low,
}

fn main() {}
