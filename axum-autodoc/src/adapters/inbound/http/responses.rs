use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Sends `T` as JSON with status 201, documented as a 201 `application/json` response.
///
/// ```
/// use axum::Json;
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::{ApiRouter, Created};
/// use schemars::JsonSchema;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Deserialize, Serialize, JsonSchema)]
/// struct User {
///     name: String,
/// }
///
/// async fn create_user(Json(user): Json<User>) -> Created<User> {
///     Created(user)
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/users", create_user).finish(());
///
/// let response = Created(User { name: "Ann".to_string() }).into_response();
/// assert_eq!(response.status(), StatusCode::CREATED);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Created<T>(pub T);

impl<T: Serialize> IntoResponse for Created<T> {
    fn into_response(self) -> Response {
        (StatusCode::CREATED, Json(self.0)).into_response()
    }
}

/// Sends status 204 with no body, documented as a 204 response with no content.
///
/// Use axum's own `NoContent` instead, which answers and is documented the same way:
///
/// ```
/// use axum::extract::Path;
/// use axum::http::StatusCode;
/// use axum::response::{IntoResponse, NoContent};
/// use axum_autodoc::ApiRouter;
///
/// async fn delete_user(Path(_id): Path<u32>) -> NoContent {
///     NoContent
/// }
///
/// let app: axum::Router = ApiRouter::new().delete("/users/{id}", delete_user).finish(());
///
/// assert_eq!(NoContent.into_response().status(), StatusCode::NO_CONTENT);
/// ```
#[deprecated(
    since = "0.3.6",
    note = "use `axum::response::NoContent`; removed in 0.4.0"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoContent;

#[allow(deprecated)]
impl IntoResponse for NoContent {
    fn into_response(self) -> Response {
        StatusCode::NO_CONTENT.into_response()
    }
}
