use axum_autodoc_macros::DocError;

#[derive(DocError)]
enum LookupError {
    #[doc_error(status = 404)]
    /// not found
    Missing,
    /// already exists
    Exists,
}

fn main() {}
