use super::errors::{InvalidEmail, InvalidName};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    pub const MAX_LEN: usize = 50;

    pub fn try_new(value: &str) -> Result<Self, InvalidName> {
        let value = value.trim();
        if value.is_empty() || value.chars().count() > Self::MAX_LEN {
            return Err(InvalidName(value.to_string()));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn try_new(value: &str) -> Result<Self, InvalidEmail> {
        let value = value.trim().to_lowercase();
        let valid = value
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
        if !valid {
            return Err(InvalidEmail(value));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub name: Name,
    pub email: Email,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub number: u32,
    pub size: u32,
}

impl Page {
    pub fn new(number: Option<u32>, size: Option<u32>) -> Self {
        Self {
            number: number.unwrap_or(1).max(1),
            size: size.unwrap_or(20).clamp(1, 100),
        }
    }

    pub fn offset(self) -> usize {
        (self.number as usize - 1).saturating_mul(self.size as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalized_and_validated() {
        assert_eq!(
            Email::try_new(" Ann@X.com ").map(|e| e.0),
            Ok("ann@x.com".into())
        );
        assert!(Email::try_new("nope").is_err());
    }

    #[test]
    fn name_rejects_empty_and_long_values() {
        assert!(Name::try_new("Ann").is_ok());
        assert!(Name::try_new("  ").is_err());
        assert!(Name::try_new(&"a".repeat(51)).is_err());
    }

    #[test]
    fn huge_pages_do_not_overflow() {
        let page = Page::new(Some(u32::MAX), Some(100));
        assert_eq!(page.offset(), (u32::MAX as usize - 1) * 100);
    }

    #[test]
    fn page_has_sane_defaults() {
        assert_eq!(
            Page::new(None, None),
            Page {
                number: 1,
                size: 20
            }
        );
        assert_eq!(Page::new(Some(3), Some(500)).offset(), 200);
    }
}
