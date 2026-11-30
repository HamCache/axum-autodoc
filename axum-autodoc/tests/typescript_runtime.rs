#![cfg(all(feature = "ts", not(autodoc_disabled)))]
#![allow(clippy::unwrap_used)]

use axum::extract::{Form, Path};
use axum::Json;
use axum_autodoc::openapi::{
    Document, Info, Json as Value, MediaType, Method, Operation, Parameter, Response,
};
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

fn schema(kind: &str) -> Value {
    Value::object([("type", Value::string(kind))])
}

#[allow(clippy::too_many_lines)]
fn shapes_document() -> Document {
    let mut doc = Document::new(Info::default());
    let binary = Value::object([
        ("type", Value::string("string")),
        ("format", Value::string("binary")),
    ]);
    let form = Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([
                ("title", schema("string")),
                ("count", schema("integer")),
                ("file", binary.clone()),
                (
                    "more",
                    Value::object([("type", Value::string("array")), ("items", binary)]),
                ),
            ]),
        ),
        (
            "required",
            Value::Array(vec![Value::string("title"), Value::string("file")]),
        ),
    ]);
    let mut upload = Operation::default();
    upload.set_request_body("multipart/form-data", form, true);
    upload.add_response(204, Response::empty("done"));
    upload.add_parameter(Parameter::cookie("session", schema("string"), false));
    doc.paths
        .entry("/upload".into())
        .or_default()
        .insert(Method::Post, upload);

    let mut events = Operation::default();
    let mut ok = Response::empty("events");
    ok.content.insert(
        "text/event-stream".into(),
        MediaType::new(schema("string")).with_item_schema(Value::object([
            ("type", Value::string("object")),
            ("properties", Value::object([("n", schema("integer"))])),
            ("required", Value::Array(vec![Value::string("n")])),
        ])),
    );
    events.add_response(200, ok);
    events.add_response(
        401,
        Response::with_content("no", "application/json", schema("string")),
    );
    doc.paths
        .entry("/events".into())
        .or_default()
        .insert(Method::Get, events);

    let mut raw = Operation::default();
    let mut ok = Response::empty("events");
    ok.content
        .insert("text/event-stream".into(), MediaType::new(schema("string")));
    raw.add_response(200, ok);
    doc.paths
        .entry("/raw".into())
        .or_default()
        .insert(Method::Get, raw);

    let mut fallback = Operation::default();
    fallback.add_response(
        Operation::DEFAULT_STATUS,
        Response::with_content("any", "application/json", schema("string")),
    );
    doc.paths
        .entry("/fallback".into())
        .or_default()
        .insert(Method::Get, fallback);

    let mut mixed = Operation::default();
    mixed.add_response(
        200,
        Response::with_content("ok", "application/json", schema("string")),
    );
    mixed.add_response(
        Operation::DEFAULT_STATUS,
        Response::with_content("any", "application/json", schema("integer")),
    );
    doc.paths
        .entry("/mixed".into())
        .or_default()
        .insert(Method::Get, mixed);

    let mut socket = Operation::default();
    socket.add_parameter(Parameter::query("room", schema("string"), true));
    socket.add_response(101, Response::empty("Switching Protocols"));
    socket.set_extension(
        "x-autodoc-websocket",
        Value::object([
            ("send", schema("string")),
            (
                "receive",
                Value::object([
                    ("type", Value::string("object")),
                    ("properties", Value::object([("echo", schema("string"))])),
                    ("required", Value::Array(vec![Value::string("echo")])),
                ]),
            ),
        ]),
    );
    doc.paths
        .entry("/chat".into())
        .or_default()
        .insert(Method::Get, socket);

    let mut open_socket = Operation::default();
    open_socket.add_response(101, Response::empty("Switching Protocols"));
    open_socket.set_extension(
        "x-autodoc-websocket",
        Value::object([
            ("send", Value::object(Vec::<(String, Value)>::new())),
            ("receive", Value::object(Vec::<(String, Value)>::new())),
        ]),
    );
    doc.paths
        .entry("/any".into())
        .or_default()
        .insert(Method::Get, open_socket);
    doc
}

const CHECK: &str = r#"import { createClient } from "./api.ts";
import type { Ok, Err, Socket } from "./api.ts";

const api = createClient("http://x");

type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
const same = <A, B>(_: Equal<A, B>) => {};

type Outcome<F> = F extends (...args: never[]) => Promise<infer R> ? R : never;

type Fallback = Outcome<typeof api.fallback.get>;
same<Fallback, Ok<number, string> | Err<number, string>>(true);

type Mixed = Outcome<typeof api.mixed.get>;
same<Mixed, Ok<200, string> | Ok<number, number> | Err<number, number>>(true);

type Events = Extract<Outcome<typeof api.events.get>, { status: 200 }>;
same<Events["data"], AsyncIterable<{ n: number }>>(true);
type Raw = Extract<Outcome<typeof api.raw.get>, { status: 200 }>;
same<Raw["data"], AsyncIterable<string>>(true);

const file = new Blob(["x"]);
await api.upload.post({ title: "t", file }, { headers: { a: "b" } });
await api.upload.post({ title: "t", count: 1, file, more: [file, file] });
// @ts-expect-error a file field is a Blob
await api.upload.post({ title: "t", file: "nope" });

const chat = api.chat.subscribe({ query: { room: "r" } });
same<typeof chat, Socket<string, { echo: string }>>(true);
chat.send("hi");
chat.on("message", (m) => { const echo: string = m.echo; void echo; });
chat.on("open", () => {}).on("close", () => {}).on("error", () => {});
chat.close();
// @ts-expect-error send takes a string
chat.send(1);
// @ts-expect-error query is required
api.chat.subscribe();
const open = api.any.subscribe();
same<typeof open, Socket<unknown, unknown>>(true);
"#;

#[test]
#[ignore = "needs e2e/node_modules; CI's e2e job runs it with --ignored"]
fn generated_shapes_compile_under_strict_flags() {
    let d = dir("shapes");
    std::fs::write(d.join("api.ts"), typescript_client(&shapes_document())).unwrap();
    std::fs::write(d.join("check.ts"), CHECK).unwrap();
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let out = Command::new(tsc)
        .args([
            "--strict",
            "--exactOptionalPropertyTypes",
            "--noUncheckedIndexedAccess",
            "--noEmit",
            "--target",
            "ESNext",
            "--module",
            "esnext",
            "--moduleResolution",
            "bundler",
            "--allowImportingTsExtensions",
            "--lib",
            "ESNext,DOM,DOM.AsyncIterable",
            "check.ts",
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

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn multipart_events_and_sockets_work_at_runtime() {
    let d = dir("shapes-run");
    let (ok, out) = bun(
        &d,
        &typescript_client(&shapes_document()),
        r#"import { createClient } from "./api.ts";

const encoder = new TextEncoder();
const streamOf = (chunks: string[], type = "text/event-stream") =>
  new Response(
    new ReadableStream({
      start(controller) {
        for (const chunk of chunks) controller.enqueue(encoder.encode(chunk));
        controller.close();
      },
    }),
    { headers: { "content-type": type } },
  );

let seenForm: FormData | undefined;
let seenType: string | null = "unset";
const fetchStub = async (url: string | URL | Request, init?: RequestInit) => {
  const path = new URL(String(url)).pathname;
  if (path === "/upload") {
    seenForm = init?.body as FormData;
    seenType = new Headers(init?.headers).get("content-type");
    return new Response(null, { status: 204 });
  }
  if (path === "/events") {
    return streamOf([
      ': hello\n\nevent: tick\nid: 1\ndata: {"n":1}\n\n',
      'data: {"n"',
      ':2}\r',
      '\n\r\ndata: {"n":\ndata: 3}\n\ndata:\n\n',
      'data: {"n":4}\n',
    ]);
  }
  if (path === "/raw") return streamOf(["data: a\ndata: b\n\n", "data: c\n\ndata:\n\ndata: d\n\n"]);
  return new Response("[]", { status: 401, headers: { "content-type": "application/json" } });
};
const api = createClient("http://x", { fetch: fetchStub as typeof fetch });

await api.upload.post({
  title: "t",
  count: 2,
  file: new Blob(["abc"]),
  more: [new Blob(["1"]), new Blob(["2"])],
});
if (seenType !== null) throw new Error(`content-type was set: ${seenType}`);
if (!(seenForm instanceof FormData)) throw new Error("body is not FormData");
if (seenForm.get("title") !== "t" || seenForm.get("count") !== "2") throw new Error("fields");
if (seenForm.getAll("more").length !== 2) throw new Error("array items");
if (!(seenForm.get("file") instanceof Blob)) throw new Error("file");

const events = await api.events.get();
if (events.error !== null) throw new Error("events failed");
const got: unknown[] = [];
for await (const item of events.data) got.push(item);
if (JSON.stringify(got) !== '[{"n":1},{"n":2},{"n":3}]') throw new Error(JSON.stringify(got));

const raw = await api.raw.get();
if (raw.error !== null) throw new Error("raw failed");
const lines: string[] = [];
for await (const item of raw.data) lines.push(item);
if (JSON.stringify(lines) !== '["a\\nb","c","","d"]') throw new Error(JSON.stringify(lines));

const server = Bun.serve({
  port: 0,
  fetch(request, srv) {
    if (new URL(request.url).searchParams.get("room") !== "r1") return new Response("no", { status: 400 });
    return srv.upgrade(request) ? undefined : new Response("no", { status: 400 });
  },
  websocket: {
    message(ws, message) {
      ws.send(JSON.stringify({ echo: JSON.parse(String(message)) }));
    },
  },
});
const live = createClient(`http://127.0.0.1:${server.port}`);
const socket = live.chat.subscribe({ query: { room: "r1" } });
const reply = new Promise<string>((resolve, reject) => {
  socket.on("message", (m) => resolve(m.echo));
  socket.on("error", () => reject(new Error("socket error")));
});
socket.send("hello");
const echoed = await reply;
socket.close();
server.stop(true);
if (echoed !== "hello") throw new Error(echoed);
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}
