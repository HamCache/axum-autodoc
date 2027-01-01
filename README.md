<p align="center">
  <img src="https://raw.githubusercontent.com/HamCache/axum-autodoc/main/assets/banner.svg" alt="axum-autodoc" width="640">
</p>

# axum-autodoc

[![crates.io](https://img.shields.io/crates/v/axum-autodoc.svg)](https://crates.io/crates/axum-autodoc)
[![docs.rs](https://img.shields.io/docsrs/axum-autodoc)](https://docs.rs/axum-autodoc)
[![license](https://img.shields.io/crates/l/axum-autodoc.svg)](https://github.com/HamCache/axum-autodoc#license)

axum-autodoc is a Rust crate that generates an OpenAPI 3.2 document, a Scalar or
Swagger UI docs page and a typed TypeScript client from plain
[axum](https://github.com/tokio-rs/axum) handlers, with no per-handler annotations. It is the
axum counterpart of Elysia's OpenAPI plugin and Eden Treaty. Handlers stay plain
functions. The docs, the validation errors, the security requirements and the client
are all inferred from their signatures.

> Stability: from `0.3` on, a breaking change comes with a deprecation cycle first, and
> releases are less frequent. The [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md)
> lists every change. [Upgrading from 0.3](https://axum-autodoc.hamcache.work/guide/upgrading-from-0-3)
> and [Upgrading from 0.2](https://axum-autodoc.hamcache.work/guide/upgrading) have the fix for each breaking one.

**[Documentation](https://axum-autodoc.hamcache.work/)** · [API reference](https://docs.rs/axum-autodoc) · [Changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md)

A complete program. Plain handlers, no annotations:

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

Run it and open <http://localhost:3000/openapi>. The page lists both routes, with their
parameters and response shapes read from the handler signatures. The program is
[`examples/hello.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/hello.rs),
which CI runs.

`#[api]` is optional polish for summaries, descriptions and tags. This snippet comes from
the [examples](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples),
which CI compiles:

```rust
#[api(summary = "Find a user")]
async fn find_user(Path(id): Path<u32>) -> Result<Json<User>, FindUserError> {
    match id {
        0 => Err(FindUserError::NotFound(id)),
        id => Ok(Json(User { id, name: "Ann".to_string(), nickname: None })),
    }
}

#[api(summary = "Create a user")]
async fn create_user(Auth(_claims): Auth<Claims>, Body(body): Body<NewUser>) -> Created<User> {
    Created(User { id: 1, name: body.name, nickname: Some(body.email) })
}

ApiRouter::new()
    .openapi(openapi())
    .group("/users", |users| {
        users
            .tag("Users")
            .get("/", list_users)
            .post("/", create_user)
            .get("/{id}", find_user)
    })
    .try_finish(state)?
```

| Route           | Serves                                 |
| --------------- | -------------------------------------- |
| `/openapi`      | Scalar API reference (or Swagger UI)   |
| `/openapi/json` | OpenAPI 3.2 document                   |
| `/client.ts`    | Typed TypeScript client (feature `ts`) |

## Install

```sh
cargo add axum-autodoc schemars
cargo add axum
cargo add tokio --features full
cargo add serde --features derive
```

`schemars` derives the schemas in your own crate. Add `garde` when you want validation
rules, and the `garde` and `jwt` features of `axum-autodoc` when you use `Body<T>`,
`Query<T>`, `Params<T>`, `Headers<T>`, `Cookies<T>` or `Auth<C>`:

```sh
cargo add axum-autodoc --features garde,jwt
cargo add garde --features derive,email
```

Types from other crates need the matching `schemars` feature in your own `Cargo.toml`:
`chrono04`, `jiff02`, `uuid1`, `url2`, `rust_decimal1` or `bytes1`. Enable the `garde`
features your rules use (`email`, `url`, `pattern`, …).

| Feature  | Default | Adds                                                |
| -------- | :-----: | --------------------------------------------------- |
| `macros` |   ✅    | `#[api]` for summaries, descriptions, tags and more |
| `ts`     |   ✅    | TypeScript client at `/client.ts` and `export_ts`   |
| `garde`  |         | `Body<T>`, `Query<T>`, `Params<T>`, `Headers<T>`, `Cookies<T>` with validation |
| `validator` |      | the same extractors in `with_validator`, for types that use the `validator` crate |
| `jwt`    |         | `Auth<C>` bearer extractor and `JwtKeys`            |
| `multipart` |      | `Upload<T>` and `File` for multipart forms (adds `garde`) |
| `sse`    |         | `EventStream<T>` for server-sent events             |
| `ws`     |         | `Socket<In, Out>` for typed WebSockets              |
| `test-client` |    | `ApiRouter::test_client` for in-memory tests        |
| `check-bodies` |   | `TestClient::check_bodies`, which checks JSON bodies against the document (adds `test-client`) |
| `extra`  |         | documents the [axum-extra](https://docs.rs/axum-extra/0.12) 0.12 extractors and responses |

## Compatibility

| Needs                | Supported                                                         |
| -------------------- | ----------------------------------------------------------------- |
| axum                 | 0.8.4 or later 0.8 (`Router::reset_fallback` first appears in 0.8.4) |
| axum-extra           | 0.12, behind the `extra` feature                                  |
| Rust                 | 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x |
| OpenAPI document     | 3.2.0 by default; `.spec_version(OpenApiVersion::V3_1)` or `V3_0` writes 3.1.0 or 3.0.3 instead, each a valid document (3.0 gets its own Schema Object) |

The [coverage table](https://axum-autodoc.hamcache.work/guide/inference#axum-and-axum-extra-coverage) lists every axum and axum-extra type and what it documents.

## Guide

Every topic has a page on the [documentation site](https://axum-autodoc.hamcache.work/).

- [Why axum-autodoc](https://axum-autodoc.hamcache.work/guide/why): the comparison with utoipa and aide, and what you get.
- [Getting started](https://axum-autodoc.hamcache.work/guide/getting-started): install, first router, [finishing the router](https://axum-autodoc.hamcache.work/guide/getting-started#finishing-the-router) and [a complete service](https://axum-autodoc.hamcache.work/guide/getting-started#a-complete-service).
- [What gets inferred](https://axum-autodoc.hamcache.work/guide/inference): what each extractor and return type adds to the document.
- [Documentation page](https://axum-autodoc.hamcache.work/guide/documentation-page): `OpenApi` options, Scalar or Swagger UI, hooks, protecting the docs routes and [more than one document](https://axum-autodoc.hamcache.work/guide/documentation-page#more-than-one-document).
- [Turning documentation off](https://axum-autodoc.hamcache.work/guide/compile-time-switch): the `AXUM_AUTODOC_ENABLED` compile-time switch.
- [Route details](https://axum-autodoc.hamcache.work/guide/route-details): `#[api]`, `Detail`, typed responses, groups and guards.
- [Composing routers](https://axum-autodoc.hamcache.work/guide/composition): `nest`, `merge`, typed paths and models.
- [Error responses](https://axum-autodoc.hamcache.work/guide/error-responses): `#[derive(DocError)]` and your own error bodies.
- [Validation](https://axum-autodoc.hamcache.work/guide/validation) and [headers and cookies](https://axum-autodoc.hamcache.work/guide/validation#headers-and-cookies): `garde` or `validator` on `Body`, `Query`, `Params`, `Headers` and `Cookies`.
- [Uploads](https://axum-autodoc.hamcache.work/guide/uploads), [event streams](https://axum-autodoc.hamcache.work/guide/event-streams) and [WebSockets](https://axum-autodoc.hamcache.work/guide/websockets).
- [Webhooks](https://axum-autodoc.hamcache.work/guide/webhooks): `ApiRouter::webhook` documents the requests your API sends.
- [Auth](https://axum-autodoc.hamcache.work/guide/auth): `Auth<C>`, `JwtKeys`, security schemes and API keys.
- [Testing](https://axum-autodoc.hamcache.work/guide/testing): `ApiRouter::test_client`.
- [TypeScript client](https://axum-autodoc.hamcache.work/guide/typescript-client): `export_ts`, `createClient` and the call shape.
- [Your own extractors](https://axum-autodoc.hamcache.work/guide/custom-extractors): `DocInput`, `DocError`, `DocOutput` and `DocContext`.
- [Architecture](https://axum-autodoc.hamcache.work/guide/architecture): the hexagon, the public surface and the quality gates.

Runnable examples are in
[`axum-autodoc/examples`](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples),
and [`examples/users`](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples/users)
is a complete service. The docs site's [compatibility page](https://axum-autodoc.hamcache.work/guide/compatibility) lists every
supported version.

## How it is built and proven

Every change passes `cargo fmt`, `cargo clippy -D warnings`, the tests with all
features, the default features, no features and each feature on its own, and in the build with the documentation switched off, a
warning-free `cargo doc`, a minimal-versions build, the MSRV (1.89), `cargo-deny` and
`cargo-semver-checks` against the last release. Wire tests check the real HTTP behavior
against the generated document, and fixtures pin every example's document and client
byte for byte. A startup benchmark (`perf.yml`) fails when `finish()` at 1,000 routes reaches
2 s, and a check (`sri.yml`) keeps the pinned CDN integrity hashes honest.

## Minimum supported Rust version

Supported Rust: 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x. The MSRV rises only when a dependency needs it or a language feature removes real code, never in a patch release, and each rise is announced in the changelog.

## Sponsor

axum-autodoc is free and open source. You can support the work on it, and on its sister project Pirap, through [GitHub Sponsors](https://github.com/sponsors/jirapat-su).

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/HamCache/axum-autodoc/blob/main/LICENSE-APACHE)
or [MIT license](https://github.com/HamCache/axum-autodoc/blob/main/LICENSE-MIT) at your option.
