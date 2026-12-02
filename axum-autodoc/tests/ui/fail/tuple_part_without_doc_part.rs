use axum::Json;
use axum::response::{IntoResponseParts, ResponseParts};
use axum_autodoc::DocOutput;
use schemars::JsonSchema;
use serde::Serialize;
use std::convert::Infallible;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

struct Marker;

impl IntoResponseParts for Marker {
    type Error = Infallible;

    fn into_response_parts(self, res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        Ok(res)
    }
}

fn output<T: DocOutput>() {}

fn main() {
    output::<(Marker, Json<User>)>();
}
