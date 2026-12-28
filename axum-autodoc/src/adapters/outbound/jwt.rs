use crate::domain::InvalidToken;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::jwk::{
    AlgorithmParameters, CommonParameters, EllipticCurve, Jwk, JwkSet, KeyOperations, PublicKeyUse,
};
use jsonwebtoken::{
    Algorithm, AlgorithmFamily, DecodingKey, DecodingKeyKind, EncodingKey, Header, Validation,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::HashSet;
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

/// Why `JwtKeys::from_jwks` could not use a key set.
///
/// Report it and keep the keys you have: a provider that answers with an empty set for a moment must not sign everybody out.
///
/// ```
/// use axum_autodoc::JwtKeys;
/// use axum_autodoc::error::InvalidJwks;
/// use axum_autodoc::jsonwebtoken::jwk::JwkSet;
///
/// let empty: JwkSet = serde_json::from_str(r#"{ "keys": [] }"#)?;
/// assert!(matches!(JwtKeys::from_jwks(&empty), Err(InvalidJwks::NoUsableKey)));
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum InvalidJwks {
    /// No key is left that a token can be checked with: the set is empty, every key was skipped, or several are left and none has a `kid`.
    #[error("the JWKS has no key a token can be checked with")]
    NoUsableKey,
    /// Two usable keys have the same `kid`, so a token cannot say which one it means. The text is that `kid`.
    #[error("the JWKS has two keys with the kid {0:?}")]
    DuplicateKeyId(String),
}

enum Keys {
    Own(Box<OwnKey>),
    Set {
        rules: Box<Validation>,
        keys: Vec<SetKey>,
    },
}

struct OwnKey {
    encoding: Option<EncodingKey>,
    decoding: DecodingKey,
    header: Header,
    validation: Validation,
}

struct SetKey {
    id: Option<String>,
    algorithm: Algorithm,
    decoding: DecodingKey,
    validation: Validation,
}

impl SetKey {
    fn from_jwk(jwk: &Jwk) -> Option<Self> {
        let algorithm = signature_algorithm(jwk)?;
        let decoding = DecodingKey::from_jwk(jwk).ok()?;
        let usable = has_expected_length(&decoding, algorithm)
            && is_strong_rsa(&decoding)
            && !(algorithm == Algorithm::EdDSA && has_small_order(&decoding))
            && jsonwebtoken::crypto::verify("", b"", &decoding, algorithm).is_ok();
        usable.then(|| Self {
            id: jwk.common.key_id.clone(),
            algorithm,
            decoding,
            validation: default_validation(algorithm),
        })
    }

    fn with_rules(&self, rules: &Validation) -> Self {
        let mut validation = rules.clone();
        validation.algorithms = vec![self.algorithm];
        let expects_audience = rules.validate_aud && rules.aud.is_some();
        for (claim, expected) in [("aud", expects_audience), ("iss", rules.iss.is_some())] {
            if expected {
                validation.required_spec_claims.insert(claim.to_string());
            }
        }
        Self {
            id: self.id.clone(),
            algorithm: self.algorithm,
            decoding: self.decoding.clone(),
            validation,
        }
    }
}

fn find_key<'a>(keys: &'a [SetKey], id: Option<&str>) -> Option<&'a SetKey> {
    match (id, keys) {
        (None, [only]) => Some(only),
        (None, _) => None,
        (Some(id), _) => keys.iter().find(|key| key.id.as_deref() == Some(id)),
    }
}

/// The keys `Auth` verifies bearer tokens with and `sign` issues them with.
///
/// Build it from an HMAC secret, from a PEM key pair, or from a public key alone or an identity provider's key set (`from_jwks`), which verify but cannot sign. Put it in the router's state and make it reachable through `FromRef` so `Auth` finds it. Clones share the same keys.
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
        let mut out = f.debug_struct("JwtKeys");
        match &*self.keys {
            Keys::Own(key) => out.field("algorithm", &key.header.alg),
            Keys::Set { keys, .. } => {
                let keys: Vec<_> = keys.iter().map(|key| (&key.id, key.algorithm)).collect();
                out.field("keys", &keys)
            }
        };
        out.finish_non_exhaustive()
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
        let encoding = EncodingKey::from_secret(secret).map_err(InvalidJwtSecret)?;
        let decoding = DecodingKey::from_secret(secret).map_err(InvalidJwtSecret)?;
        Ok(Self::assemble(Some(encoding), decoding, algorithm))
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

    /// Verify-only keys from the JWKS (JSON Web Key Set) an identity provider publishes. `sign` answers `SignTokenError::VerifyOnly`.
    ///
    /// The crate makes no request: load the document with the HTTP client you already use, parse it into a `JwkSet` and pass it here. To follow a key rotation, load it again and replace the `JwtKeys` in your state: `Auth` reads the state on every request.
    ///
    /// The key is chosen by the token's `kid`, and the algorithm always comes from the key, never from the token:
    ///
    /// - A `kid` that names no key is refused. A token without a `kid` is checked only when the set has one usable key.
    /// - A key without an `alg` is given one: RS256 for RSA, ES256 or ES384 by the curve, `EdDSA` for Ed25519.
    ///
    /// A key that cannot check a signature is skipped: a symmetric one, one whose `use` is not `sig` or whose `key_ops` lacks `verify`, an unknown type, curve or `alg`, an `alg` that does not fit the key, an RSA key outside 2048 to 8192 bits or with an unusable modulus or exponent, an Ed25519 key of small order, for which anyone can make a signature, and one that is malformed. `{keys:?}` lists the `kid` and algorithm of the keys that were kept.
    ///
    /// ```
    /// use axum_autodoc::JwtKeys;
    /// use axum_autodoc::error::SignTokenError;
    /// use axum_autodoc::jsonwebtoken::jwk::JwkSet;
    ///
    /// let jwks: JwkSet = serde_json::from_str(r#"{ "keys": [
    ///     { "kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": "2026-01",
    ///       "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo" },
    ///     { "kty": "oct", "kid": "a secret", "k": "c2VjcmV0" }
    /// ] }"#)?;
    ///
    /// let keys = JwtKeys::from_jwks(&jwks)?;
    /// assert_eq!(format!("{keys:?}"), r#"JwtKeys { keys: [(Some("2026-01"), EdDSA)], .. }"#);
    /// assert!(matches!(
    ///     keys.sign(&serde_json::json!({ "sub": "ann" })),
    ///     Err(SignTokenError::VerifyOnly)
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_jwks(jwks: &JwkSet) -> Result<Self, InvalidJwks> {
        let keys: Vec<SetKey> = jwks.keys.iter().filter_map(SetKey::from_jwk).collect();
        let mut ids = HashSet::new();
        for id in keys.iter().filter_map(|key| key.id.as_deref()) {
            if !ids.insert(id) {
                return Err(InvalidJwks::DuplicateKeyId(id.to_string()));
            }
        }
        if ids.is_empty() && keys.len() != 1 {
            return Err(InvalidJwks::NoUsableKey);
        }
        Ok(Self {
            keys: Arc::new(Keys::Set {
                rules: Box::new(default_validation(Algorithm::RS256)),
                keys,
            }),
        })
    }

    fn assemble_pair(
        encoding: EncodingKey,
        decoding: DecodingKey,
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        let keys = Self::assemble(Some(encoding), decoding, algorithm);
        let claims = serde_json::json!({ "exp": 4_102_444_800_u64 });
        let token = match keys.sign(&claims) {
            Ok(token) => token,
            Err(SignTokenError::Encode(error)) => return Err(InvalidJwtSecret(error)),
            Err(SignTokenError::VerifyOnly) => {
                return Err(InvalidJwtSecret(ErrorKind::InvalidKeyFormat.into()));
            }
        };
        keys.decode::<serde_json::Value>(&token)
            .map_err(InvalidJwtSecret)?;
        Ok(keys)
    }

    fn assemble(
        encoding: Option<EncodingKey>,
        decoding: DecodingKey,
        algorithm: Algorithm,
    ) -> Self {
        Self {
            keys: Arc::new(Keys::Own(Box::new(OwnKey {
                encoding,
                decoding,
                header: Header::new(algorithm),
                validation: default_validation(algorithm),
            }))),
        }
    }

    /// Changes the rules a token is checked against, such as the audience, issuer or leeway, by editing the `Validation` of these keys. It starts as the default for the key's algorithm, with `exp` and `nbf` checked with a leeway of 60 seconds, and a second call edits what the first one left. Returns the adjusted keys.
    ///
    /// On keys from `from_jwks` the rules apply to every key of the set, and a change to `algorithms` is ignored: each key keeps its own. An audience or issuer you set there is required too: a token that leaves the claim out is refused, unless you set `validate_aud` to `false` for the audience. On the other keys such a token passes unless you add the claim to `required_spec_claims`.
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
        let keys = match &*self.keys {
            Keys::Own(key) => {
                let mut validation = key.validation.clone();
                configure(&mut validation);
                Keys::Own(Box::new(OwnKey {
                    encoding: key.encoding.clone(),
                    decoding: key.decoding.clone(),
                    header: key.header.clone(),
                    validation,
                }))
            }
            Keys::Set { rules, keys } => {
                let mut rules = rules.clone();
                configure(&mut rules);
                let keys = keys.iter().map(|key| key.with_rules(&rules)).collect();
                Keys::Set { rules, keys }
            }
        };
        Self {
            keys: Arc::new(keys),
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
        let Keys::Own(key) = &*self.keys else {
            return Err(SignTokenError::VerifyOnly);
        };
        let encoding = key.encoding.as_ref().ok_or(SignTokenError::VerifyOnly)?;
        jsonwebtoken::encode(&key.header, claims, encoding).map_err(SignTokenError::Encode)
    }

    fn decode<C: DeserializeOwned>(&self, token: &str) -> jsonwebtoken::errors::Result<C> {
        let (decoding, validation) = match &*self.keys {
            Keys::Own(key) => (&key.decoding, &key.validation),
            Keys::Set { keys, .. } => {
                let id = jsonwebtoken::decode_header(token)?.kid;
                let key = find_key(keys, id.as_deref()).ok_or(ErrorKind::InvalidKeyFormat)?;
                (&key.decoding, &key.validation)
            }
        };
        jsonwebtoken::decode::<C>(token, decoding, validation).map(|data| data.claims)
    }

    pub(crate) fn decode_claims<C: DeserializeOwned>(
        &self,
        token: &str,
    ) -> Result<C, InvalidToken> {
        self.decode(token).map_err(|e| InvalidToken(e.to_string()))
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
    if algorithm.family() != AlgorithmFamily::Ec {
        return Err(InvalidJwtSecret(ErrorKind::InvalidAlgorithm.into()));
    }
    if has_expected_length(decoding, algorithm) {
        Ok(())
    } else {
        Err(InvalidJwtSecret(ErrorKind::InvalidEcdsaKey.into()))
    }
}

fn has_expected_length(decoding: &DecodingKey, algorithm: Algorithm) -> bool {
    let expected = match algorithm {
        Algorithm::ES256 => 65,
        Algorithm::ES384 => 97,
        Algorithm::EdDSA => 32,
        _ => return true,
    };
    decoding
        .try_get_as_bytes()
        .is_ok_and(|bytes| bytes.len() == expected)
}

const ORDER_EIGHT: [u8; 32] = [
    0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0,
    0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05,
];
const OTHER_ORDER_EIGHT: [u8; 32] = [
    0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f,
    0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0x7a,
];
const SMALL_ORDER_POINTS: [[u8; 32]; 7] = [
    [0; 32],
    first_byte_then(1, 0, 0),
    ORDER_EIGHT,
    OTHER_ORDER_EIGHT,
    first_byte_then(0xec, 0xff, 0x7f),
    first_byte_then(0xed, 0xff, 0x7f),
    first_byte_then(0xee, 0xff, 0x7f),
];

const fn first_byte_then(first: u8, middle: u8, last: u8) -> [u8; 32] {
    let mut bytes = [middle; 32];
    bytes[0] = first;
    bytes[31] = last;
    bytes
}

fn has_small_order(decoding: &DecodingKey) -> bool {
    let Ok(Ok(mut point)) = decoding.try_get_as_bytes().map(<[u8; 32]>::try_from) else {
        return false;
    };
    point[31] &= 0x7f;
    SMALL_ORDER_POINTS.contains(&point)
}

fn is_strong_rsa(decoding: &DecodingKey) -> bool {
    let DecodingKeyKind::RsaModulusExponent { n, e } = decoding.kind() else {
        return true;
    };
    let bits = |number: &[u8]| {
        let zeros = number.iter().take_while(|byte| **byte == 0).count();
        let first = number
            .get(zeros)
            .map_or(8, |byte| byte.leading_zeros() as usize);
        (number.len() - zeros) * 8 - if zeros == number.len() { 0 } else { first }
    };
    let is_odd = |number: &[u8]| number.last().is_some_and(|byte| byte % 2 == 1);
    (2048..=8192).contains(&bits(n)) && is_odd(n) && (2..=33).contains(&bits(e)) && is_odd(e)
}

fn signature_algorithm(jwk: &Jwk) -> Option<Algorithm> {
    if !may_verify(&jwk.common) {
        return None;
    }
    let inferred = match &jwk.algorithm {
        AlgorithmParameters::RSA(_) => Algorithm::RS256,
        AlgorithmParameters::EllipticCurve(key) => match key.curve {
            EllipticCurve::P256 => Algorithm::ES256,
            EllipticCurve::P384 => Algorithm::ES384,
            _ => return None,
        },
        AlgorithmParameters::OctetKeyPair(key) if key.curve == EllipticCurve::Ed25519 => {
            Algorithm::EdDSA
        }
        _ => return None,
    };
    let Some(named) = jwk.common.key_algorithm else {
        return Some(inferred);
    };
    let named = Algorithm::try_from(named).ok()?;
    let fits = match inferred {
        Algorithm::RS256 => named.family() == AlgorithmFamily::Rsa,
        _ => named == inferred,
    };
    fits.then_some(named)
}

fn may_verify(key: &CommonParameters) -> bool {
    let signs = matches!(key.public_key_use, None | Some(PublicKeyUse::Signature));
    signs
        && key
            .key_operations
            .as_ref()
            .is_none_or(|operations| operations.contains(&KeyOperations::Verify))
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
