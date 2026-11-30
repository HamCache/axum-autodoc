#![cfg(all(feature = "ts", not(autodoc_disabled)))]
#![allow(clippy::unwrap_used)]

use axum::extract::{Form, Path};
use axum::Json;
use axum_autodoc::{typescript_client, ApiRouter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::process::Command;

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("axum-autodoc-ts-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn bun(dir: &std::path::Path, client: &str, script: &str) -> (bool, String) {
    std::fs::write(dir.join("api.ts"), client).unwrap();
    std::fs::write(dir.join("run.ts"), script).unwrap();
    let out = Command::new("bun")
        .arg("run.ts")
        .current_dir(dir)
        .output()
        .unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[derive(Deserialize, Serialize, JsonSchema)]
struct Login {
    name: String,
}

async fn login(Form(_l): Form<Login>) -> Json<Login> {
    Json(Login {
        name: String::new(),
    })
}

async fn note(_text: String) -> Json<Login> {
    Json(Login {
        name: String::new(),
    })
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn form_body_is_sent_urlencoded() {
    let router = ApiRouter::<()>::new()
        .post("/login", login)
        .post("/notes", note);
    let d = dir("form");
    let (ok, out) = bun(
        &d,
        &typescript_client(&router.document()),
        r#"import { createClient } from "./api.ts";
const seen: Record<string, string> = {};
const fetch = async (url: string, init: RequestInit) => {
  seen[url] = `${new Headers(init.headers).get("content-type")} ${String(init.body)}`;
  return new Response("{}", { headers: { "content-type": "application/json" } });
};
const api = createClient("http://x", { fetch: fetch as typeof globalThis.fetch });
await api.login.post({ name: "ann" });
await api.notes.post("hello");
console.log(JSON.stringify(seen));
if (seen["http://x/login"] !== "application/x-www-form-urlencoded name=ann") process.exit(1);
if (seen["http://x/notes"] !== "text/plain hello") process.exit(1);
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[derive(Serialize, JsonSchema)]
struct Pet {
    id: u32,
}

async fn find(Path(id): Path<u32>) -> Json<Pet> {
    Json(Pet { id })
}

async fn by_name() -> Json<Pet> {
    Json(Pet { id: 0 })
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn static_segment_named_name_beside_param() {
    let router = ApiRouter::<()>::new()
        .get("/pets/{id}", find)
        .get("/pets/name", by_name);
    let d = dir("assign");
    let (ok, out) = bun(
        &d,
        &typescript_client(&router.document()),
        r#"import { createClient } from "./api.ts";
createClient("http://x");
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[derive(Serialize, JsonSchema)]
struct Client {
    id: u32,
}

async fn client() -> Json<Client> {
    Json(Client { id: 0 })
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn schema_named_client_type_checks() {
    let router = ApiRouter::<()>::new().get("/clients", client);
    let d = dir("tsc");
    std::fs::write(d.join("api.ts"), typescript_client(&router.document())).unwrap();
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let out = Command::new(tsc)
        .args([
            "--strict",
            "--noEmit",
            "--target",
            "ESNext",
            "--lib",
            "ESNext,DOM",
            "api.ts",
        ])
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(d).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Shape {
    Circle { r: f64 },
    Square { s: f64 },
}

#[derive(Serialize, JsonSchema)]
struct Item {
    id: u32,
    #[serde(flatten)]
    shape: Shape,
}

async fn item() -> Json<Item> {
    Json(Item {
        id: 0,
        shape: Shape::Circle { r: 1.0 },
    })
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn flattened_enum_keeps_struct_properties() {
    let router = ApiRouter::<()>::new().get("/items", item);
    let ts = typescript_client(&router.document());
    let start = ts.find("export type Item = ").unwrap();
    let rest = &ts[start..];
    let end = rest[1..].find("export ").map_or(rest.len(), |e| e + 1);
    let item = &rest[..end];
    assert!(item.contains("id: number"), "{item}");
}

#[derive(Serialize, JsonSchema)]
#[schemars(inline)]
struct Tag {
    label: String,
}

async fn tags() -> Json<Vec<Option<Tag>>> {
    Json(vec![])
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn array_of_nullable_inline_object_type_checks() {
    let router = ApiRouter::<()>::new().get("/tags", tags);
    let d = dir("wrap");
    let client = typescript_client(&router.document());
    let (ok, out) = bun(
        &d,
        &client,
        r#"import type { Client } from "./api.ts";
type R = Awaited<ReturnType<Client["tags"]["get"]>>;
const ok: R extends { data: infer D } ? D : never = [null] as never;
"#,
    );
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    std::fs::write(d.join("check.ts"), "import type { Client } from \"./api.ts\";\nexport const v: Extract<Awaited<ReturnType<Client[\"tags\"][\"get\"]>>, { status: 200 }>[\"data\"] = [null];\n").unwrap();
    let out2 = Command::new(tsc)
        .args([
            "--strict",
            "--noEmit",
            "--target",
            "ESNext",
            "--module",
            "esnext",
            "--moduleResolution",
            "bundler",
            "--allowImportingTsExtensions",
            "--lib",
            "ESNext,DOM",
            "check.ts",
        ])
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(d).unwrap();
    let _ = (ok, out);
    let line = client
        .lines()
        .find(|l| l.contains("Ok<200"))
        .unwrap_or("")
        .to_string();
    assert!(
        out2.status.success(),
        "{}\n{}",
        line,
        String::from_utf8_lossy(&out2.stdout)
    );
}

async fn a_x(Path(_x): Path<u32>) -> Json<Pet> {
    Json(Pet { id: 0 })
}

async fn a_y(Path(_y): Path<u32>) -> Json<Pet> {
    Json(Pet { id: 0 })
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn differing_param_names_share_one_level() {
    let router = ApiRouter::<()>::new()
        .get("/a/{x}", a_x)
        .get("/a/{y}/b", a_y);
    let ts = typescript_client(&router.document());
    let _app = router.try_finish(()).unwrap();
    let lines: Vec<&str> = ts.lines().filter(|l| l.contains("p0")).collect();
    assert!(
        !ts.contains("p0[\"y\"]") || ts.contains("p0: { y"),
        "{}",
        lines.join("\n")
    );
}
