use super::rejection::RequestRejection;
use super::{DocContext, DocInput};
use crate::adapters::outbound::validate;
use crate::domain::{MalformedRequest, PayloadTooLarge, UnsupportedMediaType, ValidationError};
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use garde::Validate;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use std::future::{Future, ready};
use thiserror::Error;

/// A validated extractor for a JSON body: deserializes `T`, runs garde's validation, then calls
/// the handler.
///
/// Documented as a required `application/json` body with `T`'s request schema, and a request
/// rejection for 400 (malformed or invalid), 413 and 415, which is how it answers a failure.
///
/// ```
/// use axum_autodoc::{ApiRouter, Body, Created};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct NewUser {
///     #[garde(length(min = 1))]
///     name: String,
///     #[garde(email)]
///     email: String,
/// }
///
/// async fn create_user(Body(user): Body<NewUser>) -> Created<String> {
///     Created(user.name)
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/users", create_user).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Body<T>(pub T);

/// A validated extractor for the query string: deserializes `T` from it, runs garde's
/// validation, then calls the handler.
///
/// Documented as one query parameter per field of `T`, required when the field is, and a request
/// rejection for 400.
///
/// ```
/// use axum_autodoc::{ApiRouter, Query};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Page {
///     #[garde(range(min = 1, max = 100))]
///     limit: u32,
///     #[garde(skip)]
///     cursor: Option<String>,
/// }
///
/// async fn list_users(Query(page): Query<Page>) -> String {
///     format!("{} users", page.limit)
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/users", list_users).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Query<T>(pub T);

/// A validated extractor for path parameters: deserializes `T` from them as axum's `Path` does,
/// runs garde's validation, then calls the handler.
///
/// Documented as the route's path parameters with the schemas of `T`'s fields, and a request
/// rejection for 400.
///
/// ```
/// use axum_autodoc::{ApiRouter, Params};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct UserPath {
///     #[garde(range(min = 1))]
///     id: u32,
/// }
///
/// async fn find_user(Params(path): Params<UserPath>) -> String {
///     path.id.to_string()
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/users/{id}", find_user).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Params<T>(pub T);

/// How `Body` and `Upload` fail; each variant answers as its request rejection.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::{BodyRejection, PayloadTooLarge};
///
/// let rejection = BodyRejection::from(PayloadTooLarge("body is over 1 MiB".to_string()));
/// assert_eq!(rejection.to_string(), "payload too large: body is over 1 MiB");
/// assert!(matches!(rejection, BodyRejection::PayloadTooLarge(_)));
/// assert_eq!(rejection.into_response().status(), StatusCode::PAYLOAD_TOO_LARGE);
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BodyRejection {
    /// The body could not be parsed: 400 `malformed`.
    #[error(transparent)]
    Malformed(#[from] MalformedRequest),
    /// The body has the wrong content type: 415 `unsupported_media_type`.
    #[error(transparent)]
    UnsupportedMediaType(#[from] UnsupportedMediaType),
    /// The body is over the size limit: 413 `payload_too_large`.
    #[error(transparent)]
    PayloadTooLarge(#[from] PayloadTooLarge),
    /// The value failed a garde rule: 400 `validation`.
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

impl IntoResponse for BodyRejection {
    fn into_response(self) -> Response {
        match self {
            Self::Malformed(e) => e.into_response(),
            Self::UnsupportedMediaType(e) => e.into_response(),
            Self::PayloadTooLarge(e) => e.into_response(),
            Self::Validation(e) => e.into_response(),
        }
    }
}

/// How `Query`, `Params`, `Headers` and `Cookies` fail; each variant answers as its request
/// rejection.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::{InputRejection, MalformedRequest};
///
/// let rejection = InputRejection::from(MalformedRequest("limit is not a number".to_string()));
/// assert_eq!(rejection.to_string(), "malformed request: limit is not a number");
/// assert!(matches!(rejection, InputRejection::Malformed(_)));
/// assert_eq!(rejection.into_response().status(), StatusCode::BAD_REQUEST);
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum InputRejection {
    /// The request part could not be parsed: 400 `malformed`.
    #[error(transparent)]
    Malformed(#[from] MalformedRequest),
    /// The value failed a garde rule: 400 `validation`.
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

impl IntoResponse for InputRejection {
    fn into_response(self) -> Response {
        match self {
            Self::Malformed(e) => e.into_response(),
            Self::Validation(e) => e.into_response(),
        }
    }
}

fn from_json_rejection(rejection: JsonRejection) -> BodyRejection {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => {
            UnsupportedMediaType("application/json".to_string()).into()
        }
        other if other.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            PayloadTooLarge(other.body_text()).into()
        }
        other => MalformedRequest(other.body_text()).into(),
    }
}

impl<S, T> FromRequest<S> for Body<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    T::Context: Default,
{
    type Rejection = BodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let axum::Json(value) = axum::Json::<T>::from_request(req, state)
            .await
            .map_err(from_json_rejection)?;
        Ok(Self(validate(value)?))
    }
}

impl<S, T> FromRequestParts<S> for Query<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
    T::Context: Default,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let parsed = serde_html_form::from_str::<T>(parts.uri.query().unwrap_or_default())
            .map_err(|e| {
                MalformedRequest(format!("Failed to deserialize query string: {e}")).into()
            })
            .and_then(|value| validate(value).map(Self).map_err(InputRejection::from));
        ready(parsed)
    }
}

impl<S, T> FromRequestParts<S> for Params<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
    T::Context: Default,
{
    type Rejection = InputRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let axum::extract::Path(value) = axum::extract::Path::<T>::from_request_parts(parts, state)
            .await
            .map_err(|e| MalformedRequest(e.body_text()))?;
        Ok(Self(validate(value)?))
    }
}

impl<T: JsonSchema> DocInput for Body<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.body::<T>("application/json");
        RequestRejection::document(cx, 400);
        RequestRejection::document(cx, 413);
        RequestRejection::document(cx, 415);
    }
}

impl<T: JsonSchema> DocInput for Query<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.query_params_from::<T>();
        RequestRejection::document(cx, 400);
    }
}

impl<T: JsonSchema> DocInput for Params<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.path_params_from::<T>();
        RequestRejection::document(cx, 400);
    }
}
