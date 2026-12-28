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
