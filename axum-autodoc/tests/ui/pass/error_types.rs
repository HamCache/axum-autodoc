use axum::Json;
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::response::IntoResponse;
use axum_autodoc::ApiRouter;
use schemars::JsonSchema;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct ApiError {
    message: String,
}

async fn fails<E: IntoResponse>() -> Result<Json<User>, E> {
    unimplemented!()
}

async fn error_response() -> axum::response::Result<Json<User>> {
    unimplemented!()
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/error_response", error_response)
        .get("/string", fails::<String>)
        .get("/static_str", fails::<&'static str>)
        .get("/box_str", fails::<Box<str>>)
        .get("/cow_str", fails::<Cow<'static, str>>)
        .get("/json", fails::<Json<ApiError>>)
        .get("/json_rejection", fails::<JsonRejection>)
        .get("/form_rejection", fails::<FormRejection>)
        .get("/raw_form_rejection", fails::<RawFormRejection>)
        .get("/query_rejection", fails::<QueryRejection>)
        .get("/path_rejection", fails::<PathRejection>)
        .get("/raw_path_params_rejection", fails::<RawPathParamsRejection>)
        .get("/bytes_rejection", fails::<BytesRejection>)
        .get("/string_rejection", fails::<StringRejection>)
        .get("/extension_rejection", fails::<ExtensionRejection>)
        .get("/matched_path_rejection", fails::<MatchedPathRejection>)
        .get("/nested_path_rejection", fails::<NestedPathRejection>);
}
