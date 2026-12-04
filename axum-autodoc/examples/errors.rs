// Run: `cargo run -p axum-autodoc --example errors`, then open http://127.0.0.1:3007/openapi
use axum::body::Bytes;
use axum::extract::rejection::{
    BytesRejection, ExtensionRejection, FormRejection, JsonRejection, MatchedPathRejection,
    NestedPathRejection, PathRejection, QueryRejection, RawFormRejection, RawPathParamsRejection,
    StringRejection,
};
use axum::extract::{Form, MatchedPath, NestedPath, Path, Query, RawForm, RawPathParams};
use axum::http::StatusCode;
use axum::response::{ErrorResponse, IntoResponse, Response};
use axum::{Extension, Json};
use axum_autodoc::{ApiRouter, DocError, OpenApi, api};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

#[derive(Clone)]
struct Marker;

#[derive(Deserialize, JsonSchema)]
struct NewUser {
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct ApiError {
    message: String,
}

impl ApiError {
    fn not_found(id: u32) -> Self {
        Self {
            message: format!("user {id} not found"),
        }
    }
}

fn user(id: u32, name: &str) -> User {
    User {
        id,
        name: name.to_string(),
    }
}

#[api(tag = "axum errors", summary = "axum's Result, with ErrorResponse")]
async fn axum_result(Path(id): Path<u32>) -> axum::response::Result<Json<User>> {
    match id {
        1 => Ok(Json(user(1, "Ann"))),
        _ => Err(ErrorResponse::from(StatusCode::NOT_FOUND)),
    }
}

#[api(tag = "axum errors", summary = "A rejection as the error")]
async fn reject(
    payload: Result<Json<NewUser>, JsonRejection>,
) -> Result<Json<User>, JsonRejection> {
    let Json(new) = payload?;
    Ok(Json(user(2, &new.name)))
}

#[api(tag = "axum errors", summary = "A rejection the handler maps itself")]
async fn map_rejection(
    payload: Result<Json<NewUser>, JsonRejection>,
) -> Result<Json<User>, (StatusCode, Json<ApiError>)> {
    let Json(new) = payload.map_err(|rejection| {
        let body = ApiError {
            message: rejection.body_text(),
        };
        (rejection.status(), Json(body))
    })?;
    Ok(Json(user(2, &new.name)))
}

#[api(tag = "Status 200", summary = "A String error, sent with status 200")]
async fn string_error(Path(id): Path<u32>) -> Result<Json<User>, String> {
    Err(format!("user {id} not found"))
}

#[api(tag = "Status 200", summary = "A Box<str> error, sent with status 200")]
async fn boxed_error(Path(id): Path<u32>) -> Result<Json<User>, Box<str>> {
    Err(format!("user {id} not found").into())
}

#[api(tag = "Status 200", summary = "A Cow error, sent with status 200")]
async fn cow_error(Path(id): Path<u32>) -> Result<Json<User>, Cow<'static, str>> {
    Err(Cow::Owned(format!("user {id} not found")))
}

#[api(tag = "Status 200", summary = "A Json error, sent with status 200")]
async fn json_error(Path(id): Path<u32>) -> Result<Json<User>, Json<ApiError>> {
    Err(Json(ApiError::not_found(id)))
}

#[api(tag = "Status 404", summary = "A Json error with a real status")]
async fn find(Path(id): Path<u32>) -> Result<Json<User>, (StatusCode, Json<ApiError>)> {
    Err((StatusCode::NOT_FOUND, Json(ApiError::not_found(id))))
}

#[api(
    tag = "Status 200",
    summary = "A &'static str error, sent with status 200"
)]
async fn str_error(Path(id): Path<u32>) -> Result<Json<User>, &'static str> {
    match id {
        1 => Ok(Json(user(1, "Ann"))),
        _ => Err("no such user"),
    }
}

#[api(tag = "axum errors", summary = "ErrorResponse as the error")]
async fn error_response(Path(id): Path<u32>) -> Result<Json<User>, ErrorResponse> {
    match id {
        1 => Ok(Json(user(1, "Ann"))),
        _ => Err(ErrorResponse::from(StatusCode::NOT_FOUND)),
    }
}

#[api(tag = "axum rejections", summary = "FormRejection")]
async fn form_rejection(
    payload: Result<Form<NewUser>, FormRejection>,
) -> Result<Json<User>, FormRejection> {
    let Form(new) = payload?;
    Ok(Json(user(2, &new.name)))
}

#[api(tag = "axum rejections", summary = "RawFormRejection")]
async fn raw_form_rejection(
    payload: Result<RawForm, RawFormRejection>,
) -> Result<Json<User>, RawFormRejection> {
    let RawForm(bytes) = payload?;
    Ok(Json(user(2, &bytes.len().to_string())))
}

#[api(tag = "axum rejections", summary = "QueryRejection")]
async fn query_rejection(
    payload: Result<Query<NewUser>, QueryRejection>,
) -> Result<Json<User>, QueryRejection> {
    let Query(new) = payload?;
    Ok(Json(user(2, &new.name)))
}

#[api(tag = "axum rejections", summary = "PathRejection")]
async fn path_rejection(
    payload: Result<Path<u32>, PathRejection>,
) -> Result<Json<User>, PathRejection> {
    let Path(id) = payload?;
    Ok(Json(user(id, "Ann")))
}

#[api(tag = "axum rejections", summary = "RawPathParamsRejection")]
async fn raw_path_params_rejection(
    payload: Result<RawPathParams, RawPathParamsRejection>,
) -> Result<Json<User>, RawPathParamsRejection> {
    let params = payload?;
    Ok(Json(user(2, &params.iter().count().to_string())))
}

#[api(tag = "axum rejections", summary = "BytesRejection")]
async fn bytes_rejection(
    payload: Result<Bytes, BytesRejection>,
) -> Result<Json<User>, BytesRejection> {
    let bytes = payload?;
    Ok(Json(user(2, &bytes.len().to_string())))
}

#[api(tag = "axum rejections", summary = "StringRejection")]
async fn string_rejection(
    payload: Result<String, StringRejection>,
) -> Result<Json<User>, StringRejection> {
    let text = payload?;
    Ok(Json(user(2, &text)))
}

#[api(tag = "axum rejections", summary = "ExtensionRejection")]
async fn extension_rejection(
    payload: Result<Extension<Marker>, ExtensionRejection>,
) -> Result<Json<User>, ExtensionRejection> {
    let Extension(Marker) = payload?;
    Ok(Json(user(2, "marker")))
}

#[api(tag = "axum rejections", summary = "MatchedPathRejection")]
async fn matched_path_rejection(
    payload: Result<MatchedPath, MatchedPathRejection>,
) -> Result<Json<User>, MatchedPathRejection> {
    let path = payload?;
    Ok(Json(user(2, path.as_str())))
}

#[api(tag = "axum rejections", summary = "NestedPathRejection")]
async fn nested_path_rejection(
    payload: Result<NestedPath, NestedPathRejection>,
) -> Result<Json<User>, NestedPathRejection> {
    let path = payload?;
    Ok(Json(user(2, path.as_str())))
}

#[cfg(feature = "multipart")]
#[api(tag = "axum rejections", summary = "MultipartRejection")]
async fn multipart_rejection(
    payload: Result<axum::extract::Multipart, axum::extract::multipart::MultipartRejection>,
) -> Result<Json<User>, axum::extract::multipart::MultipartRejection> {
    let _multipart = payload?;
    Ok(Json(user(2, "multipart")))
}

#[cfg(feature = "multipart")]
#[api(tag = "axum rejections", summary = "MultipartError")]
async fn multipart_error(
    mut multipart: axum::extract::Multipart,
) -> Result<Json<User>, axum::extract::multipart::MultipartError> {
    let mut parts = 0;
    while multipart.next_field().await?.is_some() {
        parts += 1;
    }
    Ok(Json(user(parts, "multipart")))
}

#[cfg(feature = "extra")]
#[api(tag = "axum-extra rejections", summary = "TypedHeaderRejection")]
async fn typed_header_rejection(
    payload: Result<
        axum_extra::TypedHeader<axum_extra::headers::ContentLength>,
        axum_extra::typed_header::TypedHeaderRejection,
    >,
) -> Result<Json<User>, axum_extra::typed_header::TypedHeaderRejection> {
    let axum_extra::TypedHeader(length) = payload?;
    Ok(Json(user(2, &length.0.to_string())))
}

#[cfg(feature = "extra")]
#[api(tag = "axum-extra rejections", summary = "axum_extra QueryRejection")]
async fn extra_query_rejection(
    payload: Result<axum_extra::extract::Query<NewUser>, axum_extra::extract::QueryRejection>,
) -> Result<Json<User>, axum_extra::extract::QueryRejection> {
    let axum_extra::extract::Query(new) = payload?;
    Ok(Json(user(2, &new.name)))
}

#[cfg(feature = "extra")]
#[api(tag = "axum-extra rejections", summary = "OptionalQueryRejection")]
async fn optional_query_rejection(
    payload: Result<
        axum_extra::extract::OptionalQuery<NewUser>,
        axum_extra::extract::OptionalQueryRejection,
    >,
) -> Result<Json<User>, axum_extra::extract::OptionalQueryRejection> {
    let axum_extra::extract::OptionalQuery(new) = payload?;
    let name = new.map_or_else(|| "none".to_string(), |new| new.name);
    Ok(Json(user(2, &name)))
}

#[cfg(feature = "extra")]
#[api(tag = "axum-extra rejections", summary = "axum_extra FormRejection")]
async fn extra_form_rejection(
    payload: Result<axum_extra::extract::Form<NewUser>, axum_extra::extract::FormRejection>,
) -> Result<Json<User>, axum_extra::extract::FormRejection> {
    let axum_extra::extract::Form(new) = payload?;
    Ok(Json(user(2, &new.name)))
}

#[derive(DocError)]
#[doc_error(body = ApiError)]
enum OrderError {
    /// No such order
    #[doc_error(status = 404)]
    NotFound,
    /// The order was already shipped
    #[doc_error(status = 409)]
    AlreadyShipped,
}

impl IntoResponse for OrderError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "No such order"),
            Self::AlreadyShipped => (StatusCode::CONFLICT, "The order was already shipped"),
        };
        let body = ApiError {
            message: message.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

#[api(tag = "Derived", summary = "Cancel an order")]
async fn cancel(Path(id): Path<u32>) -> Result<Json<User>, OrderError> {
    match id {
        1 => Ok(Json(user(1, "cancelled"))),
        2 => Err(OrderError::AlreadyShipped),
        _ => Err(OrderError::NotFound),
    }
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let app = ApiRouter::new()
        .openapi(OpenApi::new().title("Errors").version("1.0.0"))
        .get("/axum/{id}", axum_result)
        .post("/reject", reject)
        .post("/map-rejection", map_rejection)
        .get("/status-200/string/{id}", string_error)
        .get("/status-200/boxed/{id}", boxed_error)
        .get("/status-200/cow/{id}", cow_error)
        .get("/status-200/json/{id}", json_error)
        .get("/status-404/{id}", find)
        .delete("/orders/{id}", cancel)
        .get("/status-200/str/{id}", str_error)
        .get("/error-response/{id}", error_response)
        .post("/rejections/form", form_rejection)
        .post("/rejections/raw-form", raw_form_rejection)
        .get("/rejections/query", query_rejection)
        .get("/rejections/path/{id}", path_rejection)
        .get(
            "/rejections/raw-path-params/{id}",
            raw_path_params_rejection,
        )
        .post("/rejections/bytes", bytes_rejection)
        .post("/rejections/string", string_rejection)
        .get("/rejections/extension", extension_rejection)
        .get("/rejections/matched-path", matched_path_rejection)
        .get("/rejections/nested-path", nested_path_rejection);

    #[cfg(feature = "multipart")]
    let app = app
        .post("/rejections/multipart", multipart_rejection)
        .post("/rejections/multipart-error", multipart_error);

    #[cfg(feature = "extra")]
    let app = app
        .get("/extra/typed-header", typed_header_rejection)
        .get("/extra/query", extra_query_rejection)
        .get("/extra/optional-query", optional_query_rejection)
        .post("/extra/form", extra_form_rejection);

    Ok(app.try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3007").await?;
    println!("docs page: http://127.0.0.1:3007/openapi");
    println!("document: http://127.0.0.1:3007/openapi/json");
    axum::serve(listener, app).await?;
    Ok(())
}
