use super::header_fields::{describe_cookies, describe_headers, read_cookies, read_headers};
#[cfg(feature = "multipart")]
use super::multipart::read_form;
use super::reading::{
    BodyRejection, InputRejection, describe_body, describe_path, describe_query, read_json,
    read_path, read_query,
};
use super::{DocContext, DocInput};
use crate::adapters::outbound::validate_with_validator as validate;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use std::future::{Future, ready};
use validator::Validate;

/// A validated extractor for a JSON body: deserializes `T`, runs its `validate`, then calls
/// the handler.
///
/// Documented as a required `application/json` body with `T`'s request schema, and a request
/// rejection for 400 (malformed or invalid), 413 and 415, which is how it answers a failure.
///
/// ```
/// use axum_autodoc::with_validator::Body;
/// use axum_autodoc::{ApiRouter, Created};
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct NewUser {
///     #[validate(length(min = 1))]
///     name: String,
///     #[validate(email)]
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

/// A validated extractor for the query string: deserializes `T` from it, runs its
/// `validate`, then calls the handler.
///
/// Documented as one query parameter per field of `T`, required when the field is, and a request
/// rejection for 400.
///
/// ```
/// use axum_autodoc::ApiRouter;
/// use axum_autodoc::with_validator::Query;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Page {
///     #[validate(range(min = 1, max = 100))]
///     limit: u32,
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
/// runs its `validate`, then calls the handler.
///
/// Documented as the route's path parameters with the schemas of `T`'s fields, and a request
/// rejection for 400.
///
/// ```
/// use axum_autodoc::ApiRouter;
/// use axum_autodoc::with_validator::Params;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct UserPath {
///     #[validate(range(min = 1))]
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

/// A validated extractor for request headers: reads `T`'s fields from the headers, matched to
/// the field names without regard to case, runs its `validate`, then calls the handler.
///
/// Documented as one header parameter per field, and a request rejection for 400. Name a field
/// the way the header is written with `#[serde(rename = "x-request-id")]`.
///
/// ```
/// use axum_autodoc::ApiRouter;
/// use axum_autodoc::with_validator::Headers;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Client {
///     #[serde(rename = "x-request-id")]
///     #[validate(length(min = 1))]
///     request_id: String,
/// }
///
/// async fn echo(Headers(client): Headers<Client>) -> String {
///     client.request_id
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/echo", echo).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Headers<T>(pub T);

/// A validated extractor for cookies: reads `T`'s fields from the `Cookie` header, runs its
/// `validate`, then calls the handler.
///
/// Documented as one cookie parameter per field, and a request rejection for 400.
///
/// ```
/// use axum_autodoc::ApiRouter;
/// use axum_autodoc::with_validator::Cookies;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Session {
///     #[validate(length(min = 1))]
///     session: String,
/// }
///
/// async fn whoami(Cookies(cookies): Cookies<Session>) -> String {
///     cookies.session
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/me", whoami).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cookies<T>(pub T);

#[cfg(feature = "multipart")]
/// A validated extractor for a `multipart/form-data` body: reads the parts into `T`, runs
/// its validation, then calls the handler.
///
/// Text fields, numbers, booleans and lists are plain fields; a file is a [`File`](crate::File), a `Vec<File>`
/// takes several under one name and an `Option<File>` makes one optional. Documented as a
/// required `multipart/form-data` body, and a request rejection for 400, 413 and 415.
///
/// ```
/// use axum_autodoc::with_validator::Upload;
/// use axum_autodoc::{ApiRouter, File};
/// use schemars::JsonSchema;
/// use serde::Deserialize;
/// use validator::Validate;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct NewAvatar {
///     #[validate(length(min = 1))]
///     name: String,
///     image: File,
/// }
///
/// async fn upload(Upload(form): Upload<NewAvatar>) -> String {
///     format!("{}: {} bytes", form.name, form.image.bytes.len())
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/avatars", upload).finish(());
/// ```
#[cfg(feature = "multipart")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Upload<T>(pub T);

impl<S, T> FromRequest<S> for Body<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = BodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(validate(read_json(req, state).await?)?))
    }
}

impl<T: JsonSchema> DocInput for Body<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_body::<T>(cx, "application/json");
    }
}

#[cfg(feature = "multipart")]
impl<S, T> FromRequest<S> for Upload<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = BodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(validate(read_form(req, state).await?)?))
    }
}

#[cfg(feature = "multipart")]
impl<T: JsonSchema> DocInput for Upload<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_body::<T>(cx, "multipart/form-data");
    }
}

impl<S, T> FromRequestParts<S> for Query<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let read = read_query(parts).and_then(|value| Ok(Self(validate(value)?)));
        ready(read)
    }
}

impl<T: JsonSchema> DocInput for Query<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_query::<T>(cx);
    }
}

impl<S, T> FromRequestParts<S> for Headers<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + JsonSchema + Send + 'static,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let read = read_headers(parts).and_then(|value| Ok(Self(validate(value)?)));
        ready(read)
    }
}

impl<T: JsonSchema> DocInput for Headers<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_headers::<T>(cx);
    }
}

impl<S, T> FromRequestParts<S> for Cookies<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = InputRejection;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let read = read_cookies(parts).and_then(|value| Ok(Self(validate(value)?)));
        ready(read)
    }
}

impl<T: JsonSchema> DocInput for Cookies<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_cookies::<T>(cx);
    }
}

impl<S, T> FromRequestParts<S> for Params<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = InputRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(validate(read_path(parts, state).await?)?))
    }
}

impl<T: JsonSchema> DocInput for Params<T> {
    fn describe(cx: &mut DocContext<'_>) {
        describe_path::<T>(cx);
    }
}
