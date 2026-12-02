use super::rejection::{RejectionKind, RequestRejection};
use super::{DocContext, DocInput};
use crate::adapters::outbound::JwtKeys;
use crate::application::{AuthService, AuthenticateError};
use crate::domain::{BearerToken, SecurityScheme};
use axum::extract::{FromRef, FromRequestParts, OptionalFromRequestParts};
use axum::http::StatusCode;
use axum::http::header::{AUTHORIZATION, WWW_AUTHENTICATE};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;
use std::future::{Future, ready};
use std::sync::Arc;

pub const BEARER_AUTH: &str = "bearerAuth";

/// The bearer extractor: verifies a JWT with the `JwtKeys` in state and decodes its claims into
/// `C`.
///
/// A missing or invalid token gets 401 without saying why; `Option<Auth<C>>` makes the token
/// optional. Documented as the `bearerAuth` security scheme and a request rejection for 401.
///
/// ```
/// use axum::extract::FromRef;
/// use axum_autodoc::{ApiRouter, Auth, JwtKeys};
/// use serde::Deserialize;
///
/// #[derive(Clone)]
/// struct AppState {
///     jwt: JwtKeys,
/// }
///
/// impl FromRef<AppState> for JwtKeys {
///     fn from_ref(state: &AppState) -> Self {
///         state.jwt.clone()
///     }
/// }
///
/// #[derive(Deserialize)]
/// struct Claims {
///     sub: String,
/// }
///
/// async fn me(Auth(claims): Auth<Claims>) -> String {
///     claims.sub
/// }
///
/// # fn main() -> Result<(), axum_autodoc::error::InvalidJwtSecret> {
/// let state = AppState { jwt: JwtKeys::hs256(b"a secret of at least 32 bytes long")? };
/// let app: axum::Router = ApiRouter::new().get("/me", me).finish(state);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auth<C>(pub C);

impl IntoResponse for AuthenticateError {
    fn into_response(self) -> Response {
        let message = match &self {
            AuthenticateError::Missing(e) => e.to_string(),
            AuthenticateError::Invalid(_) => "invalid token".to_string(),
        };
        let mut response = RequestRejection::message(RejectionKind::Unauthorized, message)
            .respond(StatusCode::UNAUTHORIZED);
        response.headers_mut().insert(
            WWW_AUTHENTICATE,
            axum::http::HeaderValue::from_static("Bearer"),
        );
        response
    }
}

fn authenticate<S, C>(parts: &Parts, state: &S) -> Result<Auth<C>, AuthenticateError>
where
    JwtKeys: FromRef<S>,
    C: DeserializeOwned + Send + 'static,
{
    let keys = JwtKeys::from_ref(state);
    let service = AuthService::new(Arc::new(keys.verifier::<C>()));
    let token = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|header| BearerToken::from_authorization(header).ok());
    service.authenticate(token).map(Auth)
}

impl<S, C> FromRequestParts<S> for Auth<C>
where
    S: Send + Sync,
    JwtKeys: FromRef<S>,
    C: DeserializeOwned + Send + 'static,
{
    type Rejection = AuthenticateError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(authenticate(parts, state))
    }
}

impl<S, C> OptionalFromRequestParts<S> for Auth<C>
where
    S: Send + Sync,
    JwtKeys: FromRef<S>,
    C: DeserializeOwned + Send + 'static,
{
    type Rejection = AuthenticateError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Option<Self>, Self::Rejection>> + Send {
        let bearer = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|header| header.split_once(' '))
            .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"));
        let result = if bearer {
            authenticate(parts, state).map(Some)
        } else {
            Ok(None)
        };
        ready(result)
    }
}

impl<C> DocInput for Auth<C> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme(BEARER_AUTH, SecurityScheme::bearer_jwt());
        RequestRejection::document(cx, 401);
    }
}
