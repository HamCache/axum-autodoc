#![allow(clippy::panic)]

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::MatchedPath;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use http_body_util::BodyExt;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt::Write as _;
use std::sync::Arc;
use tower::ServiceExt;

#[derive(Debug, Clone)]
pub(crate) struct TestRoute {
    method: String,
    segments: Vec<String>,
    statuses: Vec<u16>,
}

impl TestRoute {
    #[cfg_attr(autodoc_disabled, allow(dead_code))]
    pub(crate) fn new(
        method: &str,
        template: &str,
        statuses: impl IntoIterator<Item = u16>,
    ) -> Self {
        Self {
            method: method.to_ascii_lowercase(),
            segments: normalised(template),
            statuses: statuses.into_iter().collect(),
        }
    }

    fn allows(&self, status: u16) -> bool {
        self.statuses.is_empty()
            || self
                .statuses
                .iter()
                .any(|documented| *documented == 0 || *documented == status)
    }
}

fn split(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|segment| !segment.is_empty())
}

fn normalised(path: &str) -> Vec<String> {
    split(path)
        .map(|segment| match segment.strip_prefix("{*") {
            Some(rest) => format!("{{{rest}"),
            None => segment.to_string(),
        })
        .collect()
}

async fn record_matched(request: axum::extract::Request, next: Next) -> Response {
    let matched = request.extensions().get::<MatchedPath>().cloned();
    let mut response = next.run(request).await;
    if let Some(matched) = matched {
        response.extensions_mut().insert(matched);
    }
    response
}

#[derive(Debug, Clone)]
pub struct TestClient {
    router: Router,
    routes: Arc<[TestRoute]>,
    checked: bool,
}

impl TestClient {
    pub(crate) fn new(app: Router, routes: Vec<TestRoute>) -> Self {
        Self {
            router: app.layer(axum::middleware::from_fn(record_matched)),
            routes: routes.into(),
            checked: true,
        }
    }

    #[must_use]
    pub fn unchecked(mut self) -> Self {
        self.checked = false;
        self
    }

    pub fn request(&self, method: Method, path: &str) -> TestRequest {
        TestRequest {
            client: self.clone(),
            method,
            uri: path.to_string(),
            headers: HeaderMap::new(),
            body: Bytes::new(),
            content_type: None,
        }
    }

    pub fn get(&self, path: &str) -> TestRequest {
        self.request(Method::GET, path)
    }

    pub fn post(&self, path: &str) -> TestRequest {
        self.request(Method::POST, path)
    }

    pub fn put(&self, path: &str) -> TestRequest {
        self.request(Method::PUT, path)
    }

    pub fn patch(&self, path: &str) -> TestRequest {
        self.request(Method::PATCH, path)
    }

    pub fn delete(&self, path: &str) -> TestRequest {
        self.request(Method::DELETE, path)
    }

    pub fn head(&self, path: &str) -> TestRequest {
        self.request(Method::HEAD, path)
    }

    pub fn options(&self, path: &str) -> TestRequest {
        self.request(Method::OPTIONS, path)
    }

    fn assert_documented(
        &self,
        method: &Method,
        matched: Option<&MatchedPath>,
        uri: &str,
        status: StatusCode,
    ) {
        if !self.checked {
            return;
        }
        let path = uri.split(['?', '#']).next().unwrap_or(uri);
        let Some(matched) = matched else {
            return;
        };
        let segments = normalised(matched.as_str());
        let name = method.as_str().to_ascii_lowercase();
        let found = [Some(name.as_str()), (name == "head").then_some("get")]
            .into_iter()
            .flatten()
            .find_map(|candidate| {
                self.routes
                    .iter()
                    .find(|route| route.method == candidate && route.segments == segments)
            });
        if let Some(route) = found {
            assert!(
                route.allows(status.as_u16()),
                "undocumented response status {} for {} {}: documented statuses are {:?} and the operation has no default response",
                status.as_u16(),
                method,
                path,
                route.statuses,
            );
        }
    }
}

#[derive(Debug)]
pub struct TestRequest {
    client: TestClient,
    method: Method,
    uri: String,
    headers: HeaderMap,
    body: Bytes,
    content_type: Option<&'static str>,
}

impl TestRequest {
    #[must_use]
    pub fn json<T: Serialize>(mut self, value: &T) -> Self {
        let bytes = serde_json::to_vec(value)
            .unwrap_or_else(|error| panic!("test client: cannot serialize JSON body: {error}"));
        self.body = Bytes::from(bytes);
        self.content_type = Some("application/json");
        self
    }

    #[must_use]
    pub fn form<T: Serialize>(mut self, value: &T) -> Self {
        self.body = Bytes::from(encode_pairs(value));
        self.content_type = Some("application/x-www-form-urlencoded");
        self
    }

    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body = Bytes::from(text.into());
        self.content_type = Some("text/plain; charset=utf-8");
        self
    }

    #[must_use]
    pub fn bytes(mut self, bytes: impl Into<Bytes>) -> Self {
        self.body = bytes.into();
        self.content_type = Some("application/octet-stream");
        self
    }

    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        let name = HeaderName::from_bytes(name.as_bytes())
            .unwrap_or_else(|error| panic!("test client: invalid header name {name:?}: {error}"));
        let value = HeaderValue::from_str(value)
            .unwrap_or_else(|error| panic!("test client: invalid header value {value:?}: {error}"));
        self.headers.append(name, value);
        self
    }

    #[must_use]
    pub fn bearer(mut self, token: &str) -> Self {
        let value = HeaderValue::from_str(&format!("Bearer {token}"))
            .unwrap_or_else(|error| panic!("test client: invalid bearer token: {error}"));
        self.headers.insert(AUTHORIZATION, value);
        self
    }

    #[must_use]
    pub fn query<T: Serialize>(mut self, value: &T) -> Self {
        let encoded = encode_pairs(value);
        if !encoded.is_empty() {
            self.uri
                .push(if self.uri.contains('?') { '&' } else { '?' });
            self.uri.push_str(&encoded);
        }
        self
    }

    pub async fn send(self) -> TestResponse {
        let mut builder = Request::builder()
            .method(self.method.clone())
            .uri(&self.uri);
        if let Some(headers) = builder.headers_mut() {
            *headers = self.headers.clone();
            if let Some(content_type) = self.content_type {
                if !headers.contains_key(CONTENT_TYPE) {
                    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
                }
            }
        }
        let request = builder
            .body(Body::from(self.body))
            .unwrap_or_else(|error| panic!("test client: invalid request {}: {error}", self.uri));
        let response = match self.client.router.clone().oneshot(request).await {
            Ok(response) => response,
            Err(never) => match never {},
        };
        let (parts, body) = response.into_parts();
        let bytes = body
            .collect()
            .await
            .unwrap_or_else(|error| panic!("test client: cannot read response body: {error}"))
            .to_bytes();
        self.client.assert_documented(
            &self.method,
            parts.extensions.get::<MatchedPath>(),
            &self.uri,
            parts.status,
        );
        TestResponse {
            status: parts.status,
            headers: parts.headers,
            body: bytes,
        }
    }
}

#[derive(Debug)]
pub struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl TestResponse {
    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn bytes(&self) -> Bytes {
        self.body.clone()
    }

    pub fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.body).unwrap_or_else(|error| {
            panic!(
                "test client: response body is not the expected JSON ({error}): {}",
                self.text()
            )
        })
    }
}

fn encode_pairs<T: Serialize>(value: &T) -> String {
    let json = serde_json::to_value(value)
        .unwrap_or_else(|error| panic!("test client: cannot serialize pairs: {error}"));
    let Value::Object(map) = json else {
        panic!("test client: form and query values must serialize to a struct or map");
    };
    let mut out = String::new();
    for (key, value) in &map {
        let items = match value {
            Value::Array(items) => items.iter().collect(),
            other => vec![other],
        };
        for item in items {
            let text = match item {
                Value::Null => continue,
                Value::String(text) => text.clone(),
                Value::Bool(_) | Value::Number(_) => item.to_string(),
                Value::Array(_) | Value::Object(_) => {
                    panic!("test client: field {key:?} is nested and cannot be urlencoded")
                }
            };
            if !out.is_empty() {
                out.push('&');
            }
            percent(&mut out, key);
            out.push('=');
            percent(&mut out, &text);
        }
    }
    out
}

fn percent(out: &mut String, text: &str) {
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
}
