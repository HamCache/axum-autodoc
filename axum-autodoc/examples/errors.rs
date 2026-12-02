use axum::Json;
use axum::extract::Path;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{ErrorResponse, IntoResponse, Response};
use axum_autodoc::{ApiRouter, DocError, OpenApi, api};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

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

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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
        .try_finish(())?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3007").await?;
    println!("docs page: http://127.0.0.1:3007/openapi");
    println!("document: http://127.0.0.1:3007/openapi/json");
    axum::serve(listener, app).await?;
    Ok(())
}
