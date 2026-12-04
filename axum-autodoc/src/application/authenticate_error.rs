use crate::domain::{InvalidToken, MissingCredentials};
use thiserror::Error;

/// Why `Auth` refused a request. Both kinds are answered with a request rejection of kind `unauthorized`, status 401 and a `WWW-Authenticate: Bearer` header.
///
/// `Auth` returns it as its rejection, so `Auth::from_request_parts` shows both kinds; a handler normally never sees it, because axum answers the request first:
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # #[cfg(feature = "jwt")]
/// # {
/// use axum::extract::FromRequestParts;
/// use axum::http::Request;
/// use axum_autodoc::error::AuthenticateError;
/// use axum_autodoc::{Auth, JwtKeys};
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Claims {
///     sub: String,
/// }
///
/// let keys = JwtKeys::hs256(b"a secret of at least 32 bytes long")?;
///
/// let (mut anonymous, ()) = Request::get("/me").body(())?.into_parts();
/// let missing = Auth::<Claims>::from_request_parts(&mut anonymous, &keys).await.err();
/// assert!(matches!(missing, Some(AuthenticateError::Missing(_))));
///
/// let (mut forged, ()) = Request::get("/me")
///     .header("authorization", "Bearer not-a-token")
///     .body(())?
///     .into_parts();
/// let invalid = Auth::<Claims>::from_request_parts(&mut forged, &keys).await.err();
/// assert!(matches!(invalid, Some(AuthenticateError::Invalid(_))));
///
/// let token = keys.sign(&serde_json::json!({ "sub": "ann", "exp": 4_102_444_800_u64 }))?;
/// let (mut signed, ()) = Request::get("/me")
///     .header("authorization", format!("Bearer {token}"))
///     .body(())?
///     .into_parts();
/// let Ok(Auth(claims)) = Auth::<Claims>::from_request_parts(&mut signed, &keys).await else {
///     panic!("a signed token passes");
/// };
/// assert_eq!(claims.sub, "ann");
/// # }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum AuthenticateError {
    /// The request carried no usable bearer token.
    #[error(transparent)]
    Missing(#[from] MissingCredentials),
    /// The token failed verification; the response does not say why.
    #[error(transparent)]
    Invalid(#[from] InvalidToken),
}
