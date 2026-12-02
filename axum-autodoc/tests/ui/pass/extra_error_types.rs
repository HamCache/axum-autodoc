use axum::Json;
use axum::response::IntoResponse;
use axum_autodoc::ApiRouter;
use axum_extra::extract::{FormRejection, OptionalQueryRejection, QueryRejection};
use axum_extra::typed_header::TypedHeaderRejection;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

async fn fails<E: IntoResponse>() -> Result<Json<User>, E> {
    unimplemented!()
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/typed_header_rejection", fails::<TypedHeaderRejection>)
        .get("/query_rejection", fails::<QueryRejection>)
        .get("/optional_query_rejection", fails::<OptionalQueryRejection>)
        .get("/form_rejection", fails::<FormRejection>);
}
