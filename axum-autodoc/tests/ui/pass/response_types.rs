use axum::Json;
use axum::body::Body;
use axum::http::response::Parts;
use axum::http::{Extensions, HeaderMap, Response};
use axum::response::NoContent;
use axum_autodoc::ApiRouter;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

async fn no_content() -> NoContent {
    NoContent
}

async fn text_response() -> Response<String> {
    Response::new(String::new())
}

async fn body_response() -> Response<Body> {
    Response::new(Body::empty())
}

async fn parts_alone() -> Parts {
    Response::new(()).into_parts().0
}

async fn bare_extensions() -> Extensions {
    Extensions::new()
}

async fn chained_bytes() -> bytes::buf::Chain<bytes::Bytes, bytes::Bytes> {
    bytes::Buf::chain(bytes::Bytes::new(), bytes::Bytes::new())
}

async fn one_element() -> (Json<User>,) {
    unimplemented!()
}

async fn parts_lead() -> (Parts, Json<User>) {
    unimplemented!()
}

async fn template_lead() -> (Response<()>, Json<User>) {
    unimplemented!()
}

async fn part_between() -> (Response<()>, HeaderMap, Json<User>) {
    unimplemented!()
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/no_content", no_content)
        .get("/text_response", text_response)
        .get("/body_response", body_response)
        .get("/parts_alone", parts_alone)
        .get("/bare_extensions", bare_extensions)
        .get("/chained_bytes", chained_bytes)
        .get("/one_element", one_element)
        .get("/parts_lead", parts_lead)
        .get("/template_lead", template_lead)
        .get("/part_between", part_between);
}
