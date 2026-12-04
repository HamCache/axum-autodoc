//! Extractors called directly on request Parts, no router: isolates the library's own work.
//! Run: cargo run --release --bin micro -- [rounds]
#![allow(clippy::all)]

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{Request, header};
use axum_autodoc::{Auth, Cookies, Headers, JwtKeys, Query};
use garde::Validate;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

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

#[derive(Serialize, Deserialize)]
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
struct Flat {
    #[serde(rename = "x-tenant")]
    #[garde(length(min = 1))]
    tenant: String,
    #[serde(flatten)]
    #[garde(skip)]
    rest: std::collections::HashMap<String, String>,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Session {
    #[garde(length(min = 1))]
    sid: String,
    #[garde(length(min = 1))]
    theme: String,
}
#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[garde(range(max = 100))]
    limit: u32,
    #[garde(length(min = 1))]
    q: String,
}

fn parts(token: &str) -> Parts {
    Request::get("/users/7?limit=10&q=ann")
        .header("x-request-id", "abc-123")
        .header("x-tenant", "acme")
        .header("user-agent", "bench/1.0")
        .header("accept", "*/*")
        .header("accept-encoding", "gzip, br")
        .header("host", "localhost")
        .header(header::COOKIE, "sid=s3cr3t; theme=dark; other=1")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(())
        .unwrap()
        .into_parts()
        .0
}

fn run<F: FnMut()>(name: &str, iters: u32, rounds: usize, mut f: F) {
    for _ in 0..iters / 10 {
        f();
    }
    let mut ns = Vec::new();
    let (mut al, mut by) = (0.0, 0.0);
    for _ in 0..rounds {
        let (a0, b0) = (ALLOCS.load(Relaxed), BYTES.load(Relaxed));
        let t = Instant::now();
        for _ in 0..iters {
            f();
        }
        ns.push(t.elapsed().as_nanos() as f64 / iters as f64);
        al = (ALLOCS.load(Relaxed) - a0) as f64 / iters as f64;
        by = (BYTES.load(Relaxed) - b0) as f64 / iters as f64;
    }
    ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "{name:<34} median {:>7.0} ns  min {:>7.0} ns  {:>5.1} allocs  {:>6.0} B",
        ns[ns.len() / 2],
        ns[0],
        al,
        by
    );
}

fn now<F: std::future::Future>(f: F) -> F::Output {
    // every extractor measured here is ready on first poll
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut cx) {
        std::task::Poll::Ready(v) => v,
        std::task::Poll::Pending => panic!("pending"),
    }
}

fn main() {
    let rounds: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(9);
    let secret = b"bench-secret-bench-secret-123456";
    let keys = JwtKeys::hs256(secret).unwrap();
    let token = keys.sign(&Claims { sub: "ann".into(), exp: 4_102_444_800 }).unwrap();
    let dk = DecodingKey::from_secret(secret).unwrap();
    let val = Validation::new(Algorithm::HS256);
    let mut p = parts(&token);
    let n = 200_000;

    run("Auth<Claims> (autodoc)", n / 4, rounds, || {
        let r = now(<Auth<Claims> as FromRequestParts<JwtKeys>>::from_request_parts(&mut p, &keys));
        black_box(r.is_ok());
    });
    run("jsonwebtoken::decode (plain)", n / 4, rounds, || {
        let t = p.headers.get(header::AUTHORIZATION).unwrap().to_str().unwrap();
        let t = t.strip_prefix("Bearer ").unwrap();
        black_box(jsonwebtoken::decode::<Claims>(t, &dk, &val).is_ok());
    });
    run("Headers<Hdrs> (autodoc)", n, rounds, || {
        let r = now(<Headers<Hdrs> as FromRequestParts<()>>::from_request_parts(&mut p, &()));
        black_box(r.is_ok());
    });
    run("Headers<Flat> flatten (autodoc)", n, rounds, || {
        let r = now(<Headers<Flat> as FromRequestParts<()>>::from_request_parts(&mut p, &()));
        black_box(r.is_ok());
    });
    run("header get+validate (plain)", n, rounds, || {
        let g = |k: &str| p.headers.get(k).unwrap().to_str().unwrap().to_string();
        let h = Hdrs { request_id: g("x-request-id"), tenant: g("x-tenant") };
        black_box(h.validate().is_ok());
    });
    run("Cookies<Session> (autodoc)", n, rounds, || {
        let r = now(<Cookies<Session> as FromRequestParts<()>>::from_request_parts(&mut p, &()));
        black_box(r.is_ok());
    });
    run("Query<Search> (autodoc)", n, rounds, || {
        let r = now(<Query<Search> as FromRequestParts<()>>::from_request_parts(&mut p, &()));
        black_box(r.is_ok());
    });
    run("axum Query + validate (plain)", n, rounds, || {
        let r = now(<axum::extract::Query<Search> as FromRequestParts<()>>::from_request_parts(
            &mut p,
            &(),
        ));
        black_box(r.unwrap().0.validate().is_ok());
    });
}
