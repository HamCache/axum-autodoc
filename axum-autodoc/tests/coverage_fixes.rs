#![allow(clippy::unwrap_used, dead_code, unused_imports)]

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, DocContext, DocInput};
use common::{send, spec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "extra")]
mod extra {
    use super::*;
    use axum::extract::FromRequest;
    use axum::response::IntoResponse;
    use axum_extra::extract::JsonLines;
    use axum_extra::headers::ContentLength;
    use axum_extra::json_lines::AsResponse;
    use axum_extra::TypedHeader;
    use bytes::BytesMut;
    use std::convert::Infallible;

    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Entry {
        pub name: String,
    }

    pub struct RawBody(pub BytesMut);

    impl<S: Send + Sync> FromRequest<S> for RawBody {
        type Rejection = StatusCode;

        async fn from_request(req: Request<Body>, state: &S) -> Result<Self, Self::Rejection> {
            let bytes = axum::body::Bytes::from_request(req, state)
                .await
                .map_err(|_| StatusCode::BAD_REQUEST)?;
            Ok(Self(BytesMut::from(&bytes[..])))
        }
    }

    impl DocInput for RawBody {
        fn describe(cx: &mut DocContext<'_>) {
            <BytesMut as DocInput>::describe(cx);
        }
    }

    pub async fn bytes_mut_in(_body: RawBody) -> BytesMut {
        BytesMut::from(&b"ok"[..])
    }

    pub async fn form_out() -> axum::Form<Entry> {
        axum::Form(Entry {
            name: "ann".to_string(),
        })
    }

    pub async fn lines_in(_lines: JsonLines<Entry>) -> &'static str {
        "ok"
    }

    pub async fn lines_out() -> JsonLines<
        futures_util::stream::Iter<std::vec::IntoIter<Result<Entry, Infallible>>>,
        AsResponse,
    > {
        JsonLines::new(futures_util::stream::iter(vec![Ok(Entry {
            name: "ann".to_string(),
        })]))
    }

    pub async fn optional_length(_length: Option<TypedHeader<ContentLength>>) -> &'static str {
        "ok"
    }

    pub fn app() -> axum::Router {
        ApiRouter::new()
            .post("/bytes-mut", bytes_mut_in)
            .get("/form-out", form_out)
            .post("/lines-in", lines_in)
            .get("/lines-out", lines_out)
            .get("/optional-length", optional_length)
            .finish(())
    }
}

#[cfg(all(feature = "extra", not(autodoc_disabled)))]
#[tokio::test]
async fn bytes_mut_documented_as_binary() {
    let s = spec(&extra::app()).await;
    let binary = serde_json::json!({
        "type": "string",
        "format": "binary",
        "contentMediaType": "application/octet-stream"
    });
    let op = &s["paths"]["/bytes-mut"]["post"];
    assert_eq!(
        op["requestBody"]["content"]["application/octet-stream"]["schema"],
        binary
    );
    assert_eq!(
        op["responses"]["200"]["content"]["application/octet-stream"]["schema"],
        binary
    );
}

#[cfg(all(feature = "extra", not(autodoc_disabled)))]
#[tokio::test]
async fn form_response_documented() {
    let s = spec(&extra::app()).await;
    let content = &s["paths"]["/form-out"]["get"]["responses"]["200"]["content"];
    assert_eq!(
        content["application/x-www-form-urlencoded"]["schema"],
        serde_json::json!({"$ref": "#/components/schemas/Entry"})
    );
    assert_eq!(
        s["components"]["schemas"]["Entry"]["properties"]["name"]["type"],
        "string"
    );
}

#[cfg(all(feature = "extra", not(autodoc_disabled)))]
#[tokio::test]
async fn json_lines_item_schema_from_its_stream() {
    let s = spec(&extra::app()).await;
    let item = serde_json::json!({"$ref": "#/components/schemas/Entry"});
    assert_eq!(s["openapi"], "3.2.0");
    assert_eq!(
        s["paths"]["/lines-out"]["get"]["responses"]["200"]["content"]["application/jsonl"]
            ["itemSchema"],
        item
    );
    assert_eq!(
        s["paths"]["/lines-in"]["post"]["requestBody"]["content"]["application/jsonl"]
            ["itemSchema"],
        item
    );
}

#[cfg(all(feature = "extra", not(autodoc_disabled)))]
#[tokio::test]
async fn optional_numeric_typed_header() {
    let s = spec(&extra::app()).await;
    let param = &s["paths"]["/optional-length"]["get"]["parameters"][0];
    assert_eq!(param["name"], "content-length");
    assert_eq!(param["in"], "header");
    assert_ne!(param["required"], true);
    assert_eq!(param["schema"]["type"], "integer");
    assert_eq!(param["schema"]["minimum"], 0);
}

#[cfg(feature = "garde")]
mod flattened {
    use super::*;
    use axum_autodoc::Headers;
    use garde::Validate;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Trace {
        #[serde(rename = "X-Trace")]
        #[garde(length(min = 1))]
        id: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Tracing {
        #[serde(flatten)]
        #[garde(dive)]
        trace: Trace,
    }

    async fn traced(Headers(h): Headers<Tracing>) -> String {
        h.trace.id
    }

    pub fn app() -> axum::Router {
        ApiRouter::new().get("/traced", traced).finish(())
    }
}

#[cfg(feature = "garde")]
#[tokio::test]
async fn flattened_headers_field_matches_mixed_case_names() {
    let request = Request::get("/traced")
        .header("X-Trace", "abc")
        .body(Body::empty())
        .unwrap();
    let reply = send(&flattened::app(), request).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, "abc");
}

#[cfg(not(autodoc_disabled))]
mod form_method {
    use super::*;
    use axum::extract::Form;
    use axum_autodoc::routing::options;

    #[derive(Deserialize, JsonSchema)]
    struct Probe {
        name: String,
    }

    async fn probe(Form(probe): Form<Probe>) -> String {
        probe.name
    }

    #[tokio::test]
    async fn form_on_options_is_documented_where_axum_reads_it() {
        let app = ApiRouter::new().route("/probe", options(probe)).finish(());
        let request = Request::builder()
            .method("OPTIONS")
            .uri("/probe")
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::from("name=body"))
            .unwrap();
        let reply = send(&app, request).await;
        assert_eq!(
            reply.status,
            StatusCode::OK,
            "axum reads the form from the OPTIONS body"
        );

        let operation = &spec(&app).await["paths"]["/probe"]["options"];
        assert!(
            operation["requestBody"]["content"]["application/x-www-form-urlencoded"].is_object(),
            "documented as {operation}"
        );
        assert!(
            operation.get("parameters").is_none(),
            "documented as {operation}"
        );
    }
}
