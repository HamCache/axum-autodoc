use crate::domain::{ArtifactWriteError, ArtifactWriter};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default)]
pub struct FsArtifactWriter;

impl ArtifactWriter for FsArtifactWriter {
    fn write(&self, target: &str, contents: &str) -> Result<(), ArtifactWriteError> {
        let error = |e: std::io::Error| ArtifactWriteError {
            target: target.to_string(),
            reason: e.to_string(),
        };
        let path = Path::new(target);
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(error)?;
        }
        if std::fs::read_to_string(path).is_ok_and(|current| current == contents) {
            return Ok(());
        }
        std::fs::write(path, contents).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_parent_directories() {
        let dir = std::env::temp_dir().join(format!("axum-autodoc-fs-{}", std::process::id()));
        let target = dir.join("nested/api.ts");
        let target = target.to_string_lossy();
        assert_eq!(FsArtifactWriter.write(&target, "export {}"), Ok(()));
        assert_eq!(std::fs::read_to_string(&*target).unwrap(), "export {}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
