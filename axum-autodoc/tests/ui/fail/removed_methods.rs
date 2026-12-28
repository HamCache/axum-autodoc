use axum_autodoc::openapi::{Operation, Parameter};
use axum_autodoc::{Documented, Method, OpenApi};

fn main() {
    let _ = OpenApi::new().openapi_version("3.1.0");
    let _ = Method::Post.accepts_body();
    let _ = Documented::<&str, &str>::new("ok").into_inner();
}

fn operation(operation: &Operation) -> bool {
    operation.has_tag("Users")
}

fn parameter(parameter: Parameter) -> Parameter {
    parameter.describe("The user's id")
}
