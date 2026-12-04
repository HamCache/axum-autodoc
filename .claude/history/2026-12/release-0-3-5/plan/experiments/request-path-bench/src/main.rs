//! Per-request cost of axum-autodoc vs plain axum 0.8.
//! Run: cargo run --release -- [rounds] [scale]
#![allow(clippy::all)]

use axum::Router;
use axum::body::Body as AxBody;
use axum::extract::{FromRequestParts, Multipart, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum_autodoc::{ApiRouter, Auth, Body, File, Headers, JwtKeys, Params, Query, Upload};
use bytes::Bytes;
use garde::Validate;
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use tower::ServiceExt;

// ---------- counting allocator ----------
struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(n as u64, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}
#[global_allocator]
static A: Counting = Counting;

// ---------- types ----------
#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[garde(length(min = 1, max = 50))]
    name: String,
    #[garde(length(min = 3, max = 254))]
    email: String,
}
#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[garde(range(max = 100))]
    limit: u32,
    #[garde(length(min = 1))]
    q: String,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Id {
    #[garde(range(min = 1))]
    id: u32,
}
#[derive(Serialize, Deserialize, Clone)]
struct Claims {
    sub: String,
    exp: u64,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Hdrs {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 1))]
    request_id: String,
    #[serde(rename = "x-tenant")]
    #[garde(length(min = 1))]
    tenant: String,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Form {
    #[garde(length(min = 1))]
    title: String,
    #[garde(skip)]
    file: File,
}

// ---------- autodoc handlers ----------
async fn ad_create(Body(u): Body<NewUser>) -> axum::Json<User> {
    axum::Json(User { id: 1, name: u.name })
}
async fn ad_search(Params(id): Params<Id>, Query(s): Query<Search>) -> axum::Json<User> {
    axum::Json(User { id: id.id + s.limit, name: s.q })
}
async fn ad_me(Auth(c): Auth<Claims>) -> String {
    c.sub
}
async fn ad_headers(Headers(h): Headers<Hdrs>) -> String {
    h.tenant + &h.request_id
}
async fn ad_upload(Upload(f): Upload<Form>) -> String {
    format!("{}:{}", f.title, f.file.bytes.len())
}

// ---------- plain handlers ----------
fn check<T: Validate>(v: T) -> Result<T, StatusCode>
where
    T::Context: Default,
{
    v.validate().map(|()| v).map_err(|_| StatusCode::BAD_REQUEST)
}
async fn pl_create(axum::Json(u): axum::Json<NewUser>) -> Result<axum::Json<User>, StatusCode> {
    let u = check(u)?;
    Ok(axum::Json(User { id: 1, name: u.name }))
}
async fn pl_search(
    axum::extract::Path(id): axum::extract::Path<Id>,
    axum::extract::Query(s): axum::extract::Query<Search>,
) -> Result<axum::Json<User>, StatusCode> {
    let id = check(id)?;
    let s = check(s)?;
    Ok(axum::Json(User { id: id.id + s.limit, name: s.q }))
}
struct PlainKeys {
    decoding: DecodingKey,
    validation: Validation,
}
struct PlainAuth(Claims);
impl FromRequestParts<Arc<PlainKeys>> for PlainAuth {
    type Rejection = StatusCode;
    async fn from_request_parts(p: &mut Parts, k: &Arc<PlainKeys>) -> Result<Self, StatusCode> {
        let token = p
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(StatusCode::UNAUTHORIZED)?;
        jsonwebtoken::decode::<Claims>(token.trim(), &k.decoding, &k.validation)
            .map(|d| PlainAuth(d.claims))
            .map_err(|_| StatusCode::UNAUTHORIZED)
    }
}
async fn pl_me(PlainAuth(c): PlainAuth, State(_): State<Arc<PlainKeys>>) -> String {
    c.sub
}
async fn pl_headers(h: HeaderMap) -> Result<String, StatusCode> {
    let get = |n: &str| {
        h.get(n)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
            .ok_or(StatusCode::BAD_REQUEST)
    };
    let v = check(Hdrs { request_id: get("x-request-id")?, tenant: get("x-tenant")? })?;
    Ok(v.tenant + &v.request_id)
}
async fn pl_upload(mut m: Multipart) -> Result<String, StatusCode> {
    let (mut title, mut len) = (String::new(), 0);
    while let Some(f) = m.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        match f.name() {
            Some("title") => title = f.text().await.map_err(|_| StatusCode::BAD_REQUEST)?,
            Some("file") => len = f.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?.len(),
            _ => {}
        }
    }
    Ok(format!("{title}:{len}"))
}

// ---------- requests ----------
const JSON_BODY: &str = r#"{"name":"ann","email":"ann@example.com"}"#;
fn req_json() -> Request<AxBody> {
    Request::post("/users")
        .header(header::CONTENT_TYPE, "application/json")
        .body(AxBody::from(JSON_BODY))
        .unwrap()
}
fn req_search() -> Request<AxBody> {
    Request::get("/users/7?limit=10&q=ann").body(AxBody::empty()).unwrap()
}
fn req_me(token: &str) -> Request<AxBody> {
    Request::get("/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(AxBody::empty())
        .unwrap()
}
fn req_headers() -> Request<AxBody> {
    Request::get("/h")
        .header("x-request-id", "abc-123")
        .header("x-tenant", "acme")
        .header("user-agent", "bench/1.0")
        .header("accept", "*/*")
        .header("accept-encoding", "gzip, br")
        .header("host", "localhost")
        .body(AxBody::empty())
        .unwrap()
}
const BOUNDARY: &str = "XBOUNDARYX";
fn upload_body(size: usize) -> Bytes {
    let mut b = Vec::with_capacity(size + 512);
    b.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\nhello\r\n--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.bin\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    b.extend(std::iter::repeat_n(b'x', size));
    b.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    Bytes::from(b)
}
fn req_upload(body: &Bytes) -> Request<AxBody> {
    Request::post("/upload")
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={BOUNDARY}"))
        .body(AxBody::from(body.clone()))
        .unwrap()
}
fn req_get(path: &str) -> Request<AxBody> {
    Request::get(path).body(AxBody::empty()).unwrap()
}
fn req_head(path: &str) -> Request<AxBody> {
    Request::head(path).body(AxBody::empty()).unwrap()
}

// ---------- harness ----------
async fn drive(router: &Router, req: Request<AxBody>) -> usize {
    let resp = router.clone().oneshot(req).await.unwrap();
    assert!(resp.status().is_success(), "status {}", resp.status());
    resp.into_body().collect().await.unwrap().to_bytes().len()
}

struct Sample {
    ns: f64,
    allocs: f64,
    bytes: f64,
}
async fn measure(router: &Router, iters: u32, mk: &dyn Fn() -> Request<AxBody>) -> Sample {
    for _ in 0..(iters / 10).max(10) {
        black_box(drive(router, mk()).await);
    }
    let (a0, b0) = (ALLOCS.load(Relaxed), BYTES.load(Relaxed));
    let t = Instant::now();
    for _ in 0..iters {
        black_box(drive(router, mk()).await);
    }
    let el = t.elapsed();
    let (a1, b1) = (ALLOCS.load(Relaxed), BYTES.load(Relaxed));
    Sample {
        ns: el.as_nanos() as f64 / iters as f64,
        allocs: (a1 - a0) as f64 / iters as f64,
        bytes: (b1 - b0) as f64 / iters as f64,
    }
}
async fn baseline(iters: u32, mk: &dyn Fn() -> Request<AxBody>) -> Sample {
    // cost of building + dropping the request alone
    let (a0, b0) = (ALLOCS.load(Relaxed), BYTES.load(Relaxed));
    let t = Instant::now();
    for _ in 0..iters {
        black_box(mk());
    }
    let el = t.elapsed();
    let (a1, b1) = (ALLOCS.load(Relaxed), BYTES.load(Relaxed));
    Sample {
        ns: el.as_nanos() as f64 / iters as f64,
        allocs: (a1 - a0) as f64 / iters as f64,
        bytes: (b1 - b0) as f64 / iters as f64,
    }
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rounds: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let scale: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let only = args.get(3).cloned();

    let secret = b"bench-secret-bench-secret-123456";
    let keys = JwtKeys::hs256(secret).unwrap();
    let token = keys.sign(&Claims { sub: "ann".into(), exp: 4_102_444_800 }).unwrap();
    let plain_keys = Arc::new(PlainKeys {
        decoding: DecodingKey::from_secret(secret).unwrap(),
        validation: Validation::new(Algorithm::HS256),
    });

    // autodoc app: one ApiRouter holding every route, finished with the JWT keys as state
    let ad: Router = ApiRouter::new()
        .post("/users", ad_create)
        .get("/users/{id}", ad_search)
        .get("/me", ad_me)
        .get("/h", ad_headers)
        .post("/upload", ad_upload)
        .finish(keys.clone());
    let spec = drive(&ad, req_get("/openapi/json")).await;
    let page = drive(&ad, req_get("/openapi")).await;
    let client = drive(&ad, req_get("/client.ts")).await;
    eprintln!("sizes: spec {spec} B, page {page} B, client {client} B");
    // grab the bodies for the plain static equivalent
    let body_of = |p: &'static str| {
        let ad = ad.clone();
        async move {
            ad.oneshot(req_get(p)).await.unwrap().into_body().collect().await.unwrap().to_bytes()
        }
    };
    let (spec_b, page_b) = (body_of("/openapi/json").await, body_of("/openapi").await);
    let static_route = |b: Bytes, ct: &'static str| {
        axum::routing::get(move || {
            let b = b.clone();
            async move { ([(header::CONTENT_TYPE, ct)], b).into_response() }
        })
    };
    let pl: Router = Router::new()
        .route("/users", axum::routing::post(pl_create))
        .route("/users/{id}", axum::routing::get(pl_search))
        .route("/me", axum::routing::get(pl_me))
        .route("/h", axum::routing::get(pl_headers))
        .route("/upload", axum::routing::post(pl_upload))
        .route("/openapi/json", static_route(spec_b, "application/json"))
        .route("/openapi", static_route(page_b, "text/html; charset=utf-8"))
        .with_state(plain_keys);

    let up = upload_body(1 << 20);
    let tok = token.clone();
    let up2 = up.clone();
    let cases: Vec<(&str, u32, Box<dyn Fn() -> Request<AxBody>>)> = vec![
        ("json_body+garde", 100_000, Box::new(req_json)),
        ("path+query+garde", 100_000, Box::new(req_search)),
        ("auth_jwt_hs256", 50_000, Box::new(move || req_me(&tok))),
        ("headers<T>", 100_000, Box::new(req_headers)),
        ("upload_1MiB", 1_000, Box::new(move || req_upload(&up2))),
        ("GET spec", 100_000, Box::new(|| req_get("/openapi/json"))),
        ("HEAD spec", 100_000, Box::new(|| req_head("/openapi/json"))),
        ("GET docs page", 100_000, Box::new(|| req_get("/openapi"))),
    ];
    println!(
        "{:<18} {:>11} {:>11} {:>9} | {:>9} {:>9} | {:>10} {:>10} | {:>8}",
        "case", "plain ns", "autodoc ns", "delta ns", "pl alloc", "ad alloc", "pl bytes", "ad bytes", "req ns"
    );
    for (name, iters, mk) in &cases {
        if let Some(o) = &only {
            if !name.contains(o.as_str()) {
                continue;
            }
        }
        let iters = iters * scale;
        let (mut p, mut a) = (Vec::new(), Vec::new());
        let (mut pa, mut aa, mut pb, mut ab) = (0.0, 0.0, 0.0, 0.0);
        for r in 0..rounds {
            // interleave, alternate order each round
            let (s1, s2) = if r % 2 == 0 {
                let x = measure(&pl, iters, mk.as_ref()).await;
                (x, measure(&ad, iters, mk.as_ref()).await)
            } else {
                let y = measure(&ad, iters, mk.as_ref()).await;
                (measure(&pl, iters, mk.as_ref()).await, y)
            };
            p.push(s1.ns);
            a.push(s2.ns);
            (pa, pb, aa, ab) = (s1.allocs, s1.bytes, s2.allocs, s2.bytes);
        }
        let b = baseline(iters, mk.as_ref()).await;
        let (pm, am) = (median(p), median(a));
        println!(
            "{:<18} {:>11.0} {:>11.0} {:>9.0} | {:>9.1} {:>9.1} | {:>10.0} {:>10.0} | {:>8.0}",
            name, pm, am, am - pm, pa, aa, pb, ab, b.ns
        );
    }
}
