use super::user::UserId;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("user {} not found", .0 .0)]
pub struct UserNotFound(pub UserId);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("email {0} already used")]
pub struct EmailTaken(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid email {0}")]
pub struct InvalidEmail(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid name {0:?}")]
pub struct InvalidName(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("storage failure: {0}")]
pub struct RepoError(pub String);
