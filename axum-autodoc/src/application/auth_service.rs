use super::AuthenticateError;
use crate::domain::{BearerToken, MissingCredentials, TokenVerifier};
use std::sync::Arc;

pub struct AuthService<C> {
    verifier: Arc<dyn TokenVerifier<C>>,
}

impl<C> Clone for AuthService<C> {
    fn clone(&self) -> Self {
        Self {
            verifier: Arc::clone(&self.verifier),
        }
    }
}

impl<C> std::fmt::Debug for AuthService<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthService").finish_non_exhaustive()
    }
}

impl<C> AuthService<C> {
    pub fn new(verifier: Arc<dyn TokenVerifier<C>>) -> Self {
        Self { verifier }
    }

    pub fn authenticate(&self, token: Option<BearerToken>) -> Result<C, AuthenticateError> {
        let token = token.ok_or(MissingCredentials)?;
        Ok(self.verifier.verify(&token)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::InvalidToken;

    struct AcceptsSecret;

    impl TokenVerifier<String> for AcceptsSecret {
        fn verify(&self, token: &BearerToken) -> Result<String, InvalidToken> {
            match token.as_str() {
                "secret" => Ok("ann".to_string()),
                other => Err(InvalidToken(format!("unknown token {other}"))),
            }
        }
    }

    fn service() -> AuthService<String> {
        AuthService::new(Arc::new(AcceptsSecret))
    }

    #[test]
    fn returns_claims_for_valid_token() {
        let token = BearerToken::try_new("secret").ok();
        assert_eq!(service().authenticate(token), Ok("ann".to_string()));
    }

    #[test]
    fn fails_when_token_is_missing() {
        assert_eq!(
            service().authenticate(None),
            Err(AuthenticateError::Missing(MissingCredentials))
        );
    }

    #[test]
    fn fails_when_token_is_invalid() {
        let token = BearerToken::try_new("wrong").ok();
        assert!(matches!(
            service().authenticate(token),
            Err(AuthenticateError::Invalid(_))
        ));
    }
}
