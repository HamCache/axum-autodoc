use crate::domain::{InvalidToken, MissingCredentials};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum AuthenticateError {
    #[error(transparent)]
    Missing(#[from] MissingCredentials),
    #[error(transparent)]
    Invalid(#[from] InvalidToken),
}
