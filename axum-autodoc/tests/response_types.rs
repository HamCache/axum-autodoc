#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

use axum::body::Bytes;
use axum::http::Response;
use axum::http::response::Parts;
use axum::response::NoContent;
use axum_autodoc::ApiRouter;
use http_body_util::Full;
use serde_json::Value;

fn responses(router: &ApiRouter, path: &str) -> Value {
    let document = serde_json::to_value(router.document()).unwrap();
    document["paths"][path]["get"]["responses"].clone()
}

fn keys(responses: &Value) -> Vec<String> {
    responses.as_object().unwrap().keys().cloned().collect()
}

async fn axum_no_content() -> NoContent {
    NoContent
}

#[allow(deprecated)]
async fn crate_no_content() -> axum_autodoc::NoContent {
    axum_autodoc::NoContent
}

async fn string_response() -> Response<String> {
    Response::new("text".to_string())
}

async fn full_response() -> Response<Full<Bytes>> {
    Response::new(Full::new(Bytes::from_static(b"bytes")))
}

async fn parts_alone() -> Parts {
    Response::new(()).into_parts().0
}

#[test]
fn axum_no_content_is_204() {
    let documented = responses(&ApiRouter::new().get("/gone", axum_no_content), "/gone");
    let crate_no_content = responses(&ApiRouter::new().get("/gone", crate_no_content), "/gone");

    assert_eq!(keys(&documented), ["204"]);
    assert!(documented["204"].get("content").is_none());
    assert_eq!(documented, crate_no_content);
}

#[test]
fn any_body_response_documents_nothing() {
    let router: ApiRouter = ApiRouter::new()
        .get("/string", string_response)
        .get("/full", full_response)
        .get("/parts", parts_alone);
    let document = serde_json::to_value(router.document()).unwrap();

    for path in ["/string", "/full", "/parts"] {
        assert_eq!(
            keys(&document["paths"][path]["get"]["responses"]),
            Vec::<String>::new(),
            "{path}"
        );
    }
}

#[cfg(feature = "extra")]
mod extra {
    use super::{keys, responses};
    use axum::http::StatusCode;
    use axum_autodoc::ApiRouter;
    use axum_extra::response::{Css, JavaScript, Wasm};
    use serde_json::json;

    async fn script() -> JavaScript<&'static str> {
        JavaScript("console.log(1)")
    }

    async fn style() -> Css<String> {
        Css("p {}".to_string())
    }

    async fn module() -> Wasm<Vec<u8>> {
        Wasm(vec![0, 97, 115, 109])
    }

    async fn created_script() -> JavaScript<(StatusCode, &'static str)> {
        JavaScript((StatusCode::CREATED, "console.log(1)"))
    }

    #[test]
    fn javascript_css_wasm_media_types() {
        let router: ApiRouter = ApiRouter::new()
            .get("/script", script)
            .get("/style", style)
            .get("/module", module);
        let document = serde_json::to_value(router.document()).unwrap();

        for (path, content) in [
            (
                "/script",
                json!({"application/javascript": {"schema": {"type": "string"}}}),
            ),
            (
                "/style",
                json!({"text/css": {"schema": {"type": "string"}}}),
            ),
            (
                "/module",
                json!({"application/wasm": {"schema": {
                    "type": "string",
                    "format": "binary",
                    "contentMediaType": "application/wasm",
                }}}),
            ),
        ] {
            let responses = &document["paths"][path]["get"]["responses"];
            assert_eq!(keys(responses), ["200"], "{path}");
            assert_eq!(responses["200"]["content"], content, "{path}");
        }
    }

    #[test]
    fn wrapper_keeps_the_inner_status() {
        let documented = responses(
            &ApiRouter::new().get("/created", created_script),
            "/created",
        );

        assert_eq!(keys(&documented), ["default"]);
        assert_eq!(
            documented["default"]["content"],
            json!({"application/javascript": {"schema": {"type": "string"}}})
        );
    }
}
