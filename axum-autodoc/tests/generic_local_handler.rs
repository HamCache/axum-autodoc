#![cfg(all(feature = "macros", not(autodoc_disabled)))]

mod common;

use axum_autodoc::{api, ApiRouter};
use common::spec;

trait Greeting {
    fn text() -> &'static str;
}

struct English;

impl Greeting for English {
    fn text() -> &'static str {
        "hello"
    }
}

#[tokio::test]
async fn api_metadata_applies_to_a_generic_handler_declared_inside_a_function() {
    #[api(summary = "Custom text")]
    async fn local_greet<G: Greeting>() -> &'static str {
        G::text()
    }

    let app = ApiRouter::new()
        .get("/greet", local_greet::<English>)
        .finish(());
    let s = spec(&app).await;
    assert_eq!(s["paths"]["/greet"]["get"]["summary"], "Custom text");
}
