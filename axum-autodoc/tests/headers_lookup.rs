#![cfg(feature = "garde")]
#![allow(clippy::unwrap_used)]

use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum_autodoc::Headers;
use garde::Validate;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, Validate, JsonSchema)]
struct Clash {
    #[serde(rename = "X-Id", default)]
    #[garde(skip)]
    upper: Option<String>,
    #[serde(rename = "x-id", default)]
    #[garde(skip)]
    lower: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Mixed {
    #[serde(rename = "X-Request-Id")]
    #[garde(length(min = 1))]
    request_id: String,
    #[serde(rename = "x-Tenant")]
    #[garde(length(min = 1))]
    tenant: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Flat {
    #[serde(rename = "x-tenant")]
    #[garde(length(min = 1))]
    tenant: String,
    #[serde(flatten)]
    #[garde(skip)]
    rest: std::collections::HashMap<String, String>,
}

fn parts(headers: &[(&str, &[u8])]) -> Parts {
    let mut builder = axum::http::Request::get("/");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    builder.body(()).unwrap().into_parts().0
}

async fn extract<T>(headers: &[(&str, &[u8])]) -> Result<T, (StatusCode, String)>
where
    T: serde::de::DeserializeOwned + Validate + JsonSchema + Send + 'static,
    T::Context: Default,
{
    let mut parts = parts(headers);
    match Headers::<T>::from_request_parts(&mut parts, &()).await {
        Ok(Headers(value)) => Ok(value),
        Err(rejection) => {
            let response = axum::response::IntoResponse::into_response(rejection);
            let status = response.status();
            let body = http_body_util::BodyExt::collect(response.into_body())
                .await
                .unwrap()
                .to_bytes();
            Err((status, String::from_utf8(body.to_vec()).unwrap()))
        }
    }
}

#[tokio::test]
async fn field_names_match_header_names_without_regard_to_case() {
    let found = extract::<Mixed>(&[("x-request-id", b"r1"), ("x-tenant", b"acme")])
        .await
        .unwrap();

    assert_eq!(found.request_id, "r1");
    assert_eq!(found.tenant, "acme");
}

#[tokio::test]
async fn the_last_declared_field_wins_when_two_names_differ_only_in_case() {
    let found = extract::<Clash>(&[("x-id", b"abc")]).await.unwrap();

    assert_eq!(found.upper, None);
    assert_eq!(found.lower.as_deref(), Some("abc"));
}

#[tokio::test]
async fn a_flattened_map_keeps_the_header_names_and_matches_declared_ones() {
    let found = extract::<Flat>(&[("x-tenant", b"acme"), ("x-other", b"o")])
        .await
        .unwrap();

    assert_eq!(found.tenant, "acme");
    assert_eq!(found.rest.get("x-other").map(String::as_str), Some("o"));
}

#[tokio::test]
async fn a_declared_header_that_is_not_utf8_is_rejected_with_its_name() {
    let (status, body) = extract::<Mixed>(&[("x-request-id", b"\xff\xfe"), ("x-tenant", b"acme")])
        .await
        .err()
        .unwrap();

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body.contains("Header x-request-id is not valid UTF-8"),
        "{body}"
    );
}

#[tokio::test]
async fn an_undeclared_header_that_is_not_utf8_is_ignored() {
    let found = extract::<Mixed>(&[
        ("x-request-id", b"r1"),
        ("x-tenant", b"acme"),
        ("x-other", b"\xff"),
    ])
    .await
    .unwrap();

    assert_eq!(found.request_id, "r1");
}

#[cfg(feature = "multipart")]
mod upload_content_type {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum_autodoc::{ApiRouter, Upload};
    use garde::Validate;
    use schemars::JsonSchema;
    use serde::Deserialize;
    use tower::ServiceExt;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Note {
        #[garde(length(min = 1))]
        text: String,
    }

    async fn note(Upload(form): Upload<Note>) -> String {
        form.text
    }

    async fn post(content_type: &str) -> StatusCode {
        let app: axum::Router = ApiRouter::new().post("/note", note).finish(());
        let body = "--B\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nhi\r\n--B--\r\n";
        let request = Request::post("/note")
            .header("content-type", content_type)
            .body(Body::from(body))
            .unwrap();
        app.oneshot(request).await.unwrap().status()
    }

    #[tokio::test]
    async fn the_content_type_is_matched_without_regard_to_case() {
        assert_eq!(
            post("Multipart/Form-Data; boundary=B").await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn a_content_type_shorter_than_the_prefix_is_unsupported() {
        assert_eq!(
            post("multipart/form-dat").await,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            post("application/json").await,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }
}
