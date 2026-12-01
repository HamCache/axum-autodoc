use axum_autodoc_macros::DocError;

struct Body;

#[derive(DocError)]
#[doc_error(status = 400)]
enum Enum {
    #[doc_error(status = 400)]
    Bad,
}

#[derive(DocError)]
enum Variant {
    #[doc_error(status = 400, body = Body)]
    Bad,
}

fn main() {}
