use crate::domain::{
    ArtifactWriteError, ArtifactWriter, ClientRenderer, DocsPage, DocsRenderer, Document,
    SerializeError, SpecSerializer,
};
use std::sync::Arc;
use thiserror::Error;

/// No client renderer is configured, so there is no client to export.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("no client renderer is configured")]
pub struct ClientDisabled;

/// Why exporting the client failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ExportClientError {
    /// No client renderer is configured.
    #[error(transparent)]
    Disabled(#[from] ClientDisabled),
    /// The client could not be written to its target.
    #[error(transparent)]
    Write(#[from] ArtifactWriteError),
}

#[derive(Clone)]
pub struct PublishService {
    serializer: Arc<dyn SpecSerializer>,
    docs: Option<Arc<dyn DocsRenderer>>,
    client: Option<Arc<dyn ClientRenderer>>,
    writer: Arc<dyn ArtifactWriter>,
}

impl std::fmt::Debug for PublishService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PublishService")
            .field("docs", &self.docs.is_some())
            .field("client", &self.client.is_some())
            .finish_non_exhaustive()
    }
}

impl PublishService {
    pub fn new(
        serializer: Arc<dyn SpecSerializer>,
        docs: Option<Arc<dyn DocsRenderer>>,
        client: Option<Arc<dyn ClientRenderer>>,
        writer: Arc<dyn ArtifactWriter>,
    ) -> Self {
        Self {
            serializer,
            docs,
            client,
            writer,
        }
    }

    pub fn spec(&self, document: &Document) -> Result<String, SerializeError> {
        self.serializer.serialize(document)
    }

    pub fn docs_page(&self, document: &Document, spec_url: &str, embed: bool) -> Option<String> {
        let embedded_spec = if embed {
            self.serializer.serialize(document).ok()
        } else {
            None
        };
        let page = DocsPage {
            title: document.info.title.clone(),
            spec_url: spec_url.to_string(),
            embedded_spec,
        };
        self.docs.as_ref().map(|renderer| renderer.render(&page))
    }

    pub fn client(&self, document: &Document) -> Result<String, ClientDisabled> {
        let renderer = self.client.as_ref().ok_or(ClientDisabled)?;
        Ok(renderer.render(document))
    }

    pub fn export_spec(&self, spec: &str, target: &str) -> Result<(), ArtifactWriteError> {
        self.writer.write(target, spec)
    }

    pub fn export_client(
        &self,
        document: &Document,
        target: &str,
    ) -> Result<(), ExportClientError> {
        let source = self.client(document)?;
        self.writer.write(target, &source)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Info;
    use std::sync::Mutex;

    struct TitleSerializer;
    impl SpecSerializer for TitleSerializer {
        fn serialize(&self, document: &Document) -> Result<String, SerializeError> {
            match document.info.title.as_str() {
                "broken" => Err(SerializeError("broken".into())),
                title => Ok(title.to_string()),
            }
        }
    }

    struct PageRenderer;
    impl DocsRenderer for PageRenderer {
        fn render(&self, page: &DocsPage) -> String {
            match &page.embedded_spec {
                Some(spec) => format!("{}#{spec}", page.title),
                None => format!("{}@{}", page.title, page.spec_url),
            }
        }
    }

    struct PathCount;
    impl ClientRenderer for PathCount {
        fn render(&self, document: &Document) -> String {
            format!("paths={}", document.paths.len())
        }
    }

    #[derive(Default)]
    struct MemoryWriter {
        files: Mutex<Vec<(String, String)>>,
        fail: bool,
    }
    impl ArtifactWriter for MemoryWriter {
        fn write(&self, target: &str, contents: &str) -> Result<(), ArtifactWriteError> {
            if self.fail {
                return Err(ArtifactWriteError {
                    target: target.into(),
                    reason: "read-only".into(),
                });
            }
            if let Ok(mut files) = self.files.lock() {
                files.push((target.into(), contents.into()));
            }
            Ok(())
        }
    }

    fn document(title: &str) -> Document {
        Document::new(Info {
            title: title.into(),
            ..Info::default()
        })
    }

    fn service(writer: Arc<MemoryWriter>, with_extras: bool) -> PublishService {
        PublishService::new(
            Arc::new(TitleSerializer),
            with_extras.then(|| Arc::new(PageRenderer) as Arc<dyn DocsRenderer>),
            with_extras.then(|| Arc::new(PathCount) as Arc<dyn ClientRenderer>),
            writer,
        )
    }

    #[test]
    fn serializes_spec() {
        let s = service(Arc::default(), true);
        assert_eq!(s.spec(&document("API")), Ok("API".to_string()));
        assert_eq!(
            s.spec(&document("broken")),
            Err(SerializeError("broken".into()))
        );
    }

    #[test]
    fn renders_docs_page_only_when_enabled() {
        let doc = document("API");
        assert_eq!(
            service(Arc::default(), true).docs_page(&doc, "/openapi/json", false),
            Some("API@/openapi/json".to_string())
        );
        assert_eq!(
            service(Arc::default(), true).docs_page(&doc, "/openapi/json", true),
            Some("API#API".to_string())
        );
        assert_eq!(
            service(Arc::default(), false).docs_page(&doc, "/x", false),
            None
        );
    }

    #[test]
    fn renders_client_or_reports_disabled() {
        let doc = document("API");
        assert_eq!(
            service(Arc::default(), true).client(&doc),
            Ok("paths=0".into())
        );
        assert_eq!(
            service(Arc::default(), false).client(&doc),
            Err(ClientDisabled)
        );
    }

    #[test]
    fn exports_client_through_writer() {
        let writer = Arc::new(MemoryWriter::default());
        let s = service(Arc::clone(&writer), true);
        assert_eq!(s.export_client(&document("API"), "web/api.ts"), Ok(()));
        let files = writer.files.lock().map(|f| f.clone()).unwrap_or_default();
        assert_eq!(
            files,
            vec![("web/api.ts".to_string(), "paths=0".to_string())]
        );
    }

    #[test]
    fn exports_spec_through_writer() {
        let writer = Arc::new(MemoryWriter::default());
        let s = service(Arc::clone(&writer), false);
        assert_eq!(s.export_spec("{}", "api/openapi.json"), Ok(()));
        let files = writer.files.lock().map(|f| f.clone()).unwrap_or_default();
        assert_eq!(
            files,
            vec![("api/openapi.json".to_string(), "{}".to_string())]
        );
    }

    #[test]
    fn export_spec_reports_write_errors() {
        let failing = Arc::new(MemoryWriter {
            fail: true,
            ..MemoryWriter::default()
        });
        assert!(matches!(
            service(failing, false).export_spec("{}", "a.json"),
            Err(ArtifactWriteError { .. })
        ));
    }

    #[test]
    fn export_reports_disabled_and_write_errors() {
        let doc = document("API");
        assert_eq!(
            service(Arc::default(), false).export_client(&doc, "a.ts"),
            Err(ExportClientError::Disabled(ClientDisabled))
        );
        let failing = Arc::new(MemoryWriter {
            fail: true,
            ..MemoryWriter::default()
        });
        assert!(matches!(
            service(failing, true).export_client(&doc, "a.ts"),
            Err(ExportClientError::Write(_))
        ));
    }
}
