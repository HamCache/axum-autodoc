use crate::domain::{InvalidToken, MissingCredentials};
use thiserror::Error;

/// Why `Auth` refused a request. Both kinds are answered with a request rejection of kind `unauthorized`, status 401 and a `WWW-Authenticate: Bearer` header.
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
