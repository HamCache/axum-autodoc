---
title: "Test axum routes in memory without a server"
description: "ApiRouter::test_client calls axum routes in memory, with no port, server or HTTP library, checks each status against the document and, with check_bodies, each JSON body against its schema."
---

# Testing

With the `test-client` feature, `ApiRouter::test_client(state)` returns a client that calls your routes in memory. No port, no server, no HTTP library.

```toml
[dev-dependencies]
axum-autodoc = { version = "0.4", features = ["test-client"] }
```

## Call a route

Call `test_client` on the router before `finish`, with the state the router needs:

```rust
fn client() -> TestClient {
    let state = AppState::new(
        UserService::new(Arc::new(InMemoryUserRepo::default())),
        JwtKeys::hs256(b"test-secret").unwrap(),
    );
    api(None).test_client(state)
}
```

```rust
#[tokio::test]
async fn creates_and_finds_a_user() {
    let client = client();

    let created = client
        .post("/users")
        .json(&json!({ "name": "Ann", "email": "ann@example.com" }))
        .send()
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let id = created.json::<Value>()["id"].as_str().unwrap().to_string();

    let found = client.get(&format!("/users/{id}")).send().await;
    assert_eq!(found.status(), StatusCode::OK);
    assert_eq!(found.json::<Value>()["email"], "ann@example.com");
}
```

`get`, `post`, `put`, `patch`, `delete`, `head` and `options` start a request, and `request(method, path)` takes any method. A request has these builders:

| Builder                 | Sends                                                   |
| ----------------------- | ------------------------------------------------------- |
| `json(&value)`          | a JSON body                                             |
| `form(&value)`          | an `application/x-www-form-urlencoded` body             |
| `text(..)`, `bytes(..)` | a plain body                                            |
| `query(&value)`         | the value as query parameters, appended to the path     |
| `header(name, value)`   | a header                                                |
| `bearer(token)`         | `Authorization: Bearer ..`                              |

`send().await` answers with a `TestResponse`: `status()`, `header(name)`, `headers()`, `text()`, `bytes()` and `json::<T>()`.

## Every status is checked

The client knows what the router documents. If a route answers with a status its operation does not list, `send` panics and names the route, so a handler that starts returning a new status fails the test until the documentation says so:

```rust
#[tokio::test]
async fn deleting_needs_a_token() {
    let client = client();
    let path = "/users/6f0c6d6e-0000-4000-8000-000000000000";

    assert_eq!(
        client.delete(path).send().await.status(),
        StatusCode::UNAUTHORIZED
    );

    let token = client
        .post("/auth/token")
        .json(&json!({ "name": "admin" }))
        .send()
        .await
        .json::<Value>()["token"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        client.delete(path).bearer(&token).send().await.status(),
        StatusCode::NOT_FOUND
    );
}
```

A route that is not in the document, such as a hidden one, and an operation that documents no responses are not checked. A `default` response accepts any status. Call `unchecked()` on the client to turn the check off.

## Check the bodies too

A status check does not notice a body that changed. That happens when the document and the body do not come from the same type:

- a [`Documented`](/guide/custom-extractors) response, where you name the documented type yourself,
- a body type named in [`#[api(response(..))]`](/guide/route-details) on a handler that returns `impl IntoResponse`,
- a `DocOutput`, a `Serialize` or a schema you wrote by hand.

`check_bodies()` compares each JSON body with the schema your types give for it.

**1. Turn on the feature.** It is separate from `test-client`, which it includes, because it compiles a JSON Schema validator. Keep it under `[dev-dependencies]`, so your service does not carry it. The code below also uses these crates:

```toml
[dependencies]
axum = "0.8"
axum-autodoc = "0.4"
schemars = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
axum-autodoc = { version = "0.4", features = ["check-bodies"] }
```

**2. Call it on the client.** The code fits in `src/main.rs` above your `main`, or in `src/lib.rs`. In this app `find_user` returns the documented type, and `legacy_user` promises a `User` but passes on what an older service sent:

```rust
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, Documented};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
}

async fn find_user(Path(id): Path<u32>) -> Json<User> {
    Json(User {
        id,
        name: "Ann".to_string(),
    })
}

async fn legacy_user(Path(id): Path<u32>) -> Documented<Response, Json<User>> {
    let from_the_old_service = json!({ "id": id, "full_name": "Ann" });
    Documented::new(Json(from_the_old_service).into_response())
}

fn app() -> ApiRouter {
    ApiRouter::new()
        .get("/users/{id}", find_user)
        .get("/legacy/users/{id}", legacy_user)
}

#[tokio::test]
async fn users_match_the_document() {
    let client = app().test_client(()).check_bodies();

    let found = client.get("/users/7").send().await;
    assert_eq!(found.status(), StatusCode::OK);
}
```

**3. Read the message.** Run `cargo test`: the test above passes. Change its path to `/legacy/users/7` and run it again. That request makes `send` panic, so the test fails with the route, the documented entry, each place that is wrong and the body:

```text
response body of GET /legacy/users/7 does not match the schema documented for status 200, application/json:
  at the root: "name" is a required property
body: {"full_name":"Ann","id":7}
```

A place inside the body is a JSON pointer: `at /items/0/name` is the `name` of the first element of `items`. The message shows the first 10 places, then `and 3 more` for the rest, and the first 1,000 bytes of the body. A wrong value that is long is written as `value`, because the body below has it.

A place can also say that a value `is not valid under any of the schemas listed in the 'anyOf' keyword`. The type there allows several shapes, such as an untagged enum, and the value is not close enough to one of them to say which was meant. Compare the value with each variant of the type.

**4. Fix the side that is wrong.** If clients rely on the body, change the documented type. If the document is right, change the handler. To see both requests run, from a clone of the [repository](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/check_bodies.rs):

```sh
cargo run -p axum-autodoc --example check_bodies --features check-bodies
```

### What is checked

| The response                                                                             | Checked |
| ---------------------------------------------------------------------------------------- | ------- |
| `content-type` is `application/json` or ends in `+json`, and the operation documents that type for the status | yes, against that schema. When two documented types differ only in a parameter, such as `v=1`, the one with the same parameter is used, and if none has it the body must match one of them |
| the status has no entry of its own, and the operation has a `default` response with that type | yes, against the schema of `default` |
| a type the operation does not document for the status, such as JSON where the document says `text/plain` | no |
| a stream, such as `text/event-stream` or `application/jsonl`, and any other type that is not JSON | no |
| a body with no `content-type` header, or a compressed one (a `content-encoding` other than `identity`) | no |
| an empty body of a `HEAD` request or a `204`, `205` or `304` answer                      | no |
| a route that is not in the document, such as a hidden one                                | no |

This fails, and you may not expect it:

- **A field that is left out because it is empty.** An `Option<T>` field is required in a response and its value may be `null`, because that is what serde writes. A body you build by hand must have `"nick": null`, not leave `nick` out. If the field is meant to be left out, put `#[serde(skip_serializing_if = "Option::is_none")]` on it, and the schema marks it optional.

These pass, because the schema allows them:

- **A field the schema does not name.** Put `#[serde(deny_unknown_fields)]` on the type to refuse extra fields. The schema then says so to your clients too. serde applies the same rule when it reads the type, so a request body of that type is refused when it has an extra field.
- **A body that fits any one of several documented types.** When a handler documents two types for one status, such as its own error and the crate's `400`, the body needs to match one of them.
- **A string that does not fit its `format`.** JSON Schema treats `format`, such as `email` or `date-time`, as a note. A `pattern`, a length or a range is checked.

The schema is the one your types give, whichever OpenAPI version you serve. A change you make in [`OpenApi::transform`](/guide/documentation-page) is not part of it.

`unchecked()` turns this check off together with the status check, whichever you call first. For one route that you cannot fix yet, keep a second client: `let loose = client.clone().unchecked();`.

### When the message is another one

- **`is not JSON`**: the `content-type` says JSON, but the body does not parse. The parser's reason follows, then the body. An empty body shows as `(empty)`.
- **`cannot check the response body`**: the documented schema itself cannot be used, for example because of a `pattern` that is not a valid regular expression or a `$ref` to another site. The validator never goes to the network. Fix the schema, or call that route with the `unchecked()` client.

::: warning The body is printed
The message holds up to 1,000 bytes of the response body, so it lands in your CI log. Use made-up data in these tests, not a copy of production.
:::

## Panics, headers and the disabled build

The client panics instead of returning an error, since it is for tests.

::: tip Headers and cookies
Set them with `header`, as the example does for the session routes:

```rust
#[tokio::test]
async fn reads_the_session_from_headers_and_cookies() {
    let reply = client()
        .get("/session")
        .header("x-request-id", "req-12345")
        .header("cookie", "sid=abcdef123; theme=2")
        .send()
        .await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.json::<Value>()["sid"], "abcdef123");
    assert_eq!(reply.json::<Value>()["request_id"], "req-12345");
}
```
:::

::: info Compiled out
With `AXUM_AUTODOC_ENABLED=false` there is no document to check against, so the client calls the router and skips the status check and the body check.
:::
