/// What a docs page renderer needs to draw the page.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocsPage {
    /// The page's title, written into the HTML `<title>`.
    pub title: String,
    /// The spec path as configured, such as `/openapi/json`. It has no mount prefix, so a page served under one should link to `spec_href` instead.
    pub spec_url: String,
    /// The link from the page to the document, relative to the page, such as `openapi/json`, so it also resolves when the app is nested under a prefix or sits behind a proxy that strips one.
    ///
    /// It does not reach the document when the page is opened with a trailing slash its path does not have, when a proxy serves the page at a path of another depth, or when the page or the document is at `/` in an app nested under a prefix. For a page on a wildcard path (`/docs/{*page}`) it is the same as `spec_url`.
    pub spec_href: String,
    /// The document as JSON text when the page holds it inline (`embed_spec(true)`); `None` when the page fetches it.
    pub embedded_spec: Option<String>,
}

/// Draws the docs page: turns a `DocsPage` into the HTML the docs route serves.
///
/// Implement it to serve a provider of your own; `ScalarRenderer` and `SwaggerRenderer` are the two the crate ships.
///
/// ```
/// use axum::body::Body;
/// use axum::http::Request;
/// use axum_autodoc::{ApiRouter, DocsPage, DocsRenderer, OpenApi, Provider};
/// use http_body_util::BodyExt;
/// use tower::ServiceExt;
///
/// struct Redoc;
///
/// impl DocsRenderer for Redoc {
///     fn render(&self, page: &DocsPage) -> String {
///         format!("<redoc spec-url=\"{}\"></redoc>", page.spec_href)
///     }
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let config = OpenApi::new().provider(Provider::custom(Redoc));
/// let app: axum::Router = ApiRouter::new().openapi(config).finish(());
/// # #[cfg(not(autodoc_disabled))]
/// # {
/// let request = Request::get("/openapi").body(Body::empty()).unwrap();
/// let response = app.oneshot(request).await.unwrap();
/// let page = response.into_body().collect().await.unwrap().to_bytes();
/// assert!(String::from_utf8_lossy(&page).contains("<redoc"));
/// # }
/// # }
/// ```
pub trait DocsRenderer: Send + Sync {
    /// Returns the complete HTML page for `page`.
    fn render(&self, page: &DocsPage) -> String;
}

#[cfg(not(autodoc_disabled))]
pub use docs::{ArtifactWriter, ClientRenderer, SpecSerializer};

#[cfg(not(autodoc_disabled))]
mod docs {
    use crate::domain::{ArtifactWriteError, Document, SerializeError};

    pub trait SpecSerializer: Send + Sync {
        fn serialize(&self, document: &Document) -> Result<String, SerializeError>;
    }

    pub trait ClientRenderer: Send + Sync {
        fn render(&self, document: &Document) -> String;
    }

    pub trait ArtifactWriter: Send + Sync {
        fn write(&self, target: &str, contents: &str) -> Result<(), ArtifactWriteError>;
    }
}
