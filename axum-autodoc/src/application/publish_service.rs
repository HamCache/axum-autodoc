use crate::domain::{
    ArtifactWriteError, ArtifactWriter, ClientRenderer, DocsPage, DocsRenderer, Document,
    SerializeError, SpecSerializer,
};
use std::sync::Arc;
use thiserror::Error;

/// No client renderer is configured, so there is no client to export.
///
/// It comes back inside `ExportClientError::Disabled` from `try_finish` when `export_ts` is set in a build without the `ts` feature, which has no client renderer. Only a debug build, or one with `.export_in_release(true)`, runs the export; a release build skips it and returns no error:
///
/// ```
/// use axum_autodoc::error::{ClientDisabled, ExportClientError};
///
/// let error = ExportClientError::from(ClientDisabled);
/// assert!(matches!(&error, ExportClientError::Disabled(_)));
/// assert_eq!(error.to_string(), "no client renderer is configured");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("no client renderer is configured")]
pub struct ClientDisabled;

/// Why exporting the client failed.
///
/// `try_finish` returns it inside `FinishError::Export`. `Write` means the file could not be written (fix the path or its permissions); `Disabled` means `export_ts` was set without the `ts` feature, in a debug build or with `.export_in_release(true)` (a release build skips the export; turn the feature on, or drop the export):
///
/// ```
/// use axum_autodoc::error::{ExportClientError, FinishError};
/// use axum_autodoc::{ApiRouter, OpenApi};
///
/// let blocker = std::env::temp_dir().join(format!("axum-autodoc-export-error-{}", std::process::id()));
/// std::fs::write(&blocker, "a file, not a directory").unwrap();
/// let target = blocker.join("openapi.json").display().to_string();
///
/// let config = OpenApi::new().export_spec(&target).export_in_release(true);
/// let result = ApiRouter::<()>::new().openapi(config).try_finish(());
/// std::fs::remove_file(&blocker).unwrap();
///
/// match result {
///     Err(FinishError::Export(ExportClientError::Write(error))) => assert_eq!(error.target, target),
///     Err(FinishError::Export(ExportClientError::Disabled(_))) => panic!("only export_ts needs the ts feature"),
///     other => panic!("expected an export failure, got {other:?}"),
/// }
/// ```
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

    pub fn docs_page(
        &self,
        document: &Document,
        page_path: &str,
        spec_path: &str,
        embedded_spec: Option<&str>,
    ) -> Option<String> {
        let page = DocsPage {
            title: document.info.title.clone(),
            spec_url: spec_path.to_string(),
            spec_href: document_href(page_path, spec_path),
            embedded_spec: embedded_spec.map(str::to_string),
        };
        self.docs.as_ref().map(|renderer| renderer.render(&page))
    }

    pub fn client(&self, document: &Document) -> Result<String, ClientDisabled> {
        let renderer = self.client.as_ref().ok_or(ClientDisabled)?;
        Ok(renderer.render(document))
    }

    pub fn export(&self, text: &str, target: &str) -> Result<(), ArtifactWriteError> {
        self.writer.write(target, text)
    }
}

fn document_href(page_path: &str, spec_path: &str) -> String {
    let page_depth_varies = page_path.contains("{*");
    if page_depth_varies {
        spec_path.to_string()
    } else {
        relative_href(page_path, spec_path)
    }
}

fn relative_href(page_path: &str, target_path: &str) -> String {
    let (page_folder, _) = page_path.rsplit_once('/').unwrap_or_default();
    let (target_folder, target_name) = target_path.rsplit_once('/').unwrap_or(("", target_path));
    let page_folders: Vec<&str> = page_folder.split('/').collect();
    let target_folders: Vec<&str> = target_folder.split('/').collect();
    let shared = page_folders
        .iter()
        .zip(&target_folders)
        .take_while(|(page, target)| page == target)
        .count();

    let mut segments = vec![".."; page_folders.len() - shared];
    segments.extend(&target_folders[shared..]);
    segments.push(target_name);

    let reads_as_root_or_scheme = segments[0].is_empty() || segments[0].contains(':');
    if reads_as_root_or_scheme {
        segments.insert(0, ".");
    }
    segments.join("/")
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
            service(Arc::default(), true).docs_page(&doc, "/openapi", "/openapi/json", None),
            Some("API@/openapi/json".to_string())
        );
        assert_eq!(
            service(Arc::default(), true).docs_page(&doc, "/openapi", "/openapi/json", Some("API")),
            Some("API#API".to_string())
        );
        assert_eq!(
            service(Arc::default(), false).docs_page(&doc, "/openapi", "/x", None),
            None
        );
    }

    #[test]
    fn links_the_document_relative_to_the_page() {
        for (page, document, href) in [
            ("/openapi", "/openapi/json", "openapi/json"),
            ("/docs", "/spec.json", "spec.json"),
            ("/a/docs", "/spec.json", "../spec.json"),
            ("/a/docs", "/b/c/spec.json", "../b/c/spec.json"),
            ("/docs/", "/docs/openapi.json", "openapi.json"),
            ("/docs", "/v1:spec.json", "./v1:spec.json"),
            ("/docs", "/", "./"),
            ("/a/docs", "/a/", "./"),
            ("/docs", "//spec.json", ".//spec.json"),
            ("/", "/json", "json"),
        ] {
            assert_eq!(relative_href(page, document), href, "{page} -> {document}");
        }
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
        let source = s.client(&document("API"));
        assert_eq!(
            s.export(source.as_deref().unwrap_or_default(), "web/api.ts"),
            Ok(())
        );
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
        assert_eq!(s.export("{}", "api/openapi.json"), Ok(()));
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
            service(failing, false).export("{}", "a.json"),
            Err(ArtifactWriteError { .. })
        ));
    }

    #[test]
    fn export_reports_write_errors() {
        let failing = Arc::new(MemoryWriter {
            fail: true,
            ..MemoryWriter::default()
        });
        assert!(matches!(
            service(failing, true).export("x", "a.ts"),
            Err(ArtifactWriteError { .. })
        ));
    }
}
