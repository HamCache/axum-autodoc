use super::errors::EmptyToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BearerToken(String);

impl BearerToken {
    pub fn try_new(token: &str) -> Result<Self, EmptyToken> {
        let token = token.trim();
        if token.is_empty() {
            return Err(EmptyToken);
        }
        Ok(Self(token.to_string()))
    }

    pub fn from_authorization(header: &str) -> Result<Self, EmptyToken> {
        let (scheme, token) = header.split_once(' ').ok_or(EmptyToken)?;
        if !scheme.eq_ignore_ascii_case("bearer") {
            return Err(EmptyToken);
        }
        Self::try_new(token)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bearer_header() {
        let token = BearerToken::from_authorization("Bearer abc");
        assert_eq!(token.map(|t| t.0), Ok("abc".to_string()));
    }

    #[test]
    fn rejects_other_schemes_and_empty_tokens() {
        assert_eq!(
            BearerToken::from_authorization("Basic abc"),
            Err(EmptyToken)
        );
        assert_eq!(BearerToken::from_authorization("Bearer  "), Err(EmptyToken));
        assert_eq!(BearerToken::try_new(""), Err(EmptyToken));
    }
}
