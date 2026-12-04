use crate::domain::InvalidToken;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, AlgorithmFamily, DecodingKey, EncodingKey, Header, Validation};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;
use std::sync::Arc;
use thiserror::Error;

/// A key or secret `JwtKeys` could not use: it is malformed, or its algorithm does not fit the kind of key.
///
/// The `JwtKeys` constructors return it, usually at startup with a key read from configuration. Report it and stop; `source` has the library's reason:
///
/// ```
/// use axum_autodoc::JwtKeys;
/// use axum_autodoc::jsonwebtoken::Algorithm;
/// use std::error::Error;
///
/// let error = JwtKeys::rsa_pem(b"not a pem", b"not a pem", Algorithm::RS256).unwrap_err();
/// assert!(error.to_string().starts_with("invalid JWT key: "));
/// assert!(error.source().is_some());
///
/// let mismatch = JwtKeys::hmac(b"a secret of at least 32 bytes long", Algorithm::RS256).unwrap_err();
/// assert!(mismatch.to_string().starts_with("invalid JWT key: "));
/// ```
#[derive(Debug, Error)]
#[error("invalid JWT key: {0}")]
pub struct InvalidJwtSecret(#[source] jsonwebtoken::errors::Error);

/// Why `JwtKeys::sign` could not issue a token.
///
/// `VerifyOnly` is a service that holds only the public key trying to issue tokens; `Encode` is claims that cannot be written as a JSON object, such as a map with a key that is not text:
///
/// ```
/// use axum_autodoc::JwtKeys;
/// use axum_autodoc::error::SignTokenError;
/// use std::collections::HashMap;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let keys = JwtKeys::hs256(b"a secret of at least 32 bytes long")?;
/// let claims: HashMap<[u8; 2], u8> = HashMap::from([([1, 2], 3)]);
///
/// match keys.sign(&claims) {
///     Err(SignTokenError::Encode(reason)) => assert!(reason.to_string().contains("key must be a string")),
///     Err(SignTokenError::VerifyOnly) => panic!("these keys hold a private key"),
///     Err(other) => panic!("unexpected: {other}"),
///     Ok(_) => panic!("a map with a non-text key is not a JWT payload"),
/// }
///
/// let verify_only = JwtKeys::rsa_verifier_pem(
///     include_bytes!("../../../tests/keys/rsa-test-public.pem"),
///     axum_autodoc::jsonwebtoken::Algorithm::RS256,
/// )?;
/// let error = verify_only.sign(&serde_json::json!({ "sub": "ann" })).unwrap_err();
/// assert!(matches!(error, SignTokenError::VerifyOnly));
/// assert_eq!(error.to_string(), "cannot sign token: this key set is verify-only and has no private key");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SignTokenError {
    /// The keys are verify-only and hold no private key.
    #[error("cannot sign token: this key set is verify-only and has no private key")]
    VerifyOnly,
    /// The claims could not be encoded or signed.
    #[error("cannot sign token: {0}")]
    Encode(#[source] jsonwebtoken::errors::Error),
}

struct Keys {
    encoding: Option<EncodingKey>,
    decoding: DecodingKey,
    header: Header,
    validation: Validation,
}

/// The keys `Auth` verifies bearer tokens with and `sign` issues them with.
///
/// Build it from an HMAC secret, from a PEM key pair, or from a public key alone, which verifies but cannot sign. Put it in the router's state and make it reachable through `FromRef` so `Auth` finds it. Clones share the same keys.
///
/// A token is checked for its signature and algorithm, its `exp` (required) and its `nbf`, each with a leeway of 60 seconds: a token whose `nbf` is more than 60 seconds in the future is rejected, and so is one that expired more than 60 seconds ago. Change the leeway or add an audience or issuer with `with_validation`.
///
/// The `aud` claim is checked too: jsonwebtoken 12 validates the audience by default, so a token that carries `aud` is rejected as `invalid token` while no audience is set. Name the audience you expect with `with_validation`, or switch the check off with `validation.validate_aud = false`:
///
/// ```
/// use axum::extract::FromRequestParts;
/// use axum::http::Request;
/// use axum_autodoc::{Auth, JwtKeys};
/// use axum_autodoc::error::AuthenticateError;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Claims {
///     sub: String,
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let keys = JwtKeys::hs256(b"a secret of at least 32 bytes long")?;
/// let token = keys.sign(&serde_json::json!({ "sub": "ann", "aud": "billing", "exp": 4_102_444_800_u64 }))?;
/// let (mut parts, ()) = Request::get("/me")
///     .header("authorization", format!("Bearer {token}"))
///     .body(())?
///     .into_parts();
///
/// let refused = Auth::<Claims>::from_request_parts(&mut parts, &keys).await.err();
/// assert!(matches!(refused, Some(AuthenticateError::Invalid(_))));
///
/// let billing = keys.clone().with_validation(|validation| validation.set_audience(&["billing"]));
/// let Ok(Auth(claims)) = Auth::<Claims>::from_request_parts(&mut parts, &billing).await else {
///     panic!("the audience is named, so the token passes");
/// };
/// assert_eq!(claims.sub, "ann");
///
/// let unchecked = keys.with_validation(|validation| validation.validate_aud = false);
/// assert!(Auth::<Claims>::from_request_parts(&mut parts, &unchecked).await.is_ok());
/// # Ok(())
/// # }
/// ```
///
/// An HMAC secret should be at least as long as the hash output, 32 bytes for HS256 (RFC 7518 section 3.2); a shorter one is accepted but weakens the signature.
///
/// A service that issues tokens holds the key pair, and a service that only checks them holds the public key:
///
/// ```
/// use axum_autodoc::JwtKeys;
/// use axum_autodoc::error::SignTokenError;
/// use axum_autodoc::jsonwebtoken::Algorithm;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let issuer = JwtKeys::rsa_pem(
///     include_bytes!("../../../tests/keys/rsa-test-private.pem"),
///     include_bytes!("../../../tests/keys/rsa-test-public.pem"),
///     Algorithm::RS256,
/// )?;
/// let token = issuer.sign(&serde_json::json!({ "sub": "ann", "exp": 4_102_444_800_u64 }))?;
/// assert_eq!(token.split('.').count(), 3);
///
/// let checker = JwtKeys::rsa_verifier_pem(
///     include_bytes!("../../../tests/keys/rsa-test-public.pem"),
///     Algorithm::RS256,
/// )?;
/// assert!(matches!(
///     checker.sign(&serde_json::json!({ "sub": "ann" })),
///     Err(SignTokenError::VerifyOnly)
/// ));
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct JwtKeys {
    keys: Arc<Keys>,
}

impl std::fmt::Debug for JwtKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JwtKeys")
            .field("algorithm", &self.keys.header.alg)
            .finish_non_exhaustive()
    }
}

impl JwtKeys {
    /// HMAC keys with HS256 from `secret`, which should be at least 32 bytes (RFC 7518 section 3.2). Shorthand for `JwtKeys::hmac(secret, Algorithm::HS256)`.
    pub fn hs256(secret: &[u8]) -> Result<Self, InvalidJwtSecret> {
        Self::hmac(secret, Algorithm::HS256)
    }

    /// HMAC keys from `secret` with `algorithm`, which must be HS256, HS384 or HS512. The secret should be at least as long as the hash output: 32, 48 or 64 bytes (RFC 7518 section 3.2).
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::jsonwebtoken::{Algorithm, decode_header};
    ///
    /// let keys = JwtKeys::hmac(b"a secret of enough length", Algorithm::HS384)?;
    /// let token = keys.sign(&serde_json::json!({ "sub": "ann", "exp": 4_102_444_800_u64 }))?;
    /// assert_eq!(decode_header(&token)?.alg, Algorithm::HS384);
    ///
    /// assert!(JwtKeys::hmac(b"a secret of enough length", Algorithm::RS256).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn hmac(secret: &[u8], algorithm: Algorithm) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Hmac)?;
        Ok(Self {
            keys: Arc::new(Keys {
                encoding: Some(EncodingKey::from_secret(secret).map_err(InvalidJwtSecret)?),
                decoding: DecodingKey::from_secret(secret).map_err(InvalidJwtSecret)?,
                header: Header::new(algorithm),
                validation: default_validation(algorithm),
            }),
        })
    }

    /// A signing and verifying pair from PEM-encoded RSA keys; `algorithm` must be an RSA one. Fails when the two keys do not match.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::jsonwebtoken::Algorithm;
    ///
    /// let private_pem = include_bytes!("../../../tests/keys/rsa-test-private.pem");
    /// let public_pem = include_bytes!("../../../tests/keys/rsa-test-public.pem");
    /// assert!(JwtKeys::rsa_pem(private_pem, public_pem, Algorithm::RS256).is_ok());
    ///
    /// let other_public_pem = include_bytes!("../../../tests/keys/rsa-other-test-public.pem");
    /// assert!(JwtKeys::rsa_pem(private_pem, other_public_pem, Algorithm::RS256).is_err());
    /// ```
    pub fn rsa_pem(
        private_pem: &[u8],
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Rsa)?;
        let encoding = EncodingKey::from_rsa_pem(private_pem).map_err(InvalidJwtSecret)?;
        let decoding = DecodingKey::from_rsa_pem(public_pem).map_err(InvalidJwtSecret)?;
        Self::assemble_pair(encoding, decoding, algorithm)
    }

    /// A signing and verifying pair from PEM-encoded EC keys; `algorithm` must be ES256 or ES384 and fit the key's curve. Fails when the two keys do not match.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::jsonwebtoken::Algorithm;
    ///
    /// let private_pem = include_bytes!("../../../tests/keys/ec-test-private.pem");
    /// let public_pem = include_bytes!("../../../tests/keys/ec-test-public.pem");
    /// assert!(JwtKeys::ec_pem(private_pem, public_pem, Algorithm::ES256).is_ok());
    /// assert!(JwtKeys::ec_pem(private_pem, public_pem, Algorithm::ES384).is_err());
    /// ```
    pub fn ec_pem(
        private_pem: &[u8],
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Ec)?;
        let encoding = EncodingKey::from_ec_pem(private_pem).map_err(InvalidJwtSecret)?;
        let decoding = DecodingKey::from_ec_pem(public_pem).map_err(InvalidJwtSecret)?;
        require_curve(&decoding, algorithm)?;
        Self::assemble_pair(encoding, decoding, algorithm)
    }

    /// A signing and verifying pair from PEM-encoded Ed25519 keys, using `EdDSA`. Fails when the two keys do not match.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    ///
    /// let keys = JwtKeys::ed_pem(
    ///     include_bytes!("../../../tests/keys/ed-test-private.pem"),
    ///     include_bytes!("../../../tests/keys/ed-test-public.pem"),
    /// )?;
    /// let token = keys.sign(&serde_json::json!({ "sub": "ann", "exp": 4_102_444_800_u64 }))?;
    /// assert_eq!(token.split('.').count(), 3);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn ed_pem(private_pem: &[u8], public_pem: &[u8]) -> Result<Self, InvalidJwtSecret> {
        let encoding = EncodingKey::from_ed_pem(private_pem).map_err(InvalidJwtSecret)?;
        let decoding = DecodingKey::from_ed_pem(public_pem).map_err(InvalidJwtSecret)?;
        Self::assemble_pair(encoding, decoding, Algorithm::EdDSA)
    }

    /// Verify-only keys from a PEM-encoded RSA public key; `algorithm` must be an RSA one. `sign` answers `SignTokenError::VerifyOnly`.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::error::SignTokenError;
    /// use axum_autodoc::jsonwebtoken::Algorithm;
    ///
    /// let keys = JwtKeys::rsa_verifier_pem(
    ///     include_bytes!("../../../tests/keys/rsa-test-public.pem"),
    ///     Algorithm::RS256,
    /// )?;
    /// assert!(matches!(
    ///     keys.sign(&serde_json::json!({ "sub": "ann" })),
    ///     Err(SignTokenError::VerifyOnly)
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn rsa_verifier_pem(
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Rsa)?;
        let decoding = DecodingKey::from_rsa_pem(public_pem).map_err(InvalidJwtSecret)?;
        Ok(Self::assemble(None, decoding, algorithm))
    }

    /// Verify-only keys from a PEM-encoded EC public key; `algorithm` must be ES256 or ES384 and fit the key's curve. `sign` answers `SignTokenError::VerifyOnly`.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::error::SignTokenError;
    /// use axum_autodoc::jsonwebtoken::Algorithm;
    ///
    /// let keys = JwtKeys::ec_verifier_pem(
    ///     include_bytes!("../../../tests/keys/ec384-test-public.pem"),
    ///     Algorithm::ES384,
    /// )?;
    /// assert!(matches!(
    ///     keys.sign(&serde_json::json!({ "sub": "ann" })),
    ///     Err(SignTokenError::VerifyOnly)
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn ec_verifier_pem(
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Ec)?;
        let decoding = DecodingKey::from_ec_pem(public_pem).map_err(InvalidJwtSecret)?;
        require_curve(&decoding, algorithm)?;
        Ok(Self::assemble(None, decoding, algorithm))
    }

    /// Verify-only keys from a PEM-encoded Ed25519 public key, using `EdDSA`. `sign` answers `SignTokenError::VerifyOnly`.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::error::SignTokenError;
    ///
    /// let keys = JwtKeys::ed_verifier_pem(include_bytes!("../../../tests/keys/ed-test-public.pem"))?;
    /// assert!(matches!(
    ///     keys.sign(&serde_json::json!({ "sub": "ann" })),
    ///     Err(SignTokenError::VerifyOnly)
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn ed_verifier_pem(public_pem: &[u8]) -> Result<Self, InvalidJwtSecret> {
        let decoding = DecodingKey::from_ed_pem(public_pem).map_err(InvalidJwtSecret)?;
        Ok(Self::assemble(None, decoding, Algorithm::EdDSA))
    }

    fn assemble_pair(
        encoding: EncodingKey,
        decoding: DecodingKey,
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        let keys = Self::assemble(Some(encoding), decoding, algorithm);
        keys.probe()?;
        Ok(keys)
    }

    fn probe(&self) -> Result<(), InvalidJwtSecret> {
        let encoding = self
            .keys
            .encoding
            .as_ref()
            .ok_or_else(|| InvalidJwtSecret(ErrorKind::InvalidKeyFormat.into()))?;
        let claims = serde_json::json!({ "exp": 4_102_444_800_u64 });
        let token =
            jsonwebtoken::encode(&self.keys.header, &claims, encoding).map_err(InvalidJwtSecret)?;
        jsonwebtoken::decode::<serde_json::Value>(
            &token,
            &self.keys.decoding,
            &self.keys.validation,
        )
        .map_err(InvalidJwtSecret)?;
        Ok(())
    }

    fn assemble(
        encoding: Option<EncodingKey>,
        decoding: DecodingKey,
        algorithm: Algorithm,
    ) -> Self {
        Self {
            keys: Arc::new(Keys {
                encoding,
                decoding,
                header: Header::new(algorithm),
                validation: default_validation(algorithm),
            }),
        }
    }

    /// Changes the rules a token is checked against, such as the audience, issuer or leeway, by editing the default `Validation` for the key's algorithm: `exp` and `nbf` checked with a leeway of 60 seconds. Returns the adjusted keys.
    ///
    /// ```
    /// use axum::body::Body;
    /// use axum::extract::FromRef;
    /// use axum::http::{Request, StatusCode};
    /// use axum_autodoc::{ApiRouter, Auth, JwtKeys};
    /// use serde::Deserialize;
    /// use tower::ServiceExt;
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
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let keys = JwtKeys::hs256(b"a secret of enough length")?.with_validation(|validation| {
    ///     validation.set_audience(&["billing"]);
    ///     validation.set_issuer(&["https://auth.example.com"]);
    ///     validation.leeway = 30;
    /// });
    /// let app: axum::Router = ApiRouter::new()
    ///     .get("/me", me)
    ///     .finish(AppState { jwt: keys.clone() });
    ///
    /// let status = |audience: &'static str| {
    ///     let token = keys.sign(&serde_json::json!({
    ///         "sub": "ann",
    ///         "aud": audience,
    ///         "iss": "https://auth.example.com",
    ///         "exp": 4_102_444_800_u64,
    ///     }));
    ///     let app = app.clone();
    ///     async move {
    ///         let request = Request::get("/me")
    ///             .header("authorization", format!("Bearer {}", token?))
    ///             .body(Body::empty())?;
    ///         Ok::<_, Box<dyn std::error::Error>>(app.oneshot(request).await?.status())
    ///     }
    /// };
    /// assert_eq!(status("billing").await?, StatusCode::OK);
    /// assert_eq!(status("shipping").await?, StatusCode::UNAUTHORIZED);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn with_validation(self, configure: impl FnOnce(&mut Validation)) -> Self {
        let mut validation = self.keys.validation.clone();
        configure(&mut validation);
        Self {
            keys: Arc::new(Keys {
                encoding: self.keys.encoding.clone(),
                decoding: self.keys.decoding.clone(),
                header: self.keys.header.clone(),
                validation,
            }),
        }
    }

    /// Signs `claims` into a compact JWT with the key's algorithm.
    ///
    /// Fails with `SignTokenError::VerifyOnly` when the keys hold no private key.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    ///
    /// let keys = JwtKeys::hs256(b"a secret of enough length")?;
    /// let token = keys.sign(&serde_json::json!({ "sub": "ann", "exp": 4_102_444_800_u64 }))?;
    /// assert_eq!(token.split('.').count(), 3);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn sign<C: Serialize>(&self, claims: &C) -> Result<String, SignTokenError> {
        let encoding = self
            .keys
            .encoding
            .as_ref()
            .ok_or(SignTokenError::VerifyOnly)?;
        jsonwebtoken::encode(&self.keys.header, claims, encoding).map_err(SignTokenError::Encode)
    }

    pub(crate) fn decode_claims<C: DeserializeOwned>(
        &self,
        token: &str,
    ) -> Result<C, InvalidToken> {
        jsonwebtoken::decode::<C>(token, &self.keys.decoding, &self.keys.validation)
            .map(|data| data.claims)
            .map_err(|e| InvalidToken(e.to_string()))
    }

    /// A verifier for tokens whose claims decode into `C`, built on these keys.
    #[doc(hidden)]
    pub fn verifier<C>(&self) -> JwtVerifier<C> {
        JwtVerifier {
            keys: self.clone(),
            claims: PhantomData,
        }
    }
}

fn default_validation(algorithm: Algorithm) -> Validation {
    let mut validation = Validation::new(algorithm);
    validation.validate_nbf = true;
    validation
}

fn require_family(algorithm: Algorithm, family: AlgorithmFamily) -> Result<(), InvalidJwtSecret> {
    if algorithm.family() == family {
        Ok(())
    } else {
        Err(InvalidJwtSecret(ErrorKind::InvalidAlgorithm.into()))
    }
}

fn require_curve(decoding: &DecodingKey, algorithm: Algorithm) -> Result<(), InvalidJwtSecret> {
    let point_length = match algorithm {
        Algorithm::ES256 => 65,
        Algorithm::ES384 => 97,
        _ => return Err(InvalidJwtSecret(ErrorKind::InvalidAlgorithm.into())),
    };
    let point = decoding.try_get_as_bytes().map_err(InvalidJwtSecret)?;
    if point.len() == point_length {
        Ok(())
    } else {
        Err(InvalidJwtSecret(ErrorKind::InvalidEcdsaKey.into()))
    }
}

pub struct JwtVerifier<C> {
    keys: JwtKeys,
    claims: PhantomData<fn() -> C>,
}

impl<C> std::fmt::Debug for JwtVerifier<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JwtVerifier")
            .field("keys", &self.keys)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_secret() {
        assert!(JwtKeys::hs256(b"").is_err());
    }

    #[test]
    fn rejects_non_hmac_algorithms() {
        assert!(JwtKeys::hmac(b"secret", Algorithm::RS256).is_err());
        assert!(JwtKeys::hmac(b"secret", Algorithm::HS512).is_ok());
    }
}
