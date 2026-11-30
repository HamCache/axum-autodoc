#[cfg(feature = "jwt")]
use super::auth::BearerToken;
#[cfg(feature = "jwt")]
use super::errors::InvalidToken;

#[cfg(feature = "jwt")]
pub trait TokenVerifier<C>: Send + Sync {
    fn verify(&self, token: &BearerToken) -> Result<C, InvalidToken>;
}

#[cfg(not(autodoc_disabled))]
pub use docs::{ArtifactWriter, ClientRenderer, DocsPage, DocsRenderer, SpecSerializer};

#[cfg(not(autodoc_disabled))]
mod docs {
    use crate::domain::{ArtifactWriteError, Document, SerializeError};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DocsPage {
        pub title: String,
        pub spec_url: String,
        pub embedded_spec: Option<String>,
    }

    pub trait SpecSerializer: Send + Sync {
        fn serialize(&self, document: &Document) -> Result<String, SerializeError>;
    }

    pub trait DocsRenderer: Send + Sync {
        fn render(&self, page: &DocsPage) -> String;
    }

    pub trait ClientRenderer: Send + Sync {
        fn render(&self, document: &Document) -> String;
    }

    pub trait ArtifactWriter: Send + Sync {
        fn write(&self, target: &str, contents: &str) -> Result<(), ArtifactWriteError>;
    }
}
