use std::fmt::Write;
use std::path::PathBuf;

const ROUTES: usize = 1000;
const SHARED_TYPES: usize = 50;
const PART: usize = 100;
const GROUP: usize = 10;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let mut out = String::new();
    out.push_str(PRELUDE);
    for j in 0..SHARED_TYPES {
        let _ = writeln!(
            out,
            "#[derive(Serialize, Deserialize, JsonSchema)]\npub struct Inner{j} {{ pub a: i32, pub b: Option<String>, pub c: Vec<u8> }}\n#[derive(Serialize, Deserialize, JsonSchema)]\npub struct Item{j} {{ pub x: Vec<Inner{j}>, pub at: DateTime<Utc>, pub label: String }}"
        );
    }
    for i in 0..ROUTES {
        let j = i % SHARED_TYPES;
        let _ = writeln!(
            out,
            "#[derive(Deserialize, JsonSchema)]\npub struct Req{i} {{ pub name: String, pub note: Option<String>, pub tags: Vec<String>, pub inner: Inner{j}, pub when: DateTime<Utc> }}\n#[derive(Serialize, JsonSchema)]\npub struct Resp{i} {{ pub id: u64, pub item: Item{j}, pub created: DateTime<Utc>, pub list: Vec<Inner{j}>, pub state: State{i} }}\n#[derive(Serialize, JsonSchema)]\npub enum State{i} {{ Active, Inactive, Pending {{ since: DateTime<Utc> }} }}\n#[derive(Deserialize, JsonSchema)]\npub struct Q{i} {{ pub page: Option<u32>, pub size: Option<u32>, pub q: Option<String> }}"
        );
        let handler = match i % 4 {
            0 => format!(
                "pub async fn h{i}(Path(_id): Path<u32>, Query(_q): Query<Q{i}>) -> Result<Json<Resp{i}>, AppError> {{ Err(AppError::NotFound) }}"
            ),
            1 => format!(
                "pub async fn h{i}(Json(_b): Json<Req{i}>) -> Result<Json<Resp{i}>, AppError> {{ Err(AppError::Conflict) }}"
            ),
            2 => format!(
                "pub async fn h{i}(Path(_id): Path<u32>, Json(_b): Json<Req{i}>) -> Json<Resp{i}> {{ unimplemented!() }}"
            ),
            _ => format!("pub async fn h{i}(Path(_id): Path<u32>) -> NoContent {{ NoContent }}"),
        };
        let _ = writeln!(out, "{handler}");
    }
    for part in 0..ROUTES / PART {
        let _ = writeln!(
            out,
            "fn part{part}(mut r: ApiRouter, n: usize) -> ApiRouter {{"
        );
        for group in 0..PART / GROUP {
            let base = part * PART + group * GROUP;
            let _ = writeln!(
                out,
                "    if {base} < n {{ r = r.group(\"/g{group}\", |g| {{ let mut g = g.tag(\"T{part}_{group}\");"
            );
            for i in base..base + GROUP {
                let (method, path) = match i % 4 {
                    0 => ("get", format!("/r{i}/{{id}}")),
                    1 => ("post", format!("/r{i}")),
                    2 => ("put", format!("/r{i}/{{id}}")),
                    _ => ("delete", format!("/r{i}/{{id}}")),
                };
                let _ = writeln!(
                    out,
                    "        if {i} < n {{ g = g.{method}(\"{path}\", h{i}); }}"
                );
            }
            out.push_str("        g }); }\n");
        }
        out.push_str("    r\n}\n");
    }
    out.push_str(
        "pub fn build(n: usize, nested: bool) -> ApiRouter {\n    let mut r = ApiRouter::new();\n",
    );
    for part in 0..ROUTES / PART {
        let base = part * PART;
        let _ = writeln!(
            out,
            "    if {base} < n {{ r = if nested {{ r.nest(\"/v{part}\", part{part}(ApiRouter::new(), n)) }} else {{ part{part}(r, n) }}; }}"
        );
    }
    out.push_str("    r\n}\n");
    let dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(dir.join("routes.rs"), out).expect("write routes.rs");
}

const PRELUDE: &str = r#"use axum::Json;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, DocError, NoContent};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, JsonSchema)]
pub struct ErrorBody { pub message: String, pub code: Option<u32> }

#[derive(DocError)]
#[doc_error(body = ErrorBody)]
pub enum AppError {
    /// Not found
    #[doc_error(status = 404)]
    NotFound,
    /// Conflict
    #[doc_error(status = 409)]
    Conflict,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response { StatusCode::NOT_FOUND.into_response() }
}
"#;
