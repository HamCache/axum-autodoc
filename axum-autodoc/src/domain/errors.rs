use thiserror::Error;

/// One validation rule that a request value failed.
///
/// You meet it inside a [`ValidationError`]: the `Body`, `Query`, `Params`, `Headers` and `Cookies` extractors reject a value that fails a garde rule with one `Issue` per failed rule, which `error.issues` lists. Read `path` to find the field and `message` to say what is wrong with it.
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// # #[cfg(feature = "garde")]
/// # {
/// use axum::body::Body as HttpBody;
/// use axum::extract::FromRequest;
/// use axum::http::Request;
/// use axum_autodoc::Body;
/// use axum_autodoc::error::BodyRejection;
/// use garde::Validate;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate)]
/// struct Signup {
///     #[garde(length(min = 1))]
///     name: String,
///     #[garde(range(min = 18))]
///     age: u8,
/// }
///
/// let request = Request::post("/signup")
///     .header("content-type", "application/json")
///     .body(HttpBody::from(r#"{"name":"","age":12}"#))
///     .unwrap();
///
/// let Err(BodyRejection::Validation(error)) = Body::<Signup>::from_request(request, &()).await else {
///     panic!("the signup should fail validation");
/// };
/// let mut paths: Vec<&str> = error.issues.iter().map(|issue| issue.path.as_str()).collect();
/// paths.sort_unstable();
/// assert_eq!(paths, ["age", "name"]);
/// assert!(error.issues.iter().all(|issue| !issue.message.is_empty()));
/// # }
/// # }
/// ```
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
///
/// Inside a handler's own extractor code you meet it as the `Validation` variant of the rejection `Body` (`BodyRejection`) or `Query`, `Params`, `Headers` and `Cookies` (`InputRejection`) return. Its text counts the failed rules, and `issues` names each one:
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// # #[cfg(feature = "garde")]
/// # {
/// use axum::body::Body as HttpBody;
/// use axum::extract::FromRequest;
/// use axum::http::Request;
/// use axum_autodoc::Body;
/// use axum_autodoc::error::BodyRejection;
/// use garde::Validate;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate)]
/// struct Signup {
///     #[garde(email)]
///     email: String,
/// }
///
/// let request = Request::post("/signup")
///     .header("content-type", "application/json")
///     .body(HttpBody::from(r#"{"email":"not an email"}"#))
///     .unwrap();
///
/// let Err(BodyRejection::Validation(error)) = Body::<Signup>::from_request(request, &()).await else {
///     panic!("the address should fail validation");
/// };
/// assert_eq!(error.to_string(), "validation failed with 1 issue(s)");
/// assert_eq!(error.issues[0].path, "email");
/// # }
/// # }
/// ```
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
///
/// `Body` returns it inside `BodyRejection::Malformed` for a body that is not valid JSON of the expected shape, and `Query`, `Params`, `Headers` and `Cookies` inside `InputRejection::Malformed`. Read the text to log what failed; the client already got the 400:
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::MalformedRequest;
///
/// let error = MalformedRequest("expected a number".to_string());
/// assert_eq!(error.to_string(), "malformed request: expected a number");
///
/// let response = error.into_response();
/// assert_eq!(response.status(), StatusCode::BAD_REQUEST);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("malformed request: {0}")]
pub struct MalformedRequest(pub String);

/// A request body over the size limit. The text says why.
///
/// A validated extractor answers it as a request rejection of kind `payload_too_large` with status 413.
///
/// `Body` returns it inside `BodyRejection::PayloadTooLarge` when the body is over the limit. Raise the limit with axum's `DefaultBodyLimit` if the size is legitimate:
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::PayloadTooLarge;
///
/// let error = PayloadTooLarge("length limit exceeded".to_string());
/// assert_eq!(error.to_string(), "payload too large: length limit exceeded");
///
/// let response = error.into_response();
/// assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("payload too large: {0}")]
pub struct PayloadTooLarge(pub String);

/// A request whose content type the extractor does not accept. The text names the expected one.
///
/// A validated extractor answers it as a request rejection of kind `unsupported_media_type` with status 415.
///
/// `Body` returns it inside `BodyRejection::UnsupportedMediaType` when the request has no JSON `Content-Type`. The text names the type to send:
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::UnsupportedMediaType;
///
/// let error = UnsupportedMediaType("application/json".to_string());
/// assert_eq!(error.to_string(), "unsupported media type, expected application/json");
///
/// let response = error.into_response();
/// assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unsupported media type, expected {0}")]
pub struct UnsupportedMediaType(pub String);

/// A request with no usable bearer token: no `Authorization` header, or one that is not a non-empty bearer credential.
///
/// `Auth` answers it as a request rejection of kind `unauthorized` with status 401.
///
/// `Auth` returns it inside `AuthenticateError::Missing`. A handler that wants the token optional takes `Option<Auth<C>>`, which gives `None` when the request carries no bearer token: no `Authorization` header, another scheme (a value that is not ASCII text included), or a bare `Bearer` with nothing after it as an HTTP client sends it (a header built in a test as `Bearer ` with its trailing space is refused with this error instead). A header that begins with `Bearer` and a space is not anonymous: an ASCII token is checked and a wrong token is refused with 401 invalid token, and a value that is not ASCII text is refused with this error, as `Auth<C>` refuses it. The error converts like this:
///
/// ```
/// use axum_autodoc::error::{AuthenticateError, MissingCredentials};
///
/// let error = AuthenticateError::from(MissingCredentials);
/// assert!(matches!(&error, AuthenticateError::Missing(_)));
/// assert_eq!(error.to_string(), "missing credentials");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("missing credentials")]
pub struct MissingCredentials;

/// A bearer token that failed verification. The text carries the verifier's reason, which `Auth` keeps out of the response.
///
/// `Auth` answers it as a request rejection of kind `unauthorized` with status 401.
///
/// `Auth` returns it inside `AuthenticateError::Invalid`: a bad signature, an expired token or an audience mismatch. Log the text; the response only says `invalid token`:
///
/// ```
/// use axum_autodoc::error::{AuthenticateError, InvalidToken};
///
/// let error = AuthenticateError::from(InvalidToken("ExpiredSignature".to_string()));
/// assert!(matches!(&error, AuthenticateError::Invalid(reason) if reason.0 == "ExpiredSignature"));
/// assert_eq!(error.to_string(), "invalid token: ExpiredSignature");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid token: {0}")]
pub struct InvalidToken(pub String);

/// A text that names no `OpenAPI` version the crate writes. The inner text is what was read.
///
/// Parsing an [`OpenApiVersion`](crate::OpenApiVersion) returns it. The versions are 3.0, 3.1 and 3.2, with or without a third number:
///
/// ```
/// use axum_autodoc::OpenApiVersion;
/// use axum_autodoc::error::UnknownOpenApiVersion;
///
/// let error = "2.0".parse::<OpenApiVersion>().unwrap_err();
/// assert_eq!(error, UnknownOpenApiVersion("2.0".to_string()));
/// assert_eq!(error.to_string(), "unknown OpenAPI version `2.0`, expected 3.0, 3.1 or 3.2");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown OpenAPI version `{0}`, expected 3.0, 3.1 or 3.2")]
pub struct UnknownOpenApiVersion(pub String);

/// The `OpenAPI` document could not be turned into text. The inner text is the serializer's message.
///
/// `try_finish` returns it inside `FinishError::Serialize`, before any route is served:
///
/// ```
/// use axum_autodoc::error::{FinishError, SerializeError};
///
/// let error = FinishError::from(SerializeError("key must be a string".to_string()));
/// assert!(matches!(&error, FinishError::Serialize(inner) if inner.0 == "key must be a string"));
/// assert_eq!(error.to_string(), "cannot serialize document: key must be a string");
/// ```
#[cfg(not(autodoc_disabled))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot serialize document: {0}")]
pub struct SerializeError(pub String);

/// An artifact (the exported client or document) could not be written to its target.
///
/// `try_finish` returns it as `FinishError::Export(ExportClientError::Write(..))` when `export_ts` or `export_spec` cannot write its file. `target` is the path you gave and `reason` the operating system's message:
///
/// ```
/// use axum_autodoc::error::{ExportClientError, FinishError};
/// use axum_autodoc::{ApiRouter, OpenApi};
///
/// let blocker = std::env::temp_dir().join(format!("axum-autodoc-write-error-{}", std::process::id()));
/// std::fs::write(&blocker, "a file, not a directory").unwrap();
/// let target = blocker.join("openapi.json").display().to_string();
///
/// let config = OpenApi::new().export_spec(&target).export_in_release(true);
/// let result = ApiRouter::<()>::new().openapi(config).try_finish(());
/// std::fs::remove_file(&blocker).unwrap();
///
/// let Err(FinishError::Export(ExportClientError::Write(error))) = result else {
///     panic!("the export cannot be written under a file");
/// };
/// assert_eq!(error.target, target);
/// assert!(!error.reason.is_empty());
/// ```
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
