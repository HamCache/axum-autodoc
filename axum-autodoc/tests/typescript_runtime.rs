#![cfg(all(feature = "ts", not(autodoc_disabled)))]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::extract::{Form, Path};
use axum_autodoc::openapi::{
    Document, Info, Json as Value, MediaType, Method, Operation, Parameter, Response,
};
use axum_autodoc::{ApiRouter, typescript_client};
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
        &typescript_client(&common::document(&router)),
        r#"import { createClient } from "./api.ts";
const seen: Record<string, string> = {};
const fetch = async (url: string, init: RequestInit) => {
  seen[url] = `${new Headers(init.headers).get("content-type")} ${String(init.body)}`;
  return new Response("{}", { headers: { "content-type": "application/json" } });
};
const api = createClient("http://x", { fetcher: fetch as typeof globalThis.fetch });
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
        &typescript_client(&common::document(&router)),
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
    std::fs::write(
        d.join("api.ts"),
        typescript_client(&common::document(&router)),
    )
    .unwrap();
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
    let ts = typescript_client(&common::document(&router));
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
    let client = typescript_client(&common::document(&router));
    std::fs::write(d.join("api.ts"), &client).unwrap();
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
    let ts = typescript_client(&common::document(&router));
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
const api = createClient("http://x", { fetcher: fetchStub as typeof fetch });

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

fn timestamp() -> Value {
    Value::object([
        ("type", Value::string("string")),
        ("format", Value::string("date-time")),
    ])
}

fn calendar_day() -> Value {
    Value::object([
        ("type", Value::string("string")),
        ("format", Value::string("date")),
    ])
}

fn reference(name: &str) -> Value {
    Value::object([(
        "$ref",
        Value::string(format!("#/components/schemas/{name}")),
    )])
}

fn required(names: &[&str]) -> Value {
    Value::Array(names.iter().map(|n| Value::string(*n)).collect())
}

fn eden_document() -> Document {
    let mut doc = Document::new(Info::default());
    doc.components.schemas.insert(
        "Entry".into(),
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([("at", timestamp()), ("note", schema("string"))]),
            ),
            ("required", required(&["at"])),
        ]),
    );
    doc.components.schemas.insert(
        "Account".into(),
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([
                    ("id", schema("integer")),
                    ("created_at", timestamp()),
                    ("ends_on", calendar_day()),
                    (
                        "history",
                        Value::object([
                            ("type", Value::string("array")),
                            ("items", reference("Entry")),
                        ]),
                    ),
                ]),
            ),
            ("required", required(&["id", "created_at", "history"])),
        ]),
    );
    doc.components.schemas.insert(
        "Signup".into(),
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([("name", schema("string")), ("starts_at", timestamp())]),
            ),
            ("required", required(&["name", "starts_at"])),
        ]),
    );
    doc.components.schemas.insert(
        "Problem".into(),
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([("message", schema("string")), ("at", timestamp())]),
            ),
            ("required", required(&["message", "at"])),
        ]),
    );

    let mut list = Operation::default();
    list.add_response(
        200,
        Response::with_content("ok", "application/json", reference("Account")),
    );
    list.add_response(
        404,
        Response::with_content("missing", "application/json", reference("Problem")),
    );
    doc.paths
        .entry("/users".into())
        .or_default()
        .insert(Method::Get, list);

    let mut create = Operation::default();
    create.add_parameter(Parameter::query("dry", schema("boolean"), false));
    create.set_request_body("application/json", reference("Signup"), true);
    create.add_response(
        201,
        Response::with_content("created", "application/json", reference("Account")),
    );
    create.add_response(
        400,
        Response::with_content("bad", "application/json", reference("Problem")),
    );
    doc.paths
        .entry("/users".into())
        .or_default()
        .insert(Method::Post, create);
    doc
}

const PRELUDE: &str = r#"import { createClient } from "./api.ts";
import type { Data, ErrorOf } from "./api.ts";

type Seen = { url: string; init: RequestInit };
const seen: Seen[] = [];
const reply = (body: unknown, status = 200, extra: Record<string, string> = {}): Response =>
  new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", ...extra },
  });
const account = {
  id: 1,
  created_at: "2026-11-30T10:00:00+07:00",
  ends_on: "2026-12-01",
  history: [{ at: "2026-11-30T03:00:00Z", note: "made" }],
};
const stub =
  (answer: () => Response = () => reply(account)) =>
  async (url: string, init?: RequestInit): Promise<Response> => {
    seen.push({ url, init: init ?? {} });
    return answer();
  };
const expect = (condition: boolean, message: string): void => {
  if (!condition) throw new Error(message);
};
const signup = { name: "ann", starts_at: new Date("2026-11-30T10:00:00+07:00") };
const last = (): Seen => {
  const call = seen.at(-1);
  if (call === undefined) throw new Error("no request was made");
  return call;
};
"#;

const STRICT: [&str; 14] = [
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
    "run.ts",
];

fn exercise(name: &str, script: &str) {
    let d = dir(name);
    let (ran, output) = bun(
        &d,
        &typescript_client(&eden_document()),
        &format!("{PRELUDE}{script}"),
    );
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let typed = Command::new(tsc)
        .args(STRICT)
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(d).unwrap();
    assert!(ran, "bun: {output}");
    assert!(
        typed.status.success(),
        "tsc: {}",
        String::from_utf8_lossy(&typed.stdout)
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn client_sends_typed_query_from_options() {
    exercise(
        "eden-query",
        r#"const api = createClient("http://x", { fetcher: stub(() => reply(account, 201)) });
await api.users.post(signup, { query: { dry: true } });
expect(last().url === "http://x/users?dry=true", last().url);
await api.users.post(signup);
expect(last().url === "http://x/users", last().url);
// @ts-expect-error dry is a boolean
await api.users.post(signup, { query: { dry: "yes" } });
// @ts-expect-error unknown query keys are rejected
await api.users.post(signup, { query: { wet: true } });
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn client_passes_per_call_fetch_options() {
    exercise(
        "eden-signal",
        r#"const aborting = async (_url: string, init?: RequestInit): Promise<Response> =>
  new Promise<Response>((_resolve, reject) => {
    const abort = () => reject(new DOMException("aborted", "AbortError"));
    if (init?.signal?.aborted) abort();
    init?.signal?.addEventListener("abort", abort);
  });
const api = createClient("http://x", { fetcher: aborting });
const controller = new AbortController();
const pending = api.users.get({ fetch: { signal: controller.signal } });
controller.abort();
const failure: unknown = await pending.then(
  () => undefined,
  (error: unknown) => error,
);
expect(failure instanceof DOMException && failure.name === "AbortError", `got ${String(failure)}`);

const recording = createClient("http://x", { fetcher: stub(), fetch: { cache: "no-store", credentials: "omit" } });
await recording.users.get({ fetch: { credentials: "include" } });
expect(last().init.credentials === "include", "per-call fetch wins over config fetch");
expect(last().init.cache === "no-store", "config fetch still applies");
expect(last().init.method === "GET", "method survives the merge");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn client_runs_on_request_and_on_response() {
    exercise(
        "eden-hooks",
        r#"const order: string[] = [];
const fetcher = async (url: string, init?: RequestInit): Promise<Response> => {
  order.push("fetch");
  return stub()(url, init);
};
const api = createClient("http://x", {
  fetcher,
  onRequest: (path, init) => {
    order.push(`request ${path} ${init.method}`);
    return { headers: { "x-hooked": "yes" } };
  },
  onResponse: async (response) => {
    order.push(`response ${response.status} ${(await response.json()).id}`);
  },
});
const result = await api.users.get();
expect(order.join("|") === "request /users GET|fetch|response 200 1", order.join("|"));
expect(new Headers(last().init.headers).get("x-hooked") === "yes", "onRequest headers merge into the request");
expect(result.status === 200 && result.data?.id === 1, "the body is still readable after onResponse");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn on_response_value_becomes_data_and_stops_later_hooks() {
    exercise(
        "eden-hook-value",
        r#"const order: string[] = [];
const unreadable = () =>
  new Response("not json", { status: 200, headers: { "content-type": "application/json" } });
const api = createClient("http://x", {
  fetcher: stub(unreadable),
  onResponse: [
    () => {
      order.push("silent");
    },
    () => {
      order.push("supplier");
      return { id: 7, created_at: "2026-11-30T10:00:00+07:00" };
    },
    () => {
      order.push("late");
      return { id: 9 };
    },
  ],
});
const result = await api.users.get();
expect(order.join("|") === "silent|supplier", order.join("|"));
expect(result.error === null && result.status === 200, "the supplied value is a success");
expect(JSON.stringify(result.data) === '{"id":7,"created_at":"2026-11-30T10:00:00+07:00"}', JSON.stringify(result.data));
expect(typeof result.data === "object" && result.data !== null && typeof result.data.created_at === "string", "a supplied value is not date-revived");
expect(result.response.bodyUsed === false, "the body is not parsed");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn on_response_hooks_returning_undefined_all_run_and_data_is_parsed() {
    exercise(
        "eden-hook-undefined",
        r#"const order: string[] = [];
const api = createClient("http://x", {
  fetcher: stub(),
  onResponse: [
    async (response) => {
      order.push(`first ${response.status}`);
    },
    (response) => {
      order.push(`second ${response.status}`);
      return undefined;
    },
  ],
});
const result = await api.users.get();
expect(order.join("|") === "first 200|second 200", order.join("|"));
if (result.error !== null) throw new Error("expected data");
expect(result.data.id === 1, "data is the parsed body");
expect(result.data.created_at instanceof Date, "data is still date-revived");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn on_response_value_on_error_status_is_data_even_with_throw_http_error() {
    exercise(
        "eden-hook-value-error",
        r#"const missing = stub(() => reply({ message: "gone" }, 404));
const api = createClient("http://x", {
  fetcher: missing,
  throwHttpError: true,
  onResponse: () => ({ id: 3 }),
});
const result = await api.users.get();
expect(result.status === 404, `status ${result.status}`);
expect(result.error === null, "no error is reported");
expect(JSON.stringify(result.data) === '{"id":3}', JSON.stringify(result.data));
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn throw_http_error_throws_on_error_status() {
    exercise(
        "eden-throw",
        r#"const missing = stub(() => reply({ message: "gone", at: "2026-11-30T03:00:00Z" }, 404));
const strict = createClient("http://x", { fetcher: missing, throwHttpError: true });
const thrown: unknown = await strict.users.get().then(
  () => undefined,
  (error: unknown) => error,
);
expect(thrown instanceof Error, "an Error is thrown");
const fields = thrown as { status?: number; value?: { message?: string } };
expect(fields.status === 404 && fields.value?.message === "gone", JSON.stringify(thrown));

const lenient = createClient("http://x", { fetcher: missing });
const result = await lenient.users.get();
expect(result.status === 404 && result.error?.value.message === "gone", "default returns the error");

const fine = createClient("http://x", { fetcher: stub(), throwHttpError: true });
expect((await fine.users.get()).status === 200, "a 2xx does not throw");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn header_priority_follows_eden() {
    exercise(
        "eden-headers",
        r#"const api = createClient("http://x", {
  fetcher: stub(),
  fetch: { headers: { "x-a": "fetch", "x-b": "fetch", "x-c": "fetch", "x-d": "fetch" } },
  headers: [
    { "x-b": "config", "x-c": "config" },
    (path) => ({ "x-c": "config-fn", "x-path": path }),
  ],
});
await api.users.post(signup, { headers: { "X-C": "call" } });
const headers = new Headers(last().init.headers);
expect(headers.get("x-a") === "fetch", `a ${headers.get("x-a")}`);
expect(headers.get("x-b") === "config", `b ${headers.get("x-b")}`);
expect(headers.get("x-c") === "call", `c ${headers.get("x-c")}`);
expect(headers.get("x-d") === "fetch", `d ${headers.get("x-d")}`);
expect(headers.get("x-path") === "/users", `path ${headers.get("x-path")}`);
expect(headers.get("content-type") === "application/json", "content type is still set");

const single = createClient("http://x", { fetcher: stub(), headers: async () => ({ "x-token": "t" }) });
await single.users.get();
expect(new Headers(last().init.headers).get("x-token") === "t", "an async function works");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn results_carry_headers_and_response_data_and_error_of_types_work() {
    exercise(
        "eden-results",
        r#"type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
const same = <A, B>(_: Equal<A, B>) => {};

const api = createClient("http://x", { fetcher: stub(() => reply(account, 200, { "x-trace": "abc" })) });
const result = await api.users.get();
expect(result.headers instanceof Headers, "headers is a Headers");
expect(result.headers.get("x-trace") === "abc", "headers carry the response headers");
expect(result.response.status === 200 && result.response.headers === result.headers, "response is the raw Response");

same<Data<typeof api.users.get>["id"], number>(true);
same<ErrorOf<typeof api.users.get>["status"], 404>(true);
same<ErrorOf<typeof api.users.get>["value"]["message"], string>(true);
same<ErrorOf<typeof api.users.post>["status"], 400>(true);
same<Data<typeof api.users.post>["history"][number]["note"], string | undefined>(true);
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn dates_revived_as_date_unless_parse_date_is_false() {
    exercise(
        "eden-dates",
        r#"type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
const same = <A, B>(_: Equal<A, B>) => {};

const problem = { message: "gone", at: "2026-11-30T03:00:00Z" };
const answer = () => (seen.length % 2 === 1 ? reply(account) : reply(problem, 404));
const api = createClient("http://x", { fetcher: stub(answer) });
const ok = await api.users.get();
if (ok.error !== null) throw new Error("expected data");
expect(ok.data.created_at instanceof Date, "created_at is a Date");
expect(ok.data.ends_on instanceof Date, "ends_on is a Date");
expect(ok.data.history[0]?.at instanceof Date, "nested array entries are revived");
expect(ok.data.history[0]?.note === "made", "other strings stay strings");
expect(typeof ok.data.id === "number", "numbers are untouched");
const bad = await api.users.get();
if (bad.error === null) throw new Error("expected an error");
expect(bad.error.value.at instanceof Date, "error values are revived too");
expect(bad.error.value.message === "gone", "error text is untouched");
same<typeof ok.data.created_at, Date>(true);
same<typeof ok.data.history[number]["at"], Date>(true);

const raw = createClient("http://x", { fetcher: stub(), parseDate: false });
const plain = await raw.users.get();
if (plain.error !== null) throw new Error("expected data");
expect(plain.data.created_at === "2026-11-30T10:00:00+07:00", "parseDate false keeps the string");
expect(plain.data.history[0]?.at === "2026-11-30T03:00:00Z", "nested strings stay too");
same<typeof plain.data.created_at, string>(true);
same<typeof plain.data.history[number]["at"], string>(true);
same<typeof plain.data.ends_on, string | undefined>(true);
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn bare_host_gets_edens_protocol() {
    exercise(
        "eden-protocol",
        r#"const urlFor = async (host: string): Promise<string> => {
  await createClient(host, { fetcher: stub() }).users.get();
  return last().url;
};
expect((await urlFor("localhost:3000")) === "http://localhost:3000/users", await urlFor("localhost:3000"));
expect((await urlFor("127.0.0.1:8080")) === "http://127.0.0.1:8080/users", await urlFor("127.0.0.1:8080"));
expect((await urlFor("api.example.com")) === "https://api.example.com/users", await urlFor("api.example.com"));
expect((await urlFor("http://api.example.com/")) === "http://api.example.com/users", "a scheme is kept");
expect((await urlFor("https://localhost:3000")) === "https://localhost:3000/users", "a scheme is kept for localhost");
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn request_dates_sent_as_iso_strings() {
    exercise(
        "eden-request-dates",
        r#"const api = createClient("http://x", { fetcher: stub() });
await api.users.post(signup);
const sent = JSON.parse(String(last().init.body));
expect(sent.starts_at === "2026-11-30T03:00:00.000Z", `sent ${sent.starts_at}`);
await api.users.post({ name: "bo", starts_at: "2026-12-01T00:00:00Z" });
expect(JSON.parse(String(last().init.body)).starts_at === "2026-12-01T00:00:00Z", "a string passes through");
// @ts-expect-error a number is neither a Date nor a string
await api.users.post({ name: "bo", starts_at: 5 });
"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn revives_offset_date_times_to_the_same_instant() {
    exercise(
        "eden-offset",
        r#"const api = createClient("http://x", { fetcher: stub() });
const result = await api.users.get();
if (result.error !== null) throw new Error("expected data");
const instant = Date.UTC(2026, 10, 30, 3, 0, 0);
expect(result.data.created_at.getTime() === instant, `got ${result.data.created_at.getTime()}`);
expect(result.data.history[0]?.at.getTime() === instant, "a Z time is the same instant");
"#,
    );
}

fn stamp() -> Value {
    Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([(
                "at",
                Value::object([
                    ("type", Value::string("string")),
                    ("format", Value::string("date-time")),
                ]),
            )]),
        ),
        ("required", Value::Array(vec![Value::string("at")])),
    ])
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn socket_message_typed_date_is_revived() {
    let mut doc = Document::new(Info::default());
    let mut socket = Operation::default();
    socket.add_response(101, Response::empty("Switching Protocols"));
    socket.set_extension(
        "x-autodoc-websocket",
        Value::object([("send", stamp()), ("receive", stamp())]),
    );
    doc.paths
        .entry("/chat".into())
        .or_default()
        .insert(Method::Get, socket);
    let d = dir("socket-dates");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        r#"import { createClient } from "./api.ts";
const server = Bun.serve({
  port: 0,
  fetch(request, srv) {
    return srv.upgrade(request) ? undefined : new Response("no", { status: 400 });
  },
  websocket: {
    open(ws) {
      ws.send(JSON.stringify({ at: "2026-11-30T10:00:00Z" }));
    },
    message() {},
  },
});
const socket = createClient(`http://127.0.0.1:${server.port}`).chat.subscribe();
const year = await new Promise<number>((resolve, reject) => {
  socket.on("message", (m) => {
    try {
      resolve(m.at.getUTCFullYear());
    } catch (error) {
      reject(error);
    }
  });
});
socket.close();
server.stop(true);
if (year !== 2026) throw new Error(String(year));
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn union_variant_without_date_keeps_its_string() {
    let variant = |kind: &str, at: Value| {
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([
                    ("kind", Value::object([("const", Value::string(kind))])),
                    ("at", at),
                ]),
            ),
            (
                "required",
                Value::Array(vec![Value::string("kind"), Value::string("at")]),
            ),
        ])
    };
    let dated = variant(
        "a",
        Value::object([
            ("type", Value::string("string")),
            ("format", Value::string("date-time")),
        ]),
    );
    let plain = variant("b", Value::object([("type", Value::string("string"))]));
    let mut doc = Document::new(Info::default());
    let mut op = Operation::default();
    op.add_response(
        200,
        Response::with_content(
            "ok",
            "application/json",
            Value::object([("oneOf", Value::Array(vec![dated, plain]))]),
        ),
    );
    doc.paths
        .entry("/event".into())
        .or_default()
        .insert(Method::Get, op);
    let d = dir("union-dates");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        r#"import { createClient } from "./api.ts";
const fetcher = async (): Promise<Response> =>
  new Response(JSON.stringify({ kind: "b", at: "room 1" }), {
    headers: { "content-type": "application/json" },
  });
const { data } = await createClient("http://x", { fetcher }).event.get();
if (data === null) throw new Error("no data");
if (data.kind === "b" && typeof data.at !== "string") throw new Error(`at became ${Object.prototype.toString.call(data.at)}`);
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn socket_message_date_stays_a_string_when_parse_date_is_off() {
    let mut doc = Document::new(Info::default());
    let mut socket = Operation::default();
    socket.add_response(101, Response::empty("Switching Protocols"));
    socket.set_extension(
        "x-autodoc-websocket",
        Value::object([("send", stamp()), ("receive", stamp())]),
    );
    doc.paths
        .entry("/chat".into())
        .or_default()
        .insert(Method::Get, socket);
    let d = dir("socket-dates-off");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        r#"import { createClient } from "./api.ts";
const server = Bun.serve({
  port: 0,
  fetch(request, srv) {
    return srv.upgrade(request) ? undefined : new Response("no", { status: 400 });
  },
  websocket: {
    open(ws) {
      ws.send(JSON.stringify({ at: "2026-11-30T10:00:00Z" }));
    },
    message() {},
  },
});
const socket = createClient(`http://127.0.0.1:${server.port}`, { parseDate: false }).chat.subscribe();
const at = await new Promise<string>((resolve) => socket.on("message", (m) => resolve(m.at)));
socket.close();
server.stop(true);
if (at !== "2026-11-30T10:00:00Z") throw new Error(`at became ${Object.prototype.toString.call(at)}`);
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

fn tagged(kind: &str, at: Value) -> Value {
    Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([
                ("kind", Value::object([("const", Value::string(kind))])),
                ("at", at),
            ]),
        ),
        (
            "required",
            Value::Array(vec![Value::string("kind"), Value::string("at")]),
        ),
    ])
}

fn instant() -> Value {
    Value::object([
        ("type", Value::string("string")),
        ("format", Value::string("date-time")),
    ])
}

fn plain_text() -> Value {
    Value::object([("type", Value::string("string"))])
}

fn event_document(schema: Value) -> Document {
    let mut doc = Document::new(Info::default());
    let mut op = Operation::default();
    op.add_response(
        200,
        Response::with_content("ok", "application/json", schema),
    );
    doc.paths
        .entry("/event".into())
        .or_default()
        .insert(Method::Get, op);
    doc
}

fn event_script(payload: &str, check: &str) -> String {
    format!(
        r#"import {{ createClient }} from "./api.ts";
const fetcher = async (): Promise<Response> =>
  new Response(JSON.stringify({payload}), {{
    headers: {{ "content-type": "application/json" }},
  }});
const {{ data }} = await createClient("http://x", {{ fetcher }}).event.get();
if (data === null) throw new Error("no data");
{check}
"#
    )
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn union_variant_with_date_revives_its_date() {
    let doc = event_document(Value::object([(
        "oneOf",
        Value::Array(vec![tagged("a", instant()), tagged("b", plain_text())]),
    )]));
    let d = dir("union-dated-variant");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#"{ kind: "a", at: "2026-11-30T10:00:00Z" }"#,
            r#"if (data.kind === "a" && data.at.getUTCFullYear() !== 2026) throw new Error("not revived");"#,
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn untagged_variants_that_cannot_be_told_apart_revive_only_shared_dates() {
    let doc = event_document(Value::object([(
        "anyOf",
        Value::Array(vec![
            Value::object([
                ("type", Value::string("object")),
                (
                    "properties",
                    Value::object([("at", instant()), ("shared", instant())]),
                ),
            ]),
            Value::object([
                ("type", Value::string("object")),
                (
                    "properties",
                    Value::object([("at", plain_text()), ("shared", instant())]),
                ),
            ]),
        ]),
    )]));
    let d = dir("union-ambiguous");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#"{ at: "room 1", shared: "2026-11-30T10:00:00Z" }"#,
            r#"if (typeof data.at !== "string") throw new Error(`at became ${Object.prototype.toString.call(data.at)}`);
if (!(data.shared instanceof Date)) throw new Error("shared not revived");"#,
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn one_of_beside_all_of_revives_both() {
    let base = Value::object([
        ("type", Value::string("object")),
        ("properties", Value::object([("created", instant())])),
    ]);
    let doc = event_document(Value::object([
        ("allOf", Value::Array(vec![base])),
        (
            "oneOf",
            Value::Array(vec![tagged("a", instant()), tagged("b", plain_text())]),
        ),
    ]));
    let d = dir("union-all-of");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#"{ kind: "b", at: "room 1", created: "2026-11-30T10:00:00Z" }"#,
            r#"if (!(data.created instanceof Date)) throw new Error("created not revived");
if (typeof data.at !== "string") throw new Error("at became a date");"#,
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn socket_message_type_follows_parse_date() {
    let mut doc = Document::new(Info::default());
    let mut socket = Operation::default();
    socket.add_response(101, Response::empty("Switching Protocols"));
    socket.set_extension(
        "x-autodoc-websocket",
        Value::object([("send", stamp()), ("receive", stamp())]),
    );
    doc.paths
        .entry("/chat".into())
        .or_default()
        .insert(Method::Get, socket);
    let d = dir("socket-dates-types");
    std::fs::write(d.join("api.ts"), typescript_client(&doc)).unwrap();
    std::fs::write(
        d.join("run.ts"),
        r#"import { createClient } from "./api.ts";
createClient("http://x").chat.subscribe().on("message", (m) => {
  const at: Date = m.at;
  void at;
});
createClient("http://x", { parseDate: false }).chat.subscribe().on("message", (m) => {
  const at: string = m.at;
  void at;
});
"#,
    )
    .unwrap();
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let typed = Command::new(tsc)
        .args(STRICT)
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(d).unwrap();
    assert!(
        typed.status.success(),
        "tsc: {}",
        String::from_utf8_lossy(&typed.stdout)
    );
}

fn assert_no_unused_declarations(name: &str, source: &str) {
    let d = dir(name);
    std::fs::write(d.join("api.ts"), source).unwrap();
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let out = Command::new(tsc)
        .args([
            "--strict",
            "--noUnusedLocals",
            "--noUnusedParameters",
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

#[test]
#[ignore = "needs e2e/node_modules; CI's e2e job runs it with --ignored"]
fn runtime_alone_has_no_unused_declarations() {
    let runtime = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/adapters/outbound/typescript/runtime.ts"
    ))
    .unwrap();
    assert_no_unused_declarations("unused-runtime", &runtime);
}

#[test]
#[ignore = "needs e2e/node_modules; CI's e2e job runs it with --ignored"]
fn client_without_sockets_path_params_or_dates_has_no_unused_declarations() {
    let router = ApiRouter::<()>::new().get("/tags", tags);
    assert_no_unused_declarations(
        "unused-plain",
        &typescript_client(&common::document(&router)),
    );
}

#[test]
#[ignore = "needs e2e/node_modules; CI's e2e job runs it with --ignored"]
fn client_with_dates_only_in_a_request_body_has_no_unused_declarations() {
    assert_no_unused_declarations("unused-dates", &typescript_client(&eden_document()));
}

#[derive(Serialize, JsonSchema)]
struct Meeting {
    #[schemars(extend("format" = "date-time"))]
    at: String,
}

#[derive(Serialize, JsonSchema)]
struct Room {
    at: String,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Booking {
    Meeting(Meeting),
    Room(Room),
}

async fn booking() -> Json<Booking> {
    Json(Booking::Room(Room { at: String::new() }))
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn internally_tagged_newtype_variant_revives_its_date() {
    let router = ApiRouter::<()>::new().get("/booking", booking);
    let script = r#"import { createClient } from "./api.ts";
const call = async (body: unknown): Promise<{ at: unknown }> => {
  const fetcher = async (): Promise<Response> =>
    new Response(JSON.stringify(body), { headers: { "content-type": "application/json" } });
  const { data } = await createClient("http://x", { fetcher }).booking.get();
  if (data === null) throw new Error("no data");
  return data;
};
const meeting = await call({ kind: "Meeting", at: "2026-11-30T10:00:00Z" });
if (!(meeting.at instanceof Date)) throw new Error(`Meeting.at typed Date arrived as ${typeof meeting.at}`);
const room = await call({ kind: "Room", at: "2026-11-30T10:00:00Z" });
if (room.at !== "2026-11-30T10:00:00Z") throw new Error(`Room.at typed string arrived as ${Object.prototype.toString.call(room.at)}`);
"#;
    let d = dir("tagged-newtype");
    let (ok, out) = bun(&d, &typescript_client(&common::document(&router)), script);
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn scalar_union_of_date_and_plain_string_keeps_a_plain_string() {
    let doc = event_document(Value::object([(
        "anyOf",
        Value::Array(vec![instant(), plain_text()]),
    )]));
    let d = dir("scalar-union-string");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#""room 1""#,
            r#"if (data !== "room 1") throw new Error(`plain string "room 1" became ${Object.prototype.toString.call(data)} ${String(data)}`);"#,
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn scalar_union_of_date_and_number_still_revives_the_date() {
    let doc = event_document(Value::object([(
        "anyOf",
        Value::Array(vec![
            instant(),
            Value::object([("type", Value::string("number"))]),
        ]),
    )]));
    let d = dir("scalar-union-number");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#""2026-11-30T10:00:00Z""#,
            r"if (!(data instanceof Date)) throw new Error(`date arrived as ${typeof data}`);",
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn ref_with_sibling_dated_property_revives_target_and_sibling() {
    let mut doc = event_document(Value::object([
        ("$ref", Value::string("#/components/schemas/Base")),
        ("properties", Value::object([("ends", instant())])),
        ("required", required(&["ends"])),
    ]));
    doc.components.schemas.insert(
        "Base".into(),
        Value::object([
            ("type", Value::string("object")),
            ("properties", Value::object([("at", instant())])),
            ("required", required(&["at"])),
        ]),
    );
    let d = dir("ref-siblings");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#"{ at: "2026-11-30T10:00:00Z", ends: "2026-12-01T10:00:00Z" }"#,
            r"if (!(data.at instanceof Date)) throw new Error(`at arrived as ${typeof data.at}`);
if (!(data.ends instanceof Date)) throw new Error(`ends arrived as ${typeof data.ends}`);",
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn scalar_union_of_date_and_numeric_constant_still_revives_the_date() {
    let doc = event_document(Value::object([(
        "oneOf",
        Value::Array(vec![instant(), Value::object([("const", Value::UInt(7))])]),
    )]));
    let d = dir("scalar-union-const");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#""2026-11-30T10:00:00Z""#,
            r"if (!(data instanceof Date)) throw new Error(`date arrived as ${typeof data}`);",
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn scalar_union_of_date_and_string_enum_still_revives_the_date() {
    let doc = event_document(Value::object([(
        "anyOf",
        Value::Array(vec![
            instant(),
            Value::object([
                ("type", Value::string("string")),
                ("enum", Value::Array(vec![Value::string("never")])),
            ]),
        ]),
    )]));
    let d = dir("scalar-union-enum");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#""2026-11-30T10:00:00Z""#,
            r"if (!(data instanceof Date)) throw new Error(`date beside enum arrived as ${typeof data}`);",
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn scalar_union_of_date_and_date_shaped_enum_literal_keeps_the_literal_a_string() {
    let doc = event_document(Value::object([(
        "anyOf",
        Value::Array(vec![
            instant(),
            Value::object([
                ("type", Value::string("string")),
                (
                    "enum",
                    Value::Array(vec![Value::string("2000-01-01T00:00:00Z")]),
                ),
            ]),
        ]),
    )]));
    let d = dir("scalar-union-enum-literal");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        &event_script(
            r#""2000-01-01T00:00:00Z""#,
            r#"if (data !== "2000-01-01T00:00:00Z") throw new Error(`listed literal became ${Object.prototype.toString.call(data)}`);"#,
        ),
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn a_date_in_a_later_media_type_is_revived() {
    let message = Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([(
                "message",
                Value::object([("type", Value::string("string"))]),
            )]),
        ),
        ("required", Value::Array(vec![Value::string("message")])),
    ]);
    let problem = Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([(
                "at",
                Value::object([
                    ("type", Value::string("string")),
                    ("format", Value::string("date-time")),
                ]),
            )]),
        ),
        ("required", Value::Array(vec![Value::string("at")])),
    ]);
    let mut response = Response::with_content("bad", "application/json", message);
    response
        .content
        .insert("application/problem+json".into(), MediaType::new(problem));
    let mut operation = Operation::default();
    operation.add_response(400, response);
    let mut doc = Document::new(Info::default());
    doc.paths
        .entry("/thing".into())
        .or_default()
        .insert(Method::Get, operation);
    let d = dir("later-media-dates");
    let (ok, out) = bun(
        &d,
        &typescript_client(&doc),
        r#"import { createClient } from "./api.ts";

const fetcher = async (): Promise<Response> =>
  new Response('{"at":"2026-11-30T03:00:00Z"}', {
    status: 400,
    headers: { "content-type": "application/problem+json" },
  });
const bad = await createClient("http://x", { fetcher }).thing.get();
if (bad.error === null) throw new Error("expected an error");
const value = bad.error.value;
if (!("at" in value)) throw new Error("no at");
const typed: Date = value.at;
if (!(typed instanceof Date)) throw new Error(`typed Date, got ${typeof typed}: ${String(typed)}`);
"#,
    );
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "{out}");
}

#[cfg(feature = "macros")]
mod typed_error_runtime {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum_autodoc::DocError;

    #[derive(Deserialize, Serialize, JsonSchema)]
    struct NewUser {
        name: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct ApiError {
        message: String,
    }

    #[derive(DocError)]
    #[doc_error(body = ApiError)]
    enum CreateUserError {
        /// The name is already taken
        #[doc_error(status = 400)]
        NameTaken,
    }

    impl IntoResponse for CreateUserError {
        fn into_response(self) -> axum::response::Response {
            let body = ApiError {
                message: "name taken".to_string(),
            };
            (StatusCode::BAD_REQUEST, Json(body)).into_response()
        }
    }

    async fn create_user(Json(user): Json<NewUser>) -> Result<Json<NewUser>, CreateUserError> {
        if user.name.is_empty() {
            return Err(CreateUserError::NameTaken);
        }
        Ok(Json(user))
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
    async fn error_value_follows_the_response_media_type() {
        let app = ApiRouter::<()>::new().post("/users", create_user);
        let client = typescript_client(&common::document(&app));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let served = tokio::spawn(async move {
            axum::serve(listener, app.finish(())).await.unwrap();
        });
        let d = dir("error-media");
        let script = r#"import { createClient } from "./api.ts";

const brokenOnce = (): typeof fetch => {
  let broken = false;
  return (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    if (broken) return fetch(input, init);
    broken = true;
    return fetch(input, { ...init, body: "{" });
  }) as typeof fetch;
};
const api = createClient("BASE", { fetcher: brokenOnce() });

const describe = (value: { message: string } | string): string =>
  typeof value === "string" ? `text:${value}` : `json:${value.message}`;

const bad = await api.users.post({ name: "x" });
if (bad.error === null || bad.error.status !== 400) throw new Error("expected a 400");
const acceptsText = (value: string): typeof bad.error.value => value;
acceptsText("text");
const text = describe(bad.error.value);
if (!text.startsWith("text:")) throw new Error(text);

const typed = await api.users.post({ name: "" });
if (typed.error === null || typed.error.status !== 400) throw new Error("expected a 400");
const parsed = describe(typed.error.value);
if (parsed !== "json:name taken") throw new Error(parsed);
"#
        .replace("BASE", &base);
        let run_dir = d.clone();
        let (ok, out) = tokio::task::spawn_blocking(move || bun(&run_dir, &client, &script))
            .await
            .unwrap();
        served.abort();
        let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
        let typed = Command::new(tsc)
            .args(STRICT)
            .current_dir(&d)
            .output()
            .unwrap();
        std::fs::remove_dir_all(d).unwrap();
        assert!(ok, "bun: {out}");
        assert!(
            typed.status.success(),
            "tsc: {}",
            String::from_utf8_lossy(&typed.stdout)
        );
    }
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn proto_date_field_is_revived_as_an_own_property() {
    let mut doc = Document::new(Info::default());
    doc.components.schemas.insert(
        "Holder".into(),
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([("__proto__", timestamp()), ("at", timestamp())]),
            ),
            ("required", required(&["__proto__", "at"])),
        ]),
    );
    let mut get = Operation::default();
    get.add_response(
        200,
        Response::with_content("OK", "application/json", reference("Holder")),
    );
    doc.paths
        .entry("/holder".into())
        .or_default()
        .insert(Method::Get, get);
    let d = dir("proto-revive");
    let script = r#"import { createClient } from "./api.ts";
const body = '{"__proto__":"2026-11-30T03:00:00Z","at":"2026-12-01T00:00:00Z"}';
const fetcher = async () => new Response(body, { headers: { "content-type": "application/json" } });
const api = createClient("http://x", { fetcher: fetcher as unknown as typeof globalThis.fetch });
const result = await api.holder.get();
if (result.error !== null) throw new Error("expected data");
const value: object = result.data;
const own = Object.getOwnPropertyDescriptor(value, "__proto__");
if (!(own?.value instanceof Date)) throw new Error("__proto__ field is not an own Date");
if (Object.getPrototypeOf(value) !== Object.prototype) throw new Error("the prototype was replaced");
if (!(result.data.at instanceof Date)) throw new Error("at is not revived");
const plain = await createClient("http://x", { fetcher: fetcher as unknown as typeof globalThis.fetch, parseDate: false }).holder.get();
if (plain.error !== null) throw new Error("expected data");
if (Object.getOwnPropertyDescriptor(plain.data as object, "__proto__")?.value !== "2026-11-30T03:00:00Z") throw new Error("parseDate false changed the field");
"#;
    let (ok, out) = bun(&d, &typescript_client(&doc), script);
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let typed = Command::new(tsc).args(STRICT).current_dir(&d).output();
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "bun: {out}");
    if let Ok(typed) = typed {
        assert!(
            typed.status.success(),
            "tsc: {}",
            String::from_utf8_lossy(&typed.stdout)
        );
    }
}

fn inherited_name_document(name: &str, schemas: [(&str, Value); 1]) -> Document {
    let mut doc = Document::new(Info::default());
    for (schema_name, schema) in schemas {
        doc.components.schemas.insert(schema_name.into(), schema);
    }
    let mut get = Operation::default();
    get.add_response(
        200,
        Response::with_content("OK", "application/json", reference(name)),
    );
    doc.paths
        .entry("/item".into())
        .or_default()
        .insert(Method::Get, get);
    doc
}

fn run_inherited(name: &str, doc: &Document, body: &str, check: &str) {
    let d = dir(name);
    let script = format!(
        r#"import {{ createClient }} from "./api.ts";
const body = '{body}';
const fetcher = async () => new Response(body, {{ headers: {{ "content-type": "application/json" }} }});
const api = createClient("http://x", {{ fetcher: fetcher as unknown as typeof globalThis.fetch }});
const result = await api.item.get();
if (result.error !== null) throw new Error("expected data");
{check}
"#
    );
    let (ok, out) = bun(&d, &typescript_client(doc), &script);
    let tsc = concat!(env!("CARGO_MANIFEST_DIR"), "/../e2e/node_modules/.bin/tsc");
    let typed = Command::new(tsc).args(STRICT).current_dir(&d).output();
    std::fs::remove_dir_all(d).unwrap();
    assert!(ok, "bun: {out}");
    if let Ok(typed) = typed {
        assert!(
            typed.status.success(),
            "tsc: {}",
            String::from_utf8_lossy(&typed.stdout)
        );
    }
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn absent_optional_field_named_like_an_object_method_is_not_filled_in() {
    let doc = inherited_name_document(
        "Item",
        [(
            "Item",
            Value::object([
                ("type", Value::string("object")),
                (
                    "properties",
                    Value::object([("toString", timestamp()), ("at", timestamp())]),
                ),
                ("required", required(&["at"])),
            ]),
        )],
    );
    run_inherited(
        "inherited-field",
        &doc,
        r#"{"at":"2026-12-01T00:00:00Z"}"#,
        r#"if (Object.hasOwn(result.data as object, "toString")) throw new Error("toString became an own property");
if (!(result.data.at instanceof Date)) throw new Error("at is not revived");"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn present_field_named_like_an_object_method_is_still_revived() {
    let doc = inherited_name_document(
        "Item",
        [(
            "Item",
            Value::object([
                ("type", Value::string("object")),
                (
                    "properties",
                    Value::object([("toString", timestamp()), ("at", timestamp())]),
                ),
                ("required", required(&["at"])),
            ]),
        )],
    );
    run_inherited(
        "inherited-field-present",
        &doc,
        r#"{"toString":"2026-11-30T03:00:00Z","at":"2026-12-01T00:00:00Z"}"#,
        r#"if (!(Object.getOwnPropertyDescriptor(result.data as object, "toString")?.value instanceof Date)) throw new Error("toString is not revived");"#,
    );
}

#[test]
#[ignore = "needs bun and e2e/node_modules; CI's e2e job runs it with --ignored"]
fn variant_told_apart_by_a_key_named_like_an_object_method_is_chosen_by_own_keys() {
    let variant = |key: &str, at: Value| {
        Value::object([
            ("type", Value::string("object")),
            (
                "properties",
                Value::object([
                    (key, Value::object([("type", Value::string("string"))])),
                    ("at", at),
                ]),
            ),
            ("required", required(&[key, "at"])),
        ])
    };
    let doc = inherited_name_document(
        "Item",
        [(
            "Item",
            Value::object([(
                "oneOf",
                Value::Array(vec![
                    variant(
                        "constructor",
                        Value::object([("type", Value::string("string"))]),
                    ),
                    variant("other", timestamp()),
                ]),
            )]),
        )],
    );
    run_inherited(
        "inherited-variant",
        &doc,
        r#"{"other":"x","at":"2026-12-01T00:00:00Z"}"#,
        r#"const data = result.data as { at: unknown };
if (!(data.at instanceof Date)) throw new Error("the other variant's reviver did not run");"#,
    );
}

fn item_document(schema: Value) -> Document {
    let mut doc = Document::new(Info::default());
    doc.components.schemas.insert("Item".into(), schema);
    let mut get = Operation::default();
    get.add_response(
        200,
        Response::with_content("OK", "application/json", reference("Item")),
    );
    doc.paths
        .entry("/item".into())
        .or_default()
        .insert(Method::Get, get);
    doc
}

fn string_schema() -> Value {
    Value::object([("type", Value::string("string"))])
}

fn keyed_variant(key: &str, at: Value) -> Value {
    Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([(key, string_schema()), ("at", at)]),
        ),
        ("required", required(&[key, "at"])),
    ])
}

fn proto_variants_document() -> Document {
    item_document(Value::object([(
        "oneOf",
        Value::Array(vec![
            keyed_variant("__proto__", string_schema()),
            keyed_variant("other", timestamp()),
        ]),
    )]))
}

fn run_item(name: &str, doc: &Document, body: &str, check: &str) -> (bool, String) {
    let d = dir(name);
    let script = format!(
        r#"import {{ createClient }} from "./api.ts";
const body = '{body}';
const fetcher = async () => new Response(body, {{ headers: {{ "content-type": "application/json" }} }});
const api = createClient("http://x", {{ fetcher: fetcher as unknown as typeof globalThis.fetch }});
const result = await api.item.get();
if (result.error !== null) throw new Error("expected data");
{check}
"#
    );
    let outcome = bun(&d, &typescript_client(doc), &script);
    std::fs::remove_dir_all(d).unwrap();
    outcome
}

#[test]
fn proto_variant_key_chooses_the_own_property_variants_helper() {
    let client = typescript_client(&proto_variants_document());
    assert!(client.contains("reviveOwnVariants(["), "{client}");
    assert!(
        client.contains("export const reviveOwnVariants"),
        "{client}"
    );
}

#[test]
#[ignore = "needs bun; CI's e2e job runs it with --ignored"]
fn proto_variant_key_absent_does_not_match() {
    let (ok, out) = run_item(
        "proto-variant",
        &proto_variants_document(),
        r#"{"other":"x","at":"2026-12-01T00:00:00Z"}"#,
        r#"const data = result.data as { at: unknown };
if (!(data.at instanceof Date)) throw new Error("the other variant's reviver did not run");"#,
    );
    assert!(ok, "bun: {out}");
}

#[test]
#[ignore = "needs bun; CI's e2e job runs it with --ignored"]
fn proto_required_field_absent_leaves_no_own_property_and_prototype() {
    let doc = item_document(Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([("__proto__", timestamp()), ("at", timestamp())]),
        ),
        ("required", required(&["__proto__", "at"])),
    ]));
    let (ok, out) = run_item(
        "proto-absent",
        &doc,
        r#"{"at":"2026-12-01T00:00:00Z"}"#,
        r#"const v = result.data as object;
if (Object.hasOwn(v, "__proto__")) throw new Error("own __proto__ created");
if (Object.getPrototypeOf(v) !== Object.prototype) throw new Error("prototype changed");
if (!((result.data as { at: unknown }).at instanceof Date)) throw new Error("at not revived");"#,
    );
    assert!(ok, "bun: {out}");
}

#[test]
fn operation_text_mentioning_revive_own_keeps_runtime_bytes() {
    let mut doc = Document::new(Info::default());
    let mut get = Operation::default();
    get.summary = Some("Lists reviveOwnership records".into());
    get.add_response(
        200,
        Response::with_content("OK", "application/json", string_schema()),
    );
    doc.paths
        .entry("/item".into())
        .or_default()
        .insert(Method::Get, get);
    let client = typescript_client(&doc);
    assert!(client.contains("reviveOwnership"), "summary not emitted");
    assert!(
        !client.contains("export const reviveOwnObject"),
        "runtime_own.ts appended to a client that calls no own-property helper"
    );
}

#[test]
fn only_revived_fields_choose_the_own_property_helper() {
    let doc = item_document(Value::object([
        ("type", Value::string("object")),
        (
            "properties",
            Value::object([("toString", string_schema()), ("at", timestamp())]),
        ),
        ("required", required(&["toString", "at"])),
    ]));
    let client = typescript_client(&doc);
    assert!(
        client.contains("reviveObject({ at: reviveDate })"),
        "{client}"
    );
    assert!(!client.contains("export const reviveOwnObject"), "{client}");
}

fn inherited_stamp() -> Value {
    Value::object([
        ("type", Value::string("object")),
        ("properties", Value::object([("toString", timestamp())])),
    ])
}

fn assert_no_own_runtime(client: &str) {
    assert!(!client.contains("reviveOwnObject({"), "{client}");
    assert!(
        !client.contains("export const reviveOwnObject"),
        "runtime_own.ts appended to a client that calls no own-property helper"
    );
}

#[test]
fn request_only_inherited_date_field_appends_no_own_runtime() {
    let mut doc = Document::new(Info::default());
    doc.components
        .schemas
        .insert("Stamp".into(), inherited_stamp());
    let mut post = Operation::default();
    post.set_request_body("application/json", reference("Stamp"), true);
    post.add_response(
        200,
        Response::with_content("OK", "application/json", string_schema()),
    );
    doc.paths
        .entry("/stamp".into())
        .or_default()
        .insert(Method::Post, post);
    assert_no_own_runtime(&typescript_client(&doc));
}

#[test]
fn unreached_component_appends_no_own_runtime() {
    let mut doc = Document::new(Info::default());
    doc.components
        .schemas
        .insert("Stamp".into(), inherited_stamp());
    let mut get = Operation::default();
    get.add_response(
        200,
        Response::with_content("OK", "application/json", string_schema()),
    );
    doc.paths
        .entry("/item".into())
        .or_default()
        .insert(Method::Get, get);
    assert_no_own_runtime(&typescript_client(&doc));
}

fn inline_response_document(schema: Value) -> Document {
    let mut doc = Document::new(Info::default());
    let mut get = Operation::default();
    get.add_response(
        200,
        Response::with_content("OK", "application/json", schema),
    );
    doc.paths
        .entry("/item".into())
        .or_default()
        .insert(Method::Get, get);
    doc
}

fn socket_receive_document(receive: Value) -> Document {
    let mut doc = Document::new(Info::default());
    let mut socket = Operation::default();
    socket.add_response(101, Response::empty("Switching Protocols"));
    socket.set_extension(
        "x-autodoc-websocket",
        Value::object([("send", string_schema()), ("receive", receive)]),
    );
    doc.paths
        .entry("/chat".into())
        .or_default()
        .insert(Method::Get, socket);
    doc
}

fn array_of(items: Value) -> Value {
    Value::object([("type", Value::string("array")), ("items", items)])
}

fn shadowed_inherited_variants() -> Value {
    Value::object([(
        "oneOf",
        Value::Array(vec![
            array_of(inherited_stamp()),
            array_of(string_schema()),
            timestamp(),
        ]),
    )])
}

#[test]
fn shadowed_variant_with_inherited_date_field_appends_no_own_runtime() {
    let client = typescript_client(&inline_response_document(shadowed_inherited_variants()));
    assert_no_own_runtime(&client);
}

#[test]
fn shadowed_variant_in_a_socket_message_appends_no_own_runtime() {
    let client = typescript_client(&socket_receive_document(shadowed_inherited_variants()));
    assert!(client.contains("config.parseDate === false"), "{client}");
    assert_no_own_runtime(&client);
}

#[test]
fn shadowed_variant_in_a_component_appends_no_own_runtime() {
    let client = typescript_client(&item_document(shadowed_inherited_variants()));
    assert!(client.contains("const revive_Item"), "{client}");
    assert_no_own_runtime(&client);
}

#[test]
fn dropped_other_variants_with_inherited_date_field_append_no_own_runtime() {
    let object_variant = Value::object([
        ("type", Value::string("object")),
        ("properties", Value::object([("at", timestamp())])),
        ("required", required(&["at"])),
    ]);
    let schema = Value::object([(
        "oneOf",
        Value::Array(vec![
            object_variant,
            array_of(inherited_stamp()),
            array_of(string_schema()),
        ]),
    )]);
    assert_no_own_runtime(&typescript_client(&inline_response_document(schema)));
}

#[test]
fn properties_beside_a_non_object_type_append_no_own_runtime() {
    let schema = Value::object([
        ("type", Value::string("string")),
        ("properties", Value::object([("toString", timestamp())])),
    ]);
    assert_no_own_runtime(&typescript_client(&inline_response_document(schema)));
}

fn assert_own_calls_have_their_runtime(name: &str, client: &str, expected: bool) {
    let calls = client.contains("reviveOwnObject({") || client.contains("reviveOwnVariants([");
    assert_eq!(calls, expected, "{name} calls an own helper: {client}");
    for helper in ["reviveOwnObject", "reviveOwnVariants"] {
        assert_eq!(
            client.contains(&format!("export const {helper}")),
            expected,
            "{name} {helper} runtime: {client}"
        );
    }
}

#[test]
fn every_written_own_call_has_its_runtime() {
    let stamp_reference = Value::object([
        ("type", Value::string("object")),
        ("properties", Value::object([("inner", reference("Stamp"))])),
        ("required", required(&["inner"])),
    ]);
    let mut nested = item_document(stamp_reference);
    nested
        .components
        .schemas
        .insert("Stamp".into(), inherited_stamp());
    let record = Value::object([
        ("type", Value::string("object")),
        ("additionalProperties", inherited_stamp()),
    ]);
    let tuple = Value::object([
        ("type", Value::string("array")),
        (
            "prefixItems",
            Value::Array(vec![inherited_stamp(), string_schema()]),
        ),
    ]);
    let all_of = Value::object([("allOf", Value::Array(vec![inherited_stamp()]))]);
    let cases = [
        ("component", item_document(inherited_stamp()), true),
        ("nested component", nested, true),
        ("inline", inline_response_document(inherited_stamp()), true),
        ("record", inline_response_document(record), true),
        ("tuple", inline_response_document(tuple), true),
        ("allOf", inline_response_document(all_of), true),
        ("socket", socket_receive_document(inherited_stamp()), true),
        ("proto variants", proto_variants_document(), true),
        (
            "shadowed",
            inline_response_document(shadowed_inherited_variants()),
            false,
        ),
        (
            "plain dates",
            inline_response_document(array_of(timestamp())),
            false,
        ),
    ];
    for (name, doc, expected) in cases {
        assert_own_calls_have_their_runtime(name, &typescript_client(&doc), expected);
    }
}
