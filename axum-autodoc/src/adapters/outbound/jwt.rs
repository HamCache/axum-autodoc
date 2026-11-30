use crate::domain::{BearerToken, InvalidToken, TokenVerifier};
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, AlgorithmFamily, DecodingKey, EncodingKey, Header, Validation};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::marker::PhantomData;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("invalid JWT secret: {0}")]
pub struct InvalidJwtSecret(#[source] jsonwebtoken::errors::Error);

#[derive(Debug, Error)]
#[error("cannot sign token: {0}")]
pub struct SignTokenError(#[source] jsonwebtoken::errors::Error);

struct Keys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    header: Header,
    validation: Validation,
}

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
    pub fn hs256(secret: &[u8]) -> Result<Self, InvalidJwtSecret> {
        Self::hmac(secret, Algorithm::HS256)
    }

    pub fn hmac(secret: &[u8], algorithm: Algorithm) -> Result<Self, InvalidJwtSecret> {
        if algorithm.family() != AlgorithmFamily::Hmac {
            return Err(InvalidJwtSecret(ErrorKind::InvalidAlgorithm.into()));
        }
        Ok(Self {
            keys: Arc::new(Keys {
                encoding: EncodingKey::from_secret(secret).map_err(InvalidJwtSecret)?,
                decoding: DecodingKey::from_secret(secret).map_err(InvalidJwtSecret)?,
                header: Header::new(algorithm),
                validation: Validation::new(algorithm),
            }),
        })
    }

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

    pub fn sign<C: Serialize>(&self, claims: &C) -> Result<String, SignTokenError> {
        jsonwebtoken::encode(&self.keys.header, claims, &self.keys.encoding).map_err(SignTokenError)
    }

    pub fn verifier<C>(&self) -> JwtVerifier<C> {
        JwtVerifier {
            keys: self.clone(),
            claims: PhantomData,
        }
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

impl<C: DeserializeOwned> TokenVerifier<C> for JwtVerifier<C> {
    fn verify(&self, token: &BearerToken) -> Result<C, InvalidToken> {
        jsonwebtoken::decode::<C>(
            token.as_str(),
            &self.keys.keys.decoding,
            &self.keys.keys.validation,
        )
        .map(|data| data.claims)
        .map_err(|e| InvalidToken(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Claims {
        sub: String,
        exp: u64,
    }

    fn far_future() -> u64 {
        4_102_444_800
    }

    #[test]
    fn signs_and_verifies() {
        let keys = JwtKeys::hs256(b"secret").unwrap();
        let claims = Claims {
            sub: "ann".into(),
            exp: far_future(),
        };
        let token = BearerToken::try_new(&keys.sign(&claims).unwrap()).unwrap();
        assert_eq!(keys.verifier::<Claims>().verify(&token).unwrap(), claims);
    }

    #[test]
    fn rejects_tokens_from_another_key() {
        let token = JwtKeys::hs256(b"one")
            .unwrap()
            .sign(&Claims {
                sub: "ann".into(),
                exp: far_future(),
            })
            .unwrap();
        let token = BearerToken::try_new(&token).unwrap();
        let other = JwtKeys::hs256(b"two").unwrap();
        assert!(other.verifier::<Claims>().verify(&token).is_err());
    }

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
