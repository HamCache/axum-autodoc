use axum::Json;
use axum::http::response::Parts;
use axum::http::{HeaderMap, Response, StatusCode};
use axum_autodoc::ApiRouter;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

async fn none_01() -> (HeaderMap, Json<User>) {
    unimplemented!()
}

async fn none_02() -> (HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn none_03() -> (HeaderMap, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn none_04() -> (HeaderMap, HeaderMap, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn none_05() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_06() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_07() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_08() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_09() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_10() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_11() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_12() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_13() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_14() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_15() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn none_16() -> (
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_01() -> (StatusCode, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn status_02() -> (StatusCode, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn status_03() -> (StatusCode, HeaderMap, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn status_04() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_05() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_06() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_07() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_08() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_09() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_10() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_11() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_12() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_13() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_14() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_15() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn status_16() -> (
    StatusCode,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_01() -> (Parts, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn parts_02() -> (Parts, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn parts_03() -> (Parts, HeaderMap, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn parts_04() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_05() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_06() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_07() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_08() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_09() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_10() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_11() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_12() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_13() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_14() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_15() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn parts_16() -> (
    Parts,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_01() -> (Response<()>, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn template_02() -> (Response<()>, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn template_03() -> (Response<()>, HeaderMap, HeaderMap, HeaderMap, Json<User>) {
    unimplemented!()
}

async fn template_04() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_05() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_06() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_07() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_08() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_09() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_10() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_11() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_12() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_13() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_14() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_15() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

async fn template_16() -> (
    Response<()>,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    HeaderMap,
    Json<User>,
) {
    unimplemented!()
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/none_01", none_01)
        .get("/none_02", none_02)
        .get("/none_03", none_03)
        .get("/none_04", none_04)
        .get("/none_05", none_05)
        .get("/none_06", none_06)
        .get("/none_07", none_07)
        .get("/none_08", none_08)
        .get("/none_09", none_09)
        .get("/none_10", none_10)
        .get("/none_11", none_11)
        .get("/none_12", none_12)
        .get("/none_13", none_13)
        .get("/none_14", none_14)
        .get("/none_15", none_15)
        .get("/none_16", none_16)
        .get("/status_01", status_01)
        .get("/status_02", status_02)
        .get("/status_03", status_03)
        .get("/status_04", status_04)
        .get("/status_05", status_05)
        .get("/status_06", status_06)
        .get("/status_07", status_07)
        .get("/status_08", status_08)
        .get("/status_09", status_09)
        .get("/status_10", status_10)
        .get("/status_11", status_11)
        .get("/status_12", status_12)
        .get("/status_13", status_13)
        .get("/status_14", status_14)
        .get("/status_15", status_15)
        .get("/status_16", status_16)
        .get("/parts_01", parts_01)
        .get("/parts_02", parts_02)
        .get("/parts_03", parts_03)
        .get("/parts_04", parts_04)
        .get("/parts_05", parts_05)
        .get("/parts_06", parts_06)
        .get("/parts_07", parts_07)
        .get("/parts_08", parts_08)
        .get("/parts_09", parts_09)
        .get("/parts_10", parts_10)
        .get("/parts_11", parts_11)
        .get("/parts_12", parts_12)
        .get("/parts_13", parts_13)
        .get("/parts_14", parts_14)
        .get("/parts_15", parts_15)
        .get("/parts_16", parts_16)
        .get("/template_01", template_01)
        .get("/template_02", template_02)
        .get("/template_03", template_03)
        .get("/template_04", template_04)
        .get("/template_05", template_05)
        .get("/template_06", template_06)
        .get("/template_07", template_07)
        .get("/template_08", template_08)
        .get("/template_09", template_09)
        .get("/template_10", template_10)
        .get("/template_11", template_11)
        .get("/template_12", template_12)
        .get("/template_13", template_13)
        .get("/template_14", template_14)
        .get("/template_15", template_15)
        .get("/template_16", template_16);
}
