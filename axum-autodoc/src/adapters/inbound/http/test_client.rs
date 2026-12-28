#![allow(clippy::panic)]

#[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
use super::body_check::{Answer, DocumentedBody, assert_matches};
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

#[derive(Debug)]
pub(crate) struct TestRoute {
    method: String,
    segments: Vec<String>,
    statuses: Vec<u16>,
    #[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
    bodies: Vec<DocumentedBody>,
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
            #[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
            bodies: Vec::new(),
        }
    }

    #[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
    pub(crate) fn with_bodies(mut self, bodies: Vec<DocumentedBody>) -> Self {
        self.bodies = bodies;
        self
    }

    fn allows(&self, status: u16) -> bool {
        self.statuses.is_empty()
            || self
                .statuses
                .iter()
                .any(|documented| *documented == 0 || *documented == status)
    }

    fn assert_status(&self, method: &Method, path: &str, status: StatusCode) {
        assert!(
            self.allows(status.as_u16()),
            "undocumented response status {} for {} {}: documented statuses are {:?} and the operation has no default response",
            status.as_u16(),
            method,
            path,
            self.statuses,
        );
    }

    #[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
    fn assert_body(&self, method: &Method, path: &str, answer: &TestResponse) {
        let answer = Answer {
            method,
            path,
            status: answer.status,
            content_type: answer.header("content-type"),
            content_encoding: answer.header("content-encoding"),
            body: &answer.body,
        };
        assert_matches(&self.bodies, &self.statuses, &answer);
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

/// The test client from [`ApiRouter::test_client`](crate::ApiRouter::test_client): calls the
/// routes in memory, without a server, and panics when a route answers with a status its
/// operation does not document.
///
/// The status of a route that is not in the document, such as a hidden one, of an operation with
/// no responses and of one with a `default` response is not checked. `check_bodies`, with the
/// `check-bodies` feature, checks each JSON body against its schema too.
/// [`unchecked`](Self::unchecked) turns every check off.
///
/// ```
/// use axum::Json;
/// use axum::http::StatusCode;
/// use axum_autodoc::ApiRouter;
///
/// async fn health() -> Json<&'static str> {
///     Json("ok")
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let client = ApiRouter::new().get("/health", health).test_client(());
///
/// let response = client.get("/health").send().await;
/// assert_eq!(response.status(), StatusCode::OK);
/// assert_eq!(response.json::<String>(), "ok");
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct TestClient {
    router: Router,
    routes: Arc<[TestRoute]>,
    checked: bool,
    #[cfg(feature = "check-bodies")]
    #[cfg_attr(autodoc_disabled, allow(dead_code))]
    checks_bodies: bool,
}

impl TestClient {
    pub(crate) fn new(app: Router, routes: Vec<TestRoute>) -> Self {
        Self {
            router: app.layer(axum::middleware::from_fn(record_matched)),
            routes: routes.into(),
            checked: true,
            #[cfg(feature = "check-bodies")]
            checks_bodies: false,
        }
    }

    /// Also checks each JSON response body against the schema documented for its status, and
    /// panics when it does not match. Needs the `check-bodies` feature.
    ///
    /// A body is checked when its `content-type` is `application/json` or ends in `+json` and the
    /// operation documents that type for the status, or for the `default` response when the status
    /// has no entry. Other bodies, and the empty body of a `HEAD`, `204`, `205` or `304` answer,
    /// are not checked. [`unchecked`](Self::unchecked) turns this check off too. The disabled
    /// build has no schemas, so it checks nothing.
    ///
    /// ```
    /// use axum::Json;
    /// use axum::http::StatusCode;
    /// use axum_autodoc::ApiRouter;
    /// use schemars::JsonSchema;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize, JsonSchema)]
    /// struct User {
    ///     name: String,
    /// }
    ///
    /// async fn find_user() -> Json<User> {
    ///     Json(User { name: "Ann".to_string() })
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let client = ApiRouter::new().get("/user", find_user).test_client(()).check_bodies();
    ///
    /// let response = client.get("/user").send().await;
    /// assert_eq!(response.status(), StatusCode::OK);
    /// # }
    /// ```
    #[cfg(feature = "check-bodies")]
    #[must_use]
    pub fn check_bodies(mut self) -> Self {
        self.checks_bodies = true;
        self
    }

    /// Turns off every check against the document, whichever of the client's methods you call
    /// first.
    ///
    /// ```
    /// use axum::http::StatusCode;
    /// use axum::response::{IntoResponse, Response};
    /// use axum_autodoc::{ApiRouter, Documented};
    ///
    /// async fn stale() -> Documented<Response, String> {
    ///     Documented::new((StatusCode::SERVICE_UNAVAILABLE, "stale").into_response())
    /// }
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// let client = ApiRouter::new().get("/stale", stale).test_client(()).unchecked();
    ///
    /// let response = client.get("/stale").send().await;
    /// assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    /// # }
    /// ```
    #[must_use]
    pub fn unchecked(mut self) -> Self {
        self.checked = false;
        self
    }

    /// Starts a request with `method` to `path`, which may hold a query string.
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

    /// Starts a `GET` request to `path`.
    pub fn get(&self, path: &str) -> TestRequest {
        self.request(Method::GET, path)
    }

    /// Starts a `POST` request to `path`.
    pub fn post(&self, path: &str) -> TestRequest {
        self.request(Method::POST, path)
    }

    /// Starts a `PUT` request to `path`.
    pub fn put(&self, path: &str) -> TestRequest {
        self.request(Method::PUT, path)
    }

    /// Starts a `PATCH` request to `path`.
    pub fn patch(&self, path: &str) -> TestRequest {
        self.request(Method::PATCH, path)
    }

    /// Starts a `DELETE` request to `path`.
    pub fn delete(&self, path: &str) -> TestRequest {
        self.request(Method::DELETE, path)
    }

    /// Starts a `HEAD` request to `path`.
    pub fn head(&self, path: &str) -> TestRequest {
        self.request(Method::HEAD, path)
    }

    /// Starts an `OPTIONS` request to `path`.
    pub fn options(&self, path: &str) -> TestRequest {
        self.request(Method::OPTIONS, path)
    }

    fn documented_route(
        &self,
        method: &Method,
        matched: Option<&MatchedPath>,
    ) -> Option<&TestRoute> {
        if !self.checked {
            return None;
        }
        let matched = matched?;
        let segments = normalised(matched.as_str());
        let name = method.as_str().to_ascii_lowercase();
        [Some(name.as_str()), (name == "head").then_some("get")]
            .into_iter()
            .flatten()
            .find_map(|candidate| {
                self.routes
                    .iter()
                    .find(|route| route.method == candidate && route.segments == segments)
            })
    }
}

/// A request being built by a [`TestClient`]; [`send`](Self::send) runs it.
///
/// ```
/// use axum::Json;
/// use axum::extract::Query;
/// use axum::http::HeaderMap;
/// use axum_autodoc::ApiRouter;
/// use schemars::JsonSchema;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Serialize, Deserialize, JsonSchema)]
/// struct Note {
///     text: String,
/// }
///
/// #[derive(Serialize, Deserialize, JsonSchema)]
/// struct Draft {
///     draft: bool,
/// }
///
/// async fn save(
///     headers: HeaderMap,
///     Query(draft): Query<Draft>,
///     Json(note): Json<Note>,
/// ) -> String {
///     format!(
///         "{} draft={} {} {}",
///         note.text, draft.draft, headers["authorization"].to_str().unwrap(),
///         headers["x-request-id"].to_str().unwrap(),
///     )
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let client = ApiRouter::new().post("/notes", save).test_client(());
///
/// let response = client
///     .post("/notes")
///     .query(&Draft { draft: true })
///     .bearer("token")
///     .header("x-request-id", "r1")
///     .json(&Note { text: "hello".to_string() })
///     .send()
///     .await;
/// assert_eq!(response.text(), "hello draft=true Bearer token r1");
/// # }
/// ```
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
    /// Sets the body to `value` as JSON, with `content-type: application/json`.
    ///
    /// # Panics
    ///
    /// Panics when `value` cannot be serialized.
    #[must_use]
    pub fn json<T: Serialize>(mut self, value: &T) -> Self {
        let bytes = serde_json::to_vec(value)
            .unwrap_or_else(|error| panic!("test client: cannot serialize JSON body: {error}"));
        self.body = Bytes::from(bytes);
        self.content_type = Some("application/json");
        self
    }

    /// Sets the body to `value` urlencoded, with `content-type: application/x-www-form-urlencoded`.
    ///
    /// # Panics
    ///
    /// Panics when `value` does not serialize to a flat struct or map.
    #[must_use]
    pub fn form<T: Serialize>(mut self, value: &T) -> Self {
        self.body = Bytes::from(encode_pairs(value));
        self.content_type = Some("application/x-www-form-urlencoded");
        self
    }

    /// Sets the body to `text`, with `content-type: text/plain; charset=utf-8`.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body = Bytes::from(text.into());
        self.content_type = Some("text/plain; charset=utf-8");
        self
    }

    /// Sets the body to `bytes`, with `content-type: application/octet-stream`.
    #[must_use]
    pub fn bytes(mut self, bytes: impl Into<Bytes>) -> Self {
        self.body = bytes.into();
        self.content_type = Some("application/octet-stream");
        self
    }

    /// Adds a request header; a `content-type` set here wins over the one a body setter chose.
    ///
    /// # Panics
    ///
    /// Panics when `name` or `value` is not a valid header name or value.
    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        let name = HeaderName::from_bytes(name.as_bytes())
            .unwrap_or_else(|error| panic!("test client: invalid header name {name:?}: {error}"));
        let value = HeaderValue::from_str(value)
            .unwrap_or_else(|error| panic!("test client: invalid header value {value:?}: {error}"));
        self.headers.append(name, value);
        self
    }

    /// Sets `Authorization: Bearer {token}`.
    ///
    /// # Panics
    ///
    /// Panics when `token` is not a valid header value.
    #[must_use]
    pub fn bearer(mut self, token: &str) -> Self {
        let value = HeaderValue::from_str(&format!("Bearer {token}"))
            .unwrap_or_else(|error| panic!("test client: invalid bearer token: {error}"));
        self.headers.insert(AUTHORIZATION, value);
        self
    }

    /// Appends `value` urlencoded to the query string.
    ///
    /// # Panics
    ///
    /// Panics when `value` does not serialize to a flat struct or map.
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

    /// Sends the request and reads the whole response.
    ///
    /// # Panics
    ///
    /// Panics when the route answers with a status its operation does not document, or, after
    /// `check_bodies`, with a JSON body its schema does not describe. An unchecked client does not
    /// panic for either.
    pub async fn send(self) -> TestResponse {
        let mut builder = Request::builder()
            .method(self.method.clone())
            .uri(&self.uri);
        if let Some(headers) = builder.headers_mut() {
            *headers = self.headers.clone();
            if let Some(content_type) = self.content_type
                && !headers.contains_key(CONTENT_TYPE)
            {
                headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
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
        let answer = TestResponse {
            status: parts.status,
            headers: parts.headers,
            body: bytes,
        };
        let matched = parts.extensions.get::<MatchedPath>();
        if let Some(route) = self.client.documented_route(&self.method, matched) {
            let path = self.uri.split(['?', '#']).next().unwrap_or(&self.uri);
            route.assert_status(&self.method, path, answer.status);
            #[cfg(all(feature = "check-bodies", not(autodoc_disabled)))]
            if self.client.checks_bodies {
                route.assert_body(&self.method, path, &answer);
            }
        }
        answer
    }
}

/// The response to a [`TestRequest`], with its body read.
///
/// ```
/// use axum::Json;
/// use axum::http::StatusCode;
/// use axum::http::header::CONTENT_TYPE;
/// use axum_autodoc::ApiRouter;
///
/// async fn names() -> Json<Vec<String>> {
///     Json(vec!["Ann".to_string()])
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let client = ApiRouter::new().get("/names", names).test_client(());
///
/// let response = client.get("/names").send().await;
/// assert_eq!(response.status(), StatusCode::OK);
/// assert_eq!(response.header("content-type"), Some("application/json"));
/// assert!(response.headers().contains_key(CONTENT_TYPE));
/// assert_eq!(response.json::<Vec<String>>(), ["Ann"]);
/// assert_eq!(response.text(), r#"["Ann"]"#);
/// # }
/// ```
#[derive(Debug)]
pub struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl TestResponse {
    /// The response status.
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// The response headers.
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// The value of the header `name`, when it is present and visible ASCII.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// The body as text, with invalid UTF-8 replaced.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// The body as bytes.
    pub fn bytes(&self) -> Bytes {
        self.body.clone()
    }

    /// The body decoded as JSON into `T`.
    ///
    /// # Panics
    ///
    /// Panics when the body is not JSON of type `T`.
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
