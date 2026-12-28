use super::cookies::cookie_value;
use super::rejection::{RejectionKind, RequestRejection};
use super::{DocContext, DocInput};
use crate::domain::{MissingCredentials, ParameterLocation, SecurityScheme};
use axum::extract::{FromRef, FromRequestParts, OptionalFromRequestParts, Query};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use std::borrow::Cow;
use std::future::Future;
use subtle::ConstantTimeEq;
use thiserror::Error;

/// Where an [`ApiKey`] is read from in the request.
///
/// A key in a header is the safest choice. A query string is often written to access logs, and a cookie is sent by the browser on its own, so a route that changes something needs protection against cross-site requests too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyLocation {
    /// The request header named `ApiKeyAuth::NAME`, in any letter case.
    Header,
    /// The query parameter named `ApiKeyAuth::NAME`, percent-decoded.
    Query,
    /// The cookie named `ApiKeyAuth::NAME`.
    Cookie,
}

impl From<ApiKeyLocation> for ParameterLocation {
    fn from(location: ApiKeyLocation) -> Self {
        match location {
            ApiKeyLocation::Header => Self::Header,
            ApiKeyLocation::Query => Self::Query,
            ApiKeyLocation::Cookie => Self::Cookie,
        }
    }
}

/// How an API key is sent, documented and checked. Implement it for the type that says who the caller is, and take [`ApiKey<T>`] in a handler.
///
/// ```
/// use axum::http::StatusCode;
/// use axum_autodoc::{ApiKeyAuth, ApiKeyLocation};
/// use sha2::{Digest, Sha256};
/// use std::collections::HashMap;
/// use std::sync::{Arc, RwLock};
///
/// #[derive(Clone)]
/// struct Customer {
///     id: u64,
/// }
///
/// #[derive(Clone)]
/// struct CustomerKeys(Arc<RwLock<HashMap<[u8; 32], Customer>>>);
///
/// impl ApiKeyAuth for Customer {
///     type State = CustomerKeys;
///     const SCHEME: &'static str = "customerKey";
///     const NAME: &'static str = "x-customer-key";
///     const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;
///
///     async fn verify(key: &str, keys: &CustomerKeys) -> axum::response::Result<Option<Self>> {
///         let hash: [u8; 32] = Sha256::digest(key).into();
///         let keys = keys.0.read().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
///         Ok(keys.get(&hash).cloned())
///     }
/// }
/// ```
pub trait ApiKeyAuth: Sized + Send + 'static {
    /// What `verify` needs, taken from the router's state with `FromRef`. It can be the state itself.
    type State: Send + Sync;

    /// The name of the scheme under `components.securitySchemes`. Give each type its own: when two types share a name, the document keeps the scheme of the first.
    const SCHEME: &'static str;

    /// The name of the header, query parameter or cookie that carries the key.
    const NAME: &'static str;

    /// Which of the three it is.
    const LOCATION: ApiKeyLocation;

    /// Finds who `key` belongs to. `Ok(None)` answers 401. An `Err` is sent as it is, so a store that is down can answer 503 with `StatusCode::SERVICE_UNAVAILABLE` and `?`.
    ///
    /// It is never called with an empty key. Compare a key with [`api_key_matches`], not `==`, look a key up by its hash, and do not log it.
    fn verify(
        key: &str,
        state: &Self::State,
    ) -> impl Future<Output = axum::response::Result<Option<Self>>> + Send;
}

/// The API key extractor: reads the key where [`ApiKeyAuth`] says, checks it with `verify` and gives the handler the caller it belongs to.
///
/// A missing or wrong key gets 401 with a request rejection. `Option<ApiKey<T>>` makes the key optional: no key is `None`, and a wrong key is still 401. Documented as an `apiKey` security scheme and a request rejection for 401.
///
/// ```
/// use axum::extract::FromRef;
/// use axum_autodoc::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, api_key_matches};
///
/// struct Partner;
///
/// #[derive(Clone)]
/// struct PartnerKey(String);
///
/// impl ApiKeyAuth for Partner {
///     type State = PartnerKey;
///     const SCHEME: &'static str = "partnerKey";
///     const NAME: &'static str = "x-api-key";
///     const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;
///
///     async fn verify(key: &str, expected: &PartnerKey) -> axum::response::Result<Option<Self>> {
///         Ok(api_key_matches(key, &expected.0).then_some(Self))
///     }
/// }
///
/// async fn report(ApiKey(_partner): ApiKey<Partner>) -> &'static str {
///     "report"
/// }
///
/// let app: axum::Router = ApiRouter::new()
///     .get("/report", report)
///     .finish(PartnerKey("a long random key".to_string()));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiKey<T>(pub T);

/// Why an [`ApiKey`] was refused.
///
/// `Missing` and `Invalid` answer 401 with a request rejection that says `missing credentials` or `invalid API key`, and never the key. `Failed` is the answer `ApiKeyAuth::verify` returned as an error.
///
/// ```
/// use axum::http::StatusCode;
/// use axum::response::IntoResponse;
/// use axum_autodoc::error::ApiKeyRejection;
///
/// assert_eq!(ApiKeyRejection::Invalid.to_string(), "invalid API key");
/// assert_eq!(ApiKeyRejection::Invalid.into_response().status(), StatusCode::UNAUTHORIZED);
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ApiKeyRejection {
    /// The request carries no key.
    #[error(transparent)]
    Missing(#[from] MissingCredentials),
    /// The key is empty, is not text, or belongs to nobody.
    #[error("invalid API key")]
    Invalid,
    /// `verify` could not check the key and answered with this response.
    #[error("the API key could not be checked: {}", .0.status())]
    Failed(Response),
}

impl IntoResponse for ApiKeyRejection {
    fn into_response(self) -> Response {
        let message = self.to_string();
        match self {
            Self::Failed(response) => response,
            Self::Missing(_) | Self::Invalid => {
                RequestRejection::message(RejectionKind::Unauthorized, message)
                    .respond(StatusCode::UNAUTHORIZED)
            }
        }
    }
}

/// Whether the key a request gave is the expected one, compared in constant time, so the time taken does not tell how many of its characters were right.
///
/// It does tell whether the lengths are equal, which a random key can afford. An empty `expected` matches nothing, so a key that was never configured lets nobody in.
///
/// ```
/// use axum_autodoc::api_key_matches;
///
/// assert!(api_key_matches("k-123", "k-123"));
/// assert!(!api_key_matches("k-124", "k-123"));
/// assert!(!api_key_matches("", ""));
/// ```
#[must_use]
pub fn api_key_matches(given: &str, expected: &str) -> bool {
    !expected.is_empty() && bool::from(given.as_bytes().ct_eq(expected.as_bytes()))
}

enum Given<'a> {
    Nothing,
    Unusable,
    Key(Cow<'a, str>),
}

fn given_key<T: ApiKeyAuth>(parts: &Parts) -> Given<'_> {
    let sent = match T::LOCATION {
        ApiKeyLocation::Header => parts.headers.get(T::NAME).map(HeaderValue::as_bytes),
        ApiKeyLocation::Cookie => cookie_value(&parts.headers, T::NAME),
        ApiKeyLocation::Query => {
            return match query_value(parts, T::NAME) {
                None => Given::Nothing,
                Some(key) if key.is_empty() => Given::Unusable,
                Some(key) => Given::Key(Cow::Owned(key)),
            };
        }
    };
    match sent.map(std::str::from_utf8) {
        None => Given::Nothing,
        Some(Err(_) | Ok("")) => Given::Unusable,
        Some(Ok(key)) => Given::Key(Cow::Borrowed(key)),
    }
}

fn query_value(parts: &Parts, name: &str) -> Option<String> {
    let Query(pairs) = Query::<Vec<(String, String)>>::try_from_uri(&parts.uri).ok()?;
    pairs
        .into_iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

async fn authenticate<S, T>(parts: &Parts, state: &S) -> Result<Option<ApiKey<T>>, ApiKeyRejection>
where
    S: Send + Sync,
    T: ApiKeyAuth,
    T::State: FromRef<S>,
{
    let key = match given_key::<T>(parts) {
        Given::Nothing => return Ok(None),
        Given::Unusable => return Err(ApiKeyRejection::Invalid),
        Given::Key(key) => key,
    };
    let state = T::State::from_ref(state);
    match T::verify(&key, &state).await {
        Ok(Some(caller)) => Ok(Some(ApiKey(caller))),
        Ok(None) => Err(ApiKeyRejection::Invalid),
        Err(error) => Err(ApiKeyRejection::Failed(Err::<(), _>(error).into_response())),
    }
}

impl<S, T> FromRequestParts<S> for ApiKey<T>
where
    S: Send + Sync,
    T: ApiKeyAuth,
    T::State: FromRef<S>,
{
    type Rejection = ApiKeyRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        authenticate(parts, state)
            .await?
            .ok_or(ApiKeyRejection::Missing(MissingCredentials))
    }
}

impl<S, T> OptionalFromRequestParts<S> for ApiKey<T>
where
    S: Send + Sync,
    T: ApiKeyAuth,
    T::State: FromRef<S>,
{
    type Rejection = ApiKeyRejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        authenticate(parts, state).await
    }
}

impl<T: ApiKeyAuth> DocInput for ApiKey<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme(
            T::SCHEME,
            SecurityScheme::ApiKey {
                name: T::NAME.to_string(),
                location: T::LOCATION.into(),
            },
        );
        RequestRejection::document(cx, 401);
    }
}
