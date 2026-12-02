use crate::domain::{BearerToken, InvalidToken, TokenVerifier};
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, AlgorithmFamily, DecodingKey, EncodingKey, Header, Validation};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("invalid JWT key: {0}")]
pub struct InvalidJwtSecret(#[source] jsonwebtoken::errors::Error);

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SignTokenError {
    #[error("cannot sign token: this key set is verify-only and has no private key")]
    VerifyOnly,
    #[error("cannot sign token: {0}")]
    Encode(#[source] jsonwebtoken::errors::Error),
}

struct Keys {
    encoding: Option<EncodingKey>,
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
        require_family(algorithm, AlgorithmFamily::Hmac)?;
        Ok(Self {
            keys: Arc::new(Keys {
                encoding: Some(EncodingKey::from_secret(secret).map_err(InvalidJwtSecret)?),
                decoding: DecodingKey::from_secret(secret).map_err(InvalidJwtSecret)?,
                header: Header::new(algorithm),
                validation: Validation::new(algorithm),
            }),
        })
    }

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

    pub fn ed_pem(private_pem: &[u8], public_pem: &[u8]) -> Result<Self, InvalidJwtSecret> {
        let encoding = EncodingKey::from_ed_pem(private_pem).map_err(InvalidJwtSecret)?;
        let decoding = DecodingKey::from_ed_pem(public_pem).map_err(InvalidJwtSecret)?;
        Self::assemble_pair(encoding, decoding, Algorithm::EdDSA)
    }

    pub fn rsa_verifier_pem(
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Rsa)?;
        let decoding = DecodingKey::from_rsa_pem(public_pem).map_err(InvalidJwtSecret)?;
        Ok(Self::assemble(None, decoding, algorithm))
    }

    pub fn ec_verifier_pem(
        public_pem: &[u8],
        algorithm: Algorithm,
    ) -> Result<Self, InvalidJwtSecret> {
        require_family(algorithm, AlgorithmFamily::Ec)?;
        let decoding = DecodingKey::from_ec_pem(public_pem).map_err(InvalidJwtSecret)?;
        require_curve(&decoding, algorithm)?;
        Ok(Self::assemble(None, decoding, algorithm))
    }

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
                validation: Validation::new(algorithm),
            }),
        }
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
        let encoding = self
            .keys
            .encoding
            .as_ref()
            .ok_or(SignTokenError::VerifyOnly)?;
        jsonwebtoken::encode(&self.keys.header, claims, encoding).map_err(SignTokenError::Encode)
    }

    pub fn verifier<C>(&self) -> JwtVerifier<C> {
        JwtVerifier {
            keys: self.clone(),
            claims: PhantomData,
        }
    }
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
