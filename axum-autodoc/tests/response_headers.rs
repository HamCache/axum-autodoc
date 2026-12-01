#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::http::HeaderName;
use axum::response::Redirect;
use axum::Json;
use axum_autodoc::ApiRouter;
use common::spec;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize, JsonSchema)]
struct User {
    name: String,
}

async fn moved() -> Redirect {
    Redirect::to("/elsewhere")
}

async fn login_redirect() -> Result<Json<User>, Redirect> {
    Err(Redirect::to("/login"))
}

async fn header_array() -> ([(HeaderName, &'static str); 1], Json<User>) {
    (
        [(HeaderName::from_static("x-run-time"), "1")],
        Json(User {
            name: "ann".to_string(),
        }),
    )
}

async fn operation_of(path: &str, router: ApiRouter) -> Value {
    let app = router.finish(());
    spec(&app).await["paths"][path]["get"].clone()
}

#[tokio::test]
async fn redirect_documents_location() {
    let operation = operation_of("/moved", ApiRouter::new().get("/moved", moved)).await;
    for status in ["303", "307", "308"] {
        assert_eq!(
            operation["responses"][status]["headers"]["Location"],
            json!({"required": true, "schema": {"type": "string"}}),
            "{status}"
        );
    }

    let error = operation_of("/login", ApiRouter::new().get("/login", login_redirect)).await;
    assert_eq!(
        error["responses"]["303"]["headers"]["Location"]["schema"],
        json!({"type": "string"})
    );
    assert!(error["responses"]["200"].get("headers").is_none());
}

#[tokio::test]
async fn header_arrays_stay_silent() {
    let operation = operation_of("/array", ApiRouter::new().get("/array", header_array)).await;
    assert!(operation["responses"]["200"].get("headers").is_none());
    assert_eq!(
        operation["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/User"
    );
}

#[cfg(feature = "extra")]
mod extra {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum_autodoc::{DocContext, DocOutput};
    use axum_extra::extract::cookie::{CookieJar, PrivateCookieJar, SignedCookieJar};
    use axum_extra::headers::{Age, CacheControl, ETag, RetryAfter};
    use axum_extra::response::Attachment;
    use axum_extra::TypedHeader;

    async fn etag() -> (TypedHeader<ETag>, Json<User>) {
        unreachable!()
    }

    async fn age() -> (StatusCode, TypedHeader<Age>, Json<User>) {
        unreachable!()
    }

    async fn cache_alone() -> TypedHeader<CacheControl> {
        unreachable!()
    }

    async fn jar() -> (CookieJar, Json<User>) {
        unreachable!()
    }

    async fn signed() -> (StatusCode, SignedCookieJar, Json<User>) {
        unreachable!()
    }

    async fn private() -> (PrivateCookieJar, Json<User>) {
        unreachable!()
    }

    async fn jar_redirect() -> (CookieJar, Redirect) {
        unreachable!()
    }

    async fn attachment() -> Attachment<Vec<u8>> {
        unreachable!()
    }

    #[derive(Serialize, JsonSchema)]
    struct ApiError {
        message: String,
    }

    type RetryLater = (StatusCode, (TypedHeader<RetryAfter>, Json<ApiError>));

    async fn shared_default() -> Result<(StatusCode, Json<User>), RetryLater> {
        unreachable!()
    }

    async fn user_or_retry_later() -> Result<Json<User>, RetryLater> {
        unreachable!()
    }

    async fn retry_later() -> RetryLater {
        unreachable!()
    }

    struct ShoutedRetryAfter;

    impl IntoResponse for ShoutedRetryAfter {
        fn into_response(self) -> axum::response::Response {
            StatusCode::OK.into_response()
        }
    }

    impl DocOutput for ShoutedRetryAfter {
        fn describe(cx: &mut DocContext<'_>) {
            <(TypedHeader<RetryAfter>, Json<User>) as DocOutput>::describe(cx);
            let response = cx.operation().responses.get_mut(&200).unwrap();
            let header = response.headers.remove("retry-after").unwrap();
            response.headers.insert("Retry-After".to_string(), header);
        }
    }

    async fn shouted_then_lowercase() -> Result<(StatusCode, ShoutedRetryAfter), RetryLater> {
        unreachable!()
    }

    fn schema_ref(name: &str) -> Value {
        json!({"$ref": format!("#/components/schemas/{name}")})
    }

    #[tokio::test]
    async fn typed_header_response_part_documents_its_name() {
        let operation = operation_of("/etag", ApiRouter::new().get("/etag", etag)).await;
        assert_eq!(
            operation["responses"]["200"]["headers"]["etag"],
            json!({"required": true, "schema": {"type": "string"}})
        );

        let numeric = operation_of("/age", ApiRouter::new().get("/age", age)).await;
        assert_eq!(
            numeric["responses"]["default"]["headers"]["age"]["schema"],
            json!({"type": "integer", "minimum": 0})
        );

        let alone = operation_of("/cache", ApiRouter::new().get("/cache", cache_alone)).await;
        assert!(alone["responses"]["200"]["headers"]["cache-control"].is_object());
    }

    #[tokio::test]
    async fn cookie_jar_response_part_documents_set_cookie() {
        let plain = operation_of("/jar", ApiRouter::new().get("/jar", jar)).await;
        assert_eq!(
            plain["responses"]["200"]["headers"]["Set-Cookie"],
            json!({"schema": {"type": "string"}})
        );

        let signed = operation_of("/signed", ApiRouter::new().get("/signed", signed)).await;
        assert!(signed["responses"]["default"]["headers"]["Set-Cookie"].is_object());

        let private = operation_of("/private", ApiRouter::new().get("/private", private)).await;
        assert!(private["responses"]["200"]["headers"]["Set-Cookie"].is_object());

        let redirect = operation_of(
            "/jar-redirect",
            ApiRouter::new().get("/jar-redirect", jar_redirect),
        )
        .await;
        assert!(redirect["responses"]["303"]["headers"]["Set-Cookie"].is_object());
        assert!(redirect["responses"]["303"]["headers"]["Location"].is_object());
    }

    #[tokio::test]
    async fn attachment_documents_content_disposition() {
        let operation = operation_of(
            "/attachment",
            ApiRouter::new().get("/attachment", attachment),
        )
        .await;
        assert_eq!(
            operation["responses"]["200"]["headers"]["Content-Disposition"],
            json!({"required": true, "schema": {"type": "string"}})
        );
    }

    #[tokio::test]
    async fn merges_both_sides_of_a_result_on_default() {
        let operation =
            operation_of("/shared", ApiRouter::new().get("/shared", shared_default)).await;

        let default = &operation["responses"]["default"];
        assert_eq!(
            default["content"]["application/json"]["schema"],
            json!({"oneOf": [schema_ref("User"), schema_ref("ApiError")]})
        );
        assert_eq!(
            default["headers"]["retry-after"],
            json!({"schema": {"type": "string"}})
        );
    }

    #[tokio::test]
    async fn repeated_status_lists_a_header_once_ignoring_case() {
        let operation = operation_of(
            "/retry",
            ApiRouter::new().get("/retry", shouted_then_lowercase),
        )
        .await;

        let default = &operation["responses"]["default"];
        assert_eq!(
            default["content"]["application/json"]["schema"]["oneOf"],
            json!([schema_ref("User"), schema_ref("ApiError")])
        );
        assert_eq!(
            default["headers"],
            json!({"Retry-After": {"required": true, "schema": {"type": "string"}}})
        );
    }

    #[tokio::test]
    async fn empty_placeholder_keeps_required_headers() {
        let with_placeholder =
            operation_of("/user", ApiRouter::new().get("/user", user_or_retry_later)).await;
        let without_placeholder =
            operation_of("/retry", ApiRouter::new().get("/retry", retry_later)).await;

        let default = &with_placeholder["responses"]["default"];
        assert_eq!(
            default["headers"]["retry-after"],
            json!({"required": true, "schema": {"type": "string"}})
        );
        assert_eq!(*default, without_placeholder["responses"]["default"]);
    }
}

#[cfg(feature = "sse")]
mod sse {
    use super::*;
    use axum_autodoc::EventStream;

    pub async fn ticks() -> EventStream<String> {
        EventStream::new(futures_util::stream::empty())
    }

    #[tokio::test]
    async fn event_stream_documents_cache_control() {
        let operation = operation_of("/ticks", ApiRouter::new().get("/ticks", ticks)).await;
        assert_eq!(
            operation["responses"]["200"]["headers"]["Cache-Control"],
            json!({"required": true, "schema": {"type": "string"}})
        );
    }
}

#[cfg(all(feature = "extra", feature = "sse"))]
mod same_header_two_sources {
    use super::*;
    use axum_autodoc::EventStream;
    use axum_extra::headers::CacheControl;
    use axum_extra::TypedHeader;

    async fn cached_stream() -> (TypedHeader<CacheControl>, EventStream<String>) {
        unreachable!()
    }

    fn header_names(operation: &Value, status: &str) -> Vec<String> {
        operation["responses"][status]["headers"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }

    #[tokio::test]
    async fn typed_and_built_in_cache_control_list_once() {
        let operation =
            operation_of("/cached", ApiRouter::new().get("/cached", cached_stream)).await;

        let names = header_names(&operation, "200");
        let cache_control = names
            .iter()
            .filter(|name| name.eq_ignore_ascii_case("cache-control"))
            .count();
        assert_eq!(cache_control, 1, "{names:?}");
    }

    #[tokio::test]
    async fn detail_header_and_built_in_differ_only_in_case_list_once() {
        let operation = operation_of(
            "/ticks",
            ApiRouter::new().get("/ticks", sse::ticks).detail(
                &axum_autodoc::Detail::new().response_header::<String>(
                    200,
                    "cache-control",
                    "stream caching",
                ),
            ),
        )
        .await;

        let names = header_names(&operation, "200");
        assert_eq!(names.len(), 1, "{names:?}");
        assert_eq!(
            operation["responses"]["200"]["headers"][&names[0]]["description"],
            "stream caching"
        );
        assert_eq!(
            operation["responses"]["200"]["headers"][&names[0]]["required"],
            true
        );
    }

    async fn either_cached(
    ) -> axum_extra::either::Either<(TypedHeader<CacheControl>, Json<u8>), EventStream<String>>
    {
        unreachable!()
    }

    #[tokio::test]
    async fn either_sides_with_case_differing_header_list_it_once_required() {
        let operation = operation_of("/e", ApiRouter::new().get("/e", either_cached)).await;

        let names = header_names(&operation, "200");
        assert_eq!(names.len(), 1, "{names:?}");
        assert_eq!(
            operation["responses"]["200"]["headers"][&names[0]]["required"],
            true
        );
    }
}

#[cfg(feature = "macros")]
mod macro_and_detail {
    use super::*;
    use axum_autodoc::{api, Detail};

    #[api(response(200, "ok", header("X-Trace", String)))]
    async fn traced() -> Json<User> {
        Json(User {
            name: "ann".to_string(),
        })
    }

    #[tokio::test]
    async fn macro_header_and_detail_header_differing_in_case_list_once() {
        let operation = operation_of(
            "/traced",
            ApiRouter::new()
                .get("/traced", traced)
                .detail(&Detail::new().response_header::<String>(200, "x-trace", "trace id")),
        )
        .await;

        let headers = operation["responses"]["200"]["headers"]
            .as_object()
            .unwrap();
        let names: Vec<_> = headers.keys().collect();
        assert_eq!(names.len(), 1, "{names:?}");
    }
}
