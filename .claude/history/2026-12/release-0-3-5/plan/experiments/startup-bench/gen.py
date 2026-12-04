import sys
N = 1000
K = 50          # shared inner/item types
out = []
w = out.append
w("""#![allow(dead_code, clippy::all)]
use axum::Json;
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
""")
for j in range(K):
    w(f"""#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Inner{j} {{ pub a: i32, pub b: Option<String>, pub c: Vec<u8> }}
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Item{j} {{ pub x: Vec<Inner{j}>, pub at: DateTime<Utc>, pub label: String }}
""")
for i in range(N):
    j = i % K
    w(f"""#[derive(Deserialize, JsonSchema)]
pub struct Req{i} {{ pub name: String, pub note: Option<String>, pub tags: Vec<String>, pub inner: Inner{j}, pub when: DateTime<Utc> }}
#[derive(Serialize, JsonSchema)]
pub struct Resp{i} {{ pub id: u64, pub item: Item{j}, pub created: DateTime<Utc>, pub list: Vec<Inner{j}>, pub state: State{i} }}
#[derive(Serialize, JsonSchema)]
pub enum State{i} {{ Active, Inactive, Pending {{ since: DateTime<Utc> }} }}
#[derive(Deserialize, JsonSchema)]
pub struct Q{i} {{ pub page: Option<u32>, pub size: Option<u32>, pub q: Option<String> }}
""")
    k = i % 4
    if k == 0:
        w(f"pub async fn h{i}(Path(_id): Path<u32>, Query(_q): Query<Q{i}>) -> Result<Json<Resp{i}>, AppError> {{ Err(AppError::NotFound) }}\n")
    elif k == 1:
        w(f"pub async fn h{i}(Json(_b): Json<Req{i}>) -> Result<Json<Resp{i}>, AppError> {{ Err(AppError::Conflict) }}\n")
    elif k == 2:
        w(f"pub async fn h{i}(Path(_id): Path<u32>, Json(_b): Json<Req{i}>) -> Json<Resp{i}> {{ unimplemented!() }}\n")
    else:
        w(f"pub async fn h{i}(Path(_id): Path<u32>) -> NoContent {{ NoContent }}\n")
# parts of 100 routes, groups of 10
P = 100
G = 10
for m in range(N // P):
    w(f"fn part{m}(mut r: ApiRouter, n: usize) -> ApiRouter {{\n")
    for g in range(P // G):
        base = m * P + g * G
        w(f"    if {base} < n {{ r = r.group(\"/g{g}\", |g| {{ let mut g = g.tag(\"T{m}_{g}\");\n")
        for i in range(base, base + G):
            k = i % 4
            meth, path = [("get", f"/r{i}/{{id}}"), ("post", f"/r{i}"), ("put", f"/r{i}/{{id}}"), ("delete", f"/r{i}/{{id}}")][k]
            w(f"        if {i} < n {{ g = g.{meth}(\"{path}\", h{i}); }}\n")
        w("        g }); }\n")
    w("    r\n}\n")
w("pub fn build(n: usize, nested: bool) -> ApiRouter {\n    let mut r = ApiRouter::new();\n")
for m in range(N // P):
    w(f"    if {m * P} < n {{ r = if nested {{ r.nest(\"/v{m}\", part{m}(ApiRouter::new(), n)) }} else {{ part{m}(r, n) }}; }}\n")
w("    r\n}\n")
open(sys.argv[1], "w").write("".join(out))
