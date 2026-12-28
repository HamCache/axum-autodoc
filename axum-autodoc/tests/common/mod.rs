#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tower::ServiceExt;

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct User {
    pub name: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct ApiError {
    pub message: String,
}

pub fn user() -> axum::Json<User> {
    axum::Json(User {
        name: "ann".to_string(),
    })
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }
}

pub async fn send(app: &Router, request: Request<Body>) -> Reply {
    let serves_document =
        request.method() == Method::GET && request.uri().path() == "/openapi/json";
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    #[cfg(not(autodoc_disabled))]
    if serves_document && status == StatusCode::OK {
        compat::pin_served(&body);
    }
    #[cfg(autodoc_disabled)]
    let _ = serves_document;
    Reply {
        status,
        headers,
        body,
    }
}

#[cfg(not(autodoc_disabled))]
pub fn document<S: Clone + Send + Sync + 'static>(
    router: &axum_autodoc::ApiRouter<S>,
) -> axum_autodoc::openapi::Document {
    pinned(router.document())
}

#[cfg(not(autodoc_disabled))]
pub fn document_written_as<S: Clone + Send + Sync + 'static>(
    router: &axum_autodoc::ApiRouter<S>,
    version: &str,
) -> axum_autodoc::openapi::Document {
    let mut document = router.document();
    document.openapi = version.to_string();
    pinned(document)
}

#[cfg(not(autodoc_disabled))]
fn pinned(document: axum_autodoc::openapi::Document) -> axum_autodoc::openapi::Document {
    #[cfg(feature = "ts")]
    pin_typescript_client(&document);
    compat::pin_document(&serde_json::to_string(&document).unwrap());
    document
}

#[cfg(not(autodoc_disabled))]
#[allow(unused_imports)]
pub use compat::pin_text;

pub trait PinDocument: Sized {
    fn pinned(self) -> Self;
}

impl<S: Clone + Send + Sync + 'static> PinDocument for axum_autodoc::ApiRouter<S> {
    fn pinned(self) -> Self {
        #[cfg(not(autodoc_disabled))]
        document(&self);
        self
    }
}

pub async fn get(app: &Router, uri: &str) -> Reply {
    send(app, Request::get(uri).body(Body::empty()).unwrap()).await
}

pub async fn post_json(app: &Router, uri: &str, body: &str) -> Reply {
    let request = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(app, request).await
}

pub async fn spec(app: &Router) -> Value {
    let reply = get(app, "/openapi/json").await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()
}

pub fn status_codes(operation: &Value) -> Vec<String> {
    operation["responses"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

#[cfg(not(autodoc_disabled))]
mod compat {
    use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
    use serde::ser::Serialize;
    use serde_json::value::RawValue;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::fmt::{self, Write as _};
    use std::fs::OpenOptions;
    use std::io::{Read, Seek, SeekFrom, Write as _};
    use std::path::PathBuf;
    use std::sync::OnceLock;

    const CAPTURE: &str = "AXUM_AUTODOC_CAPTURE_COMPAT";
    const RECAPTURE: &str = "AXUM_AUTODOC_RECAPTURE_COMPAT";

    enum Node {
        Scalar(String),
        List(Vec<Node>),
        Map(Vec<(String, Node)>),
    }

    fn scalar<T: Serialize>(value: T) -> Node {
        Node::Scalar(serde_json::to_string(&value).unwrap())
    }

    struct NodeVisitor;

    impl<'de> Visitor<'de> for NodeVisitor {
        type Value = Node;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("any JSON value")
        }

        fn visit_bool<E: de::Error>(self, value: bool) -> Result<Node, E> {
            Ok(scalar(value))
        }

        fn visit_i64<E: de::Error>(self, value: i64) -> Result<Node, E> {
            Ok(scalar(value))
        }

        fn visit_u64<E: de::Error>(self, value: u64) -> Result<Node, E> {
            Ok(scalar(value))
        }

        fn visit_f64<E: de::Error>(self, value: f64) -> Result<Node, E> {
            Ok(scalar(value))
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Node, E> {
            Ok(scalar(value))
        }

        fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
            Ok(Node::Scalar("null".to_string()))
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Node, A::Error> {
            let mut items = Vec::new();
            while let Some(item) = seq.next_element()? {
                items.push(item);
            }
            Ok(Node::List(items))
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Node, A::Error> {
            let mut entries = Vec::new();
            while let Some(entry) = map.next_entry()? {
                entries.push(entry);
            }
            Ok(Node::Map(entries))
        }
    }

    impl<'de> Deserialize<'de> for Node {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Node, D::Error> {
            deserializer.deserialize_any(NodeVisitor)
        }
    }

    impl Node {
        fn parse(text: &str) -> Node {
            serde_json::from_str(text).unwrap()
        }

        fn render(&self) -> String {
            let mut out = String::new();
            self.write(0, &mut out);
            out.push('\n');
            out
        }

        fn write(&self, depth: usize, out: &mut String) {
            let inner = "  ".repeat(depth + 1);
            match self {
                Node::Scalar(text) => out.push_str(text),
                Node::List(items) if items.is_empty() => out.push_str("[]"),
                Node::Map(entries) if entries.is_empty() => out.push_str("{}"),
                Node::List(items) => {
                    out.push_str("[\n");
                    for (index, item) in items.iter().enumerate() {
                        out.push_str(&inner);
                        item.write(depth + 1, out);
                        out.push_str(if index + 1 < items.len() { ",\n" } else { "\n" });
                    }
                    let _ = write!(out, "{}]", "  ".repeat(depth));
                }
                Node::Map(entries) => {
                    out.push_str("{\n");
                    for (index, (key, value)) in entries.iter().enumerate() {
                        let _ = write!(out, "{inner}{}: ", serde_json::to_string(key).unwrap());
                        value.write(depth + 1, out);
                        out.push_str(if index + 1 < entries.len() {
                            ",\n"
                        } else {
                            "\n"
                        });
                    }
                    let _ = write!(out, "{}}}", "  ".repeat(depth));
                }
            }
        }

        fn brief(&self) -> String {
            match self {
                Node::Scalar(text) => text.clone(),
                Node::List(items) => format!("an array of {}", items.len()),
                Node::Map(entries) => format!("an object of {} keys", entries.len()),
            }
        }
    }

    fn pointer_segment(key: &str) -> String {
        key.replace('~', "~0").replace('/', "~1")
    }

    fn first_difference(fixture: &Node, actual: &Node, pointer: &str) -> Option<String> {
        match (fixture, actual) {
            (Node::Scalar(left), Node::Scalar(right)) if left == right => None,
            (Node::List(left), Node::List(right)) => {
                for (index, (a, b)) in left.iter().zip(right).enumerate() {
                    if let Some(found) = first_difference(a, b, &format!("{pointer}/{index}")) {
                        return Some(found);
                    }
                }
                (left.len() != right.len()).then(|| {
                    format!(
                        "{pointer}: the fixture has {} items, the document {}",
                        left.len(),
                        right.len()
                    )
                })
            }
            (Node::Map(left), Node::Map(right)) => {
                for (position, (a, b)) in left.iter().zip(right).enumerate() {
                    if a.0 != b.0 {
                        let place = if pointer.is_empty() { "/" } else { pointer };
                        return Some(format!(
                            "{place}: key {position} is `{}` in the fixture and `{}` in the document",
                            a.0, b.0
                        ));
                    }
                    let child = format!("{pointer}/{}", pointer_segment(&a.0));
                    if let Some(found) = first_difference(&a.1, &b.1, &child) {
                        return Some(found);
                    }
                }
                (left.len() != right.len()).then(|| {
                    let place = if pointer.is_empty() { "/" } else { pointer };
                    format!(
                        "{place}: the fixture has {} keys, the document {}",
                        left.len(),
                        right.len()
                    )
                })
            }
            _ => Some(format!(
                "{}: the fixture has {}, the document {}",
                if pointer.is_empty() { "/" } else { pointer },
                fixture.brief(),
                actual.brief()
            )),
        }
    }

    thread_local! {
        static COUNTS: RefCell<HashMap<&'static str, u32>> = RefCell::new(HashMap::new());
    }

    fn entry_name(kind: &'static str) -> String {
        let thread = std::thread::current();
        let name = match thread.name() {
            None => panic!(
                "document compat: a {kind} was pinned on an unnamed thread; pin it on the test's \
                 own thread, which names the fixture"
            ),
            Some("tokio-rt-worker" | "tokio-runtime-worker") => panic!(
                "document compat: a {kind} was pinned on a tokio runtime worker thread; pin it on \
                 the test's own thread, which names the fixture"
            ),
            Some(name) => name.replace("::", "."),
        };
        let count = COUNTS.with(|counts| {
            let mut counts = counts.borrow_mut();
            let count = counts.entry(kind).or_insert(0);
            let current = *count;
            *count += 1;
            current
        });
        format!("{name}.{kind}.{count}")
    }

    fn fixture_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(shown_file())
    }

    fn shown_file() -> String {
        format!("tests/fixtures/compat/{}.json", env!("CARGO_CRATE_NAME"))
    }

    struct Entries(Vec<(String, Box<RawValue>)>);

    struct EntriesVisitor;

    impl<'de> Visitor<'de> for EntriesVisitor {
        type Value = Entries;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object of pinned documents")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
            let mut entries: Vec<(String, Box<RawValue>)> = Vec::new();
            while let Some((name, value)) = map.next_entry::<String, Box<RawValue>>()? {
                if entries.iter().any(|(known, _)| *known == name) {
                    return Err(de::Error::custom(format!("entry `{name}` appears twice")));
                }
                entries.push((name, value));
            }
            Ok(Entries(entries))
        }
    }

    impl<'de> Deserialize<'de> for Entries {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Entries, D::Error> {
            deserializer.deserialize_map(EntriesVisitor)
        }
    }

    impl Entries {
        fn parse(text: &str) -> Entries {
            serde_json::from_str(text).unwrap_or_else(|error| {
                panic!(
                    "document compat: fixture {} is not valid: {error}",
                    shown_file()
                )
            })
        }

        fn get(&self, name: &str) -> Option<&str> {
            self.0
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, value)| value.get())
        }

        fn set(&mut self, name: String, nested: &str) {
            let value = RawValue::from_string(nested.to_string()).unwrap();
            match self.0.iter_mut().find(|(known, _)| *known == name) {
                Some(entry) => entry.1 = value,
                None => self.0.push((name, value)),
            }
        }

        fn render(&mut self) -> String {
            self.0.sort_by(|a, b| order(&a.0).cmp(&order(&b.0)));
            let mut out = String::from("{\n");
            for (index, (name, value)) in self.0.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                let _ = write!(
                    out,
                    "  {}: {}",
                    serde_json::to_string(name).unwrap(),
                    value.get()
                );
            }
            out.push_str("\n}\n");
            out
        }
    }

    fn order(name: &str) -> (&str, &str, u64) {
        let mut parts = name.rsplitn(3, '.');
        let count = parts.next().unwrap_or_default();
        let kind = parts.next().unwrap_or_default();
        let test = parts.next().unwrap_or_default();
        (test, kind, count.parse().unwrap_or(u64::MAX))
    }

    fn nested(rendered: &str) -> String {
        rendered
            .strip_suffix('\n')
            .unwrap_or(rendered)
            .replace('\n', "\n  ")
    }

    fn stored() -> Option<&'static Entries> {
        static STORED: OnceLock<Option<Entries>> = OnceLock::new();
        STORED
            .get_or_init(|| {
                std::fs::read_to_string(fixture_file())
                    .ok()
                    .map(|text| Entries::parse(&text))
            })
            .as_ref()
    }

    fn capture(name: &str, nested: &str, overwrite: bool) -> Option<String> {
        let path = fixture_file();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .unwrap();
        file.lock().unwrap();
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        let mut entries = if text.is_empty() {
            Entries(Vec::new())
        } else {
            Entries::parse(&text)
        };
        if !overwrite && let Some(stored) = entries.get(name) {
            return Some(stored.to_string());
        }
        entries.set(name.to_string(), nested);
        let rendered = entries.render();
        file.set_len(0).unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        file.write_all(rendered.as_bytes()).unwrap();
        None
    }

    pub fn pin_document(text: &str) {
        pin("document", text);
    }

    pub fn pin_text(text: &str) {
        pin("served", text);
    }

    fn pin(kind: &'static str, text: &str) {
        let rendered = nested(&Node::parse(text).render());
        let name = entry_name(kind);
        let recapture = std::env::var_os(RECAPTURE).is_some();
        let stored = if recapture || std::env::var_os(CAPTURE).is_some() {
            match capture(&name, &rendered, recapture) {
                None => return,
                Some(stored) => stored,
            }
        } else {
            match stored().and_then(|entries| entries.get(&name)) {
                Some(stored) => stored.to_string(),
                None => panic!(
                    "document compat: fixture {} entry {name} is missing; write it with \
                     {CAPTURE}=1 cargo test -p axum-autodoc --all-features --test {}, which \
                     writes only missing fixtures and leaves every existing one as it is",
                    shown_file(),
                    env!("CARGO_CRATE_NAME")
                ),
            }
        };
        if stored == rendered {
            return;
        }
        let difference = first_difference(&Node::parse(&stored), &Node::parse(&rendered), "")
            .unwrap_or_else(|| "same values, different key order or formatting".to_string());
        panic!(
            "document compat: fixture {} entry {name} differs at JSON pointer {difference}",
            shown_file()
        );
    }

    pub fn pin_served(body: &str) {
        let is_document = matches!(
            serde_json::from_str::<Node>(body),
            Ok(Node::Map(entries))
                if entries.iter().any(|(key, _)| key == "openapi")
                    && entries.iter().any(|(key, _)| key == "paths")
        );
        if is_document {
            pin_text(body);
        }
    }
}

#[cfg(all(feature = "ts", not(autodoc_disabled)))]
fn pin_typescript_client(document: &axum_autodoc::openapi::Document) {
    const RUNTIME: &str = include_str!("../../src/adapters/outbound/typescript/runtime.ts");
    const INHERITED: &[&str] = &[
        "constructor",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "toString",
        "valueOf",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
        "__proto__",
    ];
    let client = axum_autodoc::typescript_client(document);
    let text = serde_json::to_string(document).unwrap();
    let carries_inherited_name = INHERITED
        .iter()
        .any(|name| text.contains(&format!("\"{name}\"")));
    if carries_inherited_name {
        return;
    }
    assert!(
        client.contains(&format!("{RUNTIME}\n")),
        "the client's runtime part differs from the one every client carried before"
    );
    assert!(
        !client.contains("export const reviveOwnObject")
            && !client.contains("export const reviveOwnVariants")
            && !client.contains("reviveOwnObject({")
            && !client.contains("reviveOwnVariants(["),
        "a document with no inherited name got an own-property helper"
    );
}
