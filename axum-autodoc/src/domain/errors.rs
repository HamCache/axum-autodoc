use thiserror::Error;

/// One validation rule that a request value failed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Issue {
    /// Where the failure is, as garde prints the path, for example `address.city`.
    pub path: String,
    /// The message of the rule that failed.
    pub message: String,
}

/// Every rule a request value failed, collected from garde's validation.
///
/// A validated extractor answers it as a request rejection of kind `validation` with status 400.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("validation failed with {} issue(s)", issues.len())]
#[non_exhaustive]
pub struct ValidationError {
    /// The failed rules, one `Issue` each.
    pub issues: Vec<Issue>,
}

/// A request part that could not be parsed: the body, query string, path, header or cookie. The text says what failed.
///
/// A validated extractor answers it as a request rejection of kind `malformed` with status 400.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("malformed request: {0}")]
pub struct MalformedRequest(pub String);

/// A request body over the size limit. The text says why.
///
/// A validated extractor answers it as a request rejection of kind `payload_too_large` with status 413.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("payload too large: {0}")]
pub struct PayloadTooLarge(pub String);

/// A request whose content type the extractor does not accept. The text names the expected one.
///
/// A validated extractor answers it as a request rejection of kind `unsupported_media_type` with status 415.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unsupported media type, expected {0}")]
pub struct UnsupportedMediaType(pub String);

/// A request with no usable bearer token: no `Authorization` header, or one that is not a non-empty bearer credential.
///
/// `Auth` answers it as a request rejection of kind `unauthorized` with status 401.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("missing credentials")]
pub struct MissingCredentials;

#[cfg(feature = "jwt")]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("bearer token is empty")]
pub struct EmptyToken;

/// A bearer token that failed verification. The text carries the verifier's reason, which `Auth` keeps out of the response.
///
/// `Auth` answers it as a request rejection of kind `unauthorized` with status 401.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid token: {0}")]
pub struct InvalidToken(pub String);

/// The `OpenAPI` document could not be turned into text. The inner text is the serializer's message.
#[cfg(not(autodoc_disabled))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot serialize document: {0}")]
pub struct SerializeError(pub String);

/// An artifact (the exported client) could not be written to its target.
#[cfg(not(autodoc_disabled))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot write {target}: {reason}")]
#[non_exhaustive]
pub struct ArtifactWriteError {
    /// The path or name that was being written.
    pub target: String,
    /// Why the write failed, as the writer reported it.
    pub reason: String,
}
