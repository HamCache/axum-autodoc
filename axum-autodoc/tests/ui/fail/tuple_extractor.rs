use axum::Json;
use axum_autodoc::DocInput;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
struct User {
    name: String,
}

fn input<T: DocInput>() {}

fn main() {
    input::<(Json<User>, Json<User>)>();
}
