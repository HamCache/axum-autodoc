use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Issue {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("validation failed with {} issue(s)", issues.len())]
#[non_exhaustive]
pub struct ValidationError {
    pub issues: Vec<Issue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("malformed request: {0}")]
pub struct MalformedRequest(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("payload too large: {0}")]
pub struct PayloadTooLarge(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unsupported media type, expected {0}")]
pub struct UnsupportedMediaType(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("missing credentials")]
pub struct MissingCredentials;

#[cfg(feature = "jwt")]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("bearer token is empty")]
pub struct EmptyToken;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid token: {0}")]
pub struct InvalidToken(pub String);

#[cfg(not(autodoc_disabled))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot serialize document: {0}")]
pub struct SerializeError(pub String);

#[cfg(not(autodoc_disabled))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot write {target}: {reason}")]
#[non_exhaustive]
pub struct ArtifactWriteError {
    pub target: String,
    pub reason: String,
}
