#![allow(clippy::unwrap_used, clippy::panic)]

#[cfg(any(feature = "garde", feature = "jwt", not(autodoc_disabled)))]
use std::future::Future;
#[cfg(any(feature = "garde", feature = "jwt", not(autodoc_disabled)))]
use std::pin::pin;
#[cfg(any(feature = "garde", feature = "jwt", not(autodoc_disabled)))]
use std::task::{Context, Poll, Waker};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[cfg(any(feature = "garde", feature = "jwt", not(autodoc_disabled)))]
fn poll_ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future was not ready on its first poll"),
    }
}

#[cfg(any(feature = "garde", feature = "jwt", not(autodoc_disabled)))]
fn blocks<R>(call: impl FnOnce() -> R) -> (u64, R) {
    let before = dhat::HeapStats::get().total_blocks;
    let output = call();
    let after = dhat::HeapStats::get().total_blocks;
    (after - before, output)
}

#[cfg(feature = "garde")]
mod extractors {
    use super::{blocks, poll_ready};
    use axum::extract::FromRequestParts;
    use axum::http::Request;
    use axum::http::request::Parts;
    use axum_autodoc::{Cookies, Headers};
    use garde::Validate;
    use schemars::JsonSchema;
    use serde::Deserialize;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Client {
        #[serde(rename = "x-request-id")]
        #[garde(length(min = 3))]
        request_id: String,
        #[serde(rename = "x-tenant")]
        #[garde(length(min = 2))]
        tenant: String,
    }

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Session {
        #[garde(length(min = 2))]
        sid: String,
        #[garde(range(min = 1))]
        theme: Option<u32>,
    }

    fn parts(header: &str, value: &str) -> Parts {
        Request::get("/")
            .header(header, value)
            .header("x-tenant", "acme")
            .body(())
            .unwrap()
            .into_parts()
            .0
    }

    pub fn headers() -> u64 {
        let mut warm = parts("x-request-id", "abc");
        drop(poll_ready(Headers::<Client>::from_request_parts(&mut warm, &())).unwrap());
        let mut parts = parts("x-request-id", "abc");
        let (count, result) =
            blocks(|| poll_ready(Headers::<Client>::from_request_parts(&mut parts, &())));
        drop(result.unwrap());
        count
    }

    pub fn cookies() -> u64 {
        let mut warm = parts("cookie", "sid=ab; theme=2");
        drop(poll_ready(Cookies::<Session>::from_request_parts(&mut warm, &())).unwrap());
        let mut parts = parts("cookie", "sid=ab; theme=2");
        let (count, result) =
            blocks(|| poll_ready(Cookies::<Session>::from_request_parts(&mut parts, &())));
        drop(result.unwrap());
        count
    }
}

#[cfg(feature = "jwt")]
mod auth {
    use super::{blocks, poll_ready};
    use axum::extract::FromRequestParts;
    use axum::http::Request;
    use axum_autodoc::{Auth, JwtKeys};
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct Claims {
        sub: String,
        exp: u64,
    }

    pub fn auth() -> u64 {
        let keys = JwtKeys::hs256(b"test-secret").unwrap();
        let token = keys
            .sign(&Claims {
                sub: "ann".into(),
                exp: 4_102_444_800,
            })
            .unwrap();
        let prepare = || {
            Request::get("/")
                .header("authorization", format!("Bearer {token}"))
                .body(())
                .unwrap()
                .into_parts()
                .0
        };
        let mut warm = prepare();
        drop(poll_ready(Auth::<Claims>::from_request_parts(&mut warm, &keys)).unwrap());
        let mut parts = prepare();
        let (count, result) =
            blocks(|| poll_ready(Auth::<Claims>::from_request_parts(&mut parts, &keys)));
        drop(result.unwrap());
        count
    }
}

#[cfg(not(autodoc_disabled))]
mod docs {
    use super::{blocks, poll_ready};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum_autodoc::ApiRouter;
    use tower::ServiceExt;

    async fn ping() -> &'static str {
        "ok"
    }

    pub fn spec_route() -> u64 {
        let app = ApiRouter::new().get("/ping", ping).finish(());
        let request = || Request::get("/openapi/json").body(Body::empty()).unwrap();
        let warm = poll_ready(app.clone().oneshot(request())).unwrap();
        assert_eq!(warm.status(), StatusCode::OK);
        let prepared = request();
        let (count, response) = blocks(|| poll_ready(app.clone().oneshot(prepared)));
        assert_eq!(response.unwrap().status(), StatusCode::OK);
        count
    }
}

#[test]
fn allocation_counts_hold() {
    let _profiler = dhat::Profiler::builder().testing().build();
    #[cfg(feature = "garde")]
    {
        assert_eq!(extractors::headers(), 7, "Headers<T> with two fields");
        assert_eq!(extractors::cookies(), 6, "Cookies<T> with two fields");
    }
    #[cfg(feature = "jwt")]
    assert_eq!(auth::auth(), 7, "Auth<Claims>");
    #[cfg(not(autodoc_disabled))]
    assert_eq!(docs::spec_route(), 13, "a request to the spec route");
}
