---
title: "Quick start: add OpenAPI docs to an axum app"
description: "Add axum-autodoc to an axum project, write plain handlers and get a Scalar docs page, an OpenAPI document and a TypeScript client in a few minutes."
---

# Quick start

To document an axum API with axum-autodoc, add the crate, write plain handlers and build an `ApiRouter`; the docs page, the OpenAPI document and the TypeScript client are served on the first run. They are served in release builds too, so read [Production](/guide/production) before you deploy.

Already have an axum app? [Add it to an existing app](/guide/existing-app) keeps your `Router` and documents it route by route.

## Install

::: code-group

```toml [Cargo.toml]
[dependencies]
axum = "0.8"
axum-autodoc = "0.4"
schemars = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

```sh [cargo add]
cargo add axum-autodoc schemars
cargo add axum
cargo add tokio --features full
cargo add serde --features derive
```

:::

`schemars` derives the schemas in your own crate. Add `garde` and the `garde` and `jwt` features of `axum-autodoc` when you want validation rules and `Auth<C>`; the larger program below uses them:

::: code-group

```toml [Cargo.toml]
[dependencies]
axum-autodoc = { version = "0.4", features = ["garde", "jwt"] }
garde = { version = "0.23", features = ["derive", "email"] }
```

```sh [cargo add]
cargo add axum-autodoc --features garde,jwt
cargo add garde@0.23 --features derive,email
```

:::

Enable the `garde` features your rules use (`email`, `url`, `pattern`, …).

| Feature  | Default | Adds                                                |
| -------- | :-----: | --------------------------------------------------- |
| `macros` |   yes   | `#[api]`, `#[api_impl]` and `#[derive(DocError)]`   |
| `ts`     |   yes   | TypeScript client at `/client.ts` and `export_ts`   |
| `garde`  |         | `Body<T>`, `Query<T>`, `Params<T>`, `Headers<T>` and `Cookies<T>` with validation |
| `validator` |      | the same extractors in `with_validator`, for types that use the `validator` crate |
| `jwt`    |         | `Auth<C>` bearer extractor and `JwtKeys`            |
| `multipart` |      | `Upload<T>` and `File` (adds `garde`)               |
| `sse`    |         | `EventStream<T>` for server-sent events             |
| `ws`     |         | `Socket<In, Out>` for typed WebSockets              |
| `test-client` |    | `ApiRouter::test_client` for in-memory tests        |
| `check-bodies` |   | `TestClient::check_bodies`, which checks JSON bodies against the document (adds `test-client`) |
| `extra`  |         | documents axum-extra 0.12 types                     |

Supported: axum 0.8.4 or later 0.8, axum-extra 0.12 behind `extra`, Rust 1.89 or later, and an OpenAPI 3.2.0 document (3.1 and 3.0 with `.spec_version(..)`). See [Compatibility](./compatibility).

### A slimmer build

`default-features = false` leaves out `macros` and `ts`. Without `ts` there is no `/client.ts` route (it answers `404`), `typescript_client` does not exist, and `export_ts(..)` fails when the router is finished in a debug build or with `.export_in_release(true)`: `try_finish` returns `FinishError::Export` ("no client renderer is configured") and `finish` prints it. A release build without `export_in_release` skips the export silently. The docs page and the document are served as before. Without `macros`, `#[api]`, `#[api_impl]` and `#[derive(DocError)]` do not exist; the same details are given with [`Detail`](/guide/route-details#detail) and a hand-written [`DocError`](/guide/custom-extractors).

```toml
axum-autodoc = { version = "0.4", default-features = false }
```

## The smallest program

Two plain handlers, no annotations, no configuration. This is [`examples/hello.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/hello.rs), which CI runs:

```rust
use axum::{Json, extract::Path};
use axum_autodoc::ApiRouter;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: &'static str,
}

async fn list_users() -> Json<Vec<User>> {
    Json(vec![User { id: 1, name: "Ann" }])
}

async fn get_user(Path(id): Path<u32>) -> Json<User> {
    Json(User { id, name: "Ann" })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = ApiRouter::new()
        .get("/users", list_users)
        .get("/users/{id}", get_user)
        .finish(());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

Run it from the repository root and open `http://localhost:3000/openapi`:

```sh
cargo run -p axum-autodoc --example hello
```

`finish(())` gives the router its state (none here) and adds three routes: the reference page at `/openapi`, the document at `/openapi/json` and the TypeScript client at `/client.ts`. With no `.openapi(..)` the document is titled "API" at version "1.0.0"; the next sections set both. The page lists both routes with their parameters and response shapes, read from the handler signatures.

## A service with validation and auth

The rest of this page grows that program with what a real service has: validated requests, a bearer token, summaries and a tag. The code is [`examples/readme.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/readme.rs).

### Describe your types

Derive `JsonSchema` next to `Serialize` and `Deserialize`. Request types also derive `Validate`.

```rust
#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
    nickname: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[garde(length(min = 1, max = 50))]
    name: String,
    #[garde(email)]
    email: String,
}
```

### Write handlers

Handlers are plain async functions. `#[api]` is optional and only adds what cannot be inferred.

```rust
#[api(tag = "Users", summary = "List users", description = "Newest first")]
async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}

#[api(summary = "Find a user")]
async fn find_user(Path(id): Path<u32>) -> Result<Json<User>, FindUserError> {
    match id {
        0 => Err(FindUserError::NotFound(id)),
        id => Ok(Json(User {
            id,
            name: "Ann".to_string(),
            nickname: None,
        })),
    }
}

#[api(summary = "Create a user")]
async fn create_user(Auth(_claims): Auth<Claims>, Body(body): Body<NewUser>) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
        nickname: Some(body.email),
    })
}
```

### Build the router

`ApiRouter` has the same shape as `axum::Router`, plus `.openapi(..)` and Elysia-style `group`. The example builds it in a function, `app()`, so a test can call it too, and `main` binds the same router:

```rust
fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let state = AppState {
        jwt: JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
            validation.set_audience(&["user-api"]);
            validation.set_issuer(&["https://auth.example.com"]);
        }),
        api_key: ExpectedApiKey(
            std::env::var("API_KEY").map_err(|_| "set API_KEY to the key clients must send")?,
        ),
    };

    Ok(ApiRouter::new()
        .openapi(openapi())
        .group("/users", |users| {
            users
                .tag("Users")
                .get("/", list_users)
                .post("/", create_user)
                .get("/{id}", find_user)
        })
        .try_finish(state)?)
}
```

`state` is the value your handlers read with `State` or `FromRef`; here it holds the JWT keys and the expected API key. `AppState` is defined in [`examples/readme.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/readme.rs#L53-L68) and `ExpectedApiKey` in [`examples/readme.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/readme.rs#L163), and the keys are explained in [Authentication](/guide/auth#keys-in-state). `main` binds the router:

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

`openapi()` returns the configuration. A minimal one is just a title and version; see [Documentation page](./documentation-page) for everything else.

```rust
fn openapi() -> OpenApi {
    OpenApi::new()
        .title("User API")
        .version("1.2.0")
}
```

### Open the docs

Run the `readme` example from the repository root and open `http://localhost:3001/openapi`. It reads `API_KEY` for its API-key route, so the command sets one:

```bash
API_KEY=dev cargo run -p axum-autodoc --example readme --features garde,jwt
```

The raw document is at `/openapi/json` and the TypeScript client at `/client.ts`. Every example opens with a `// Run:` line giving its command; [Examples](/guide/examples) lists them all.

## Finishing the router

| Method              | Returns                                    | When to use                                              |
| ------------------- | ------------------------------------------ | -------------------------------------------------------- |
| `finish(state)`     | `axum::Router`                             | A document that cannot be serialized, a failed `export_ts` or `export_spec`, a route conflict and a [webhook](/guide/webhooks) name used twice are printed to stderr and the server starts anyway (without docs routes when the document could not be serialized). |
| `try_finish(state)` | `Result<Router, error::FinishError>`       | The build should stop on any of those, returned as `FinishError::Serialize`, `Export`, `RouteConflict` or `WebhookConflict`. |
| `document()`        | `openapi::Document`                        | You only need the document, for a test or a CLI.         |

`typescript_client(&document)` renders the client from a document you already have:

```rust
let document = router().document();
let client = axum_autodoc::typescript_client(&document);
```

`document()` and `typescript_client` read the generated document, so they are not in the build with the documentation switched off ([Compile-time switch](/guide/compile-time-switch)).

## A complete service

[`examples/users`](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples/users) is a full hexagonal service built the same way: domain, use cases with typed errors, an in-memory repository, validated DTOs, JWT auth and an exported client.

```sh
cargo run -p axum-autodoc --example users --all-features
open http://localhost:3000/openapi
```

It reads four environment variables, each optional:

| Variable          | Default      | Sets                                                                 |
| ----------------- | ------------ | -------------------------------------------------------------------- |
| `PORT`            | `3000`       | the port it listens on (all interfaces)                              |
| `JWT_SECRET`      | `change-me`  | the HMAC secret of its JWTs; it must not be empty, and a real one is at least 32 bytes |
| `EXPORT_TS`       | `web/api.ts` | where it writes the TypeScript client when it starts (debug builds)  |
| `OPENAPI_VERSION` | `3.2.0`      | the OpenAPI version: `3.0`, `3.1` or `3.2`, with or without a third number |

## Where next

- [Troubleshooting](/guide/troubleshooting): a handler or type that does not compile, a route conflict, a missing `schemars` feature.
- [What gets inferred](/guide/inference): what each extractor and return type adds to the document.
- [Production](/guide/production): protect or switch off the docs routes before you deploy.
- [Add it to an existing app](/guide/existing-app) and [Migrating from utoipa or aide](/guide/migrating).
