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

> Status: `0.3`. The API may still change before `1.0`. Upgrading from 0.2? The
> [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md) lists every breaking change with its fix.

**[Documentation](https://axum-autodoc.hamcache.work/)** · [API reference](https://docs.rs/axum-autodoc) · [Changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md)

The snippet below is taken from the examples in
[`axum-autodoc/examples`](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples),
which CI compiles.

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

let app = ApiRouter::new()
    .openapi(openapi())
    .group("/users", |users| {
        users
            .tag("Users")
            .get("/", list_users)
            .post("/", create_user)
            .get("/{id}", find_user)
    })
    .try_finish(state)?;
```

| Route           | Serves                                 |
| --------------- | -------------------------------------- |
| `/openapi`      | Scalar API reference (or Swagger UI)   |
| `/openapi/json` | OpenAPI 3.2 document                   |
| `/client.ts`    | Typed TypeScript client (feature `ts`) |

## Install

```toml
[dependencies]
axum-autodoc = { version = "0.3", features = ["garde", "jwt"] }
schemars = "1"
garde = { version = "0.23", features = ["derive", "email"] }
```

`schemars` derives the schemas and `garde` the validation rules in your own crate; enable
the `garde` features your rules use (`email`, `url`, `pattern`, …). Types from other crates
need the matching `schemars` feature in your own `Cargo.toml`: `chrono04`, `jiff02`, `uuid1`,
`url2`, `rust_decimal1` or `bytes1`.

| Feature  | Default | Adds                                                |
| -------- | :-----: | --------------------------------------------------- |
| `macros` |   ✅    | `#[api]` for summaries, descriptions, tags and more |
| `ts`     |   ✅    | TypeScript client at `/client.ts` and `export_ts`   |
| `garde`  |         | `Body<T>`, `Query<T>`, `Params<T>` with validation  |
| `jwt`    |         | `Auth<C>` bearer extractor and `JwtKeys`            |
| `multipart` |      | `Upload<T>` and `File` for multipart forms (adds `garde`) |
| `sse`    |         | `EventStream<T>` for server-sent events             |
| `ws`     |         | `Socket<In, Out>` for typed WebSockets              |
| `test-client` |    | `ApiRouter::test_client` for in-memory tests        |
| `extra`  |         | documents the [axum-extra](https://docs.rs/axum-extra/0.12) 0.12 extractors and responses |

## Compatibility

| Needs                | Supported                                                         |
| -------------------- | ----------------------------------------------------------------- |
| axum                 | 0.8 (`axum = "0.8"`, so any 0.8.x)                                |
| axum-extra           | 0.12, behind the `extra` feature                                  |
| Rust                 | 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x |
| OpenAPI document     | 3.2.0 by default; `.openapi_version("3.1.0")` or `"3.0.3"` write that version instead, each a valid document (3.0 gets its own Schema Object) |

The [coverage table](https://axum-autodoc.hamcache.work/guide/inference#axum-and-axum-extra-coverage) lists every axum and axum-extra type and what it documents.

## Guide

Every topic has a page on the [documentation site](https://axum-autodoc.hamcache.work/).

- [Why axum-autodoc](https://axum-autodoc.hamcache.work/guide/why): the comparison with utoipa and aide, and what you get.
- [Getting started](https://axum-autodoc.hamcache.work/guide/getting-started): install, first router, [finishing the router](https://axum-autodoc.hamcache.work/guide/getting-started#finishing-the-router) and [a complete service](https://axum-autodoc.hamcache.work/guide/getting-started#a-complete-service).
- [What gets inferred](https://axum-autodoc.hamcache.work/guide/inference): what each extractor and return type adds to the document.
- [Documentation page](https://axum-autodoc.hamcache.work/guide/documentation-page): `OpenApi` options, Scalar or Swagger UI, hooks and protecting the docs routes.
- [Turning documentation off](https://axum-autodoc.hamcache.work/guide/compile-time-switch): the `AXUM_AUTODOC_ENABLED` compile-time switch.
- [Route details](https://axum-autodoc.hamcache.work/guide/route-details): `#[api]`, `Detail`, typed responses, groups and guards.
- [Composing routers](https://axum-autodoc.hamcache.work/guide/composition): `nest`, `merge`, typed paths and models.
- [Error responses](https://axum-autodoc.hamcache.work/guide/error-responses): `#[derive(DocError)]` and your own error bodies.
- [Validation](https://axum-autodoc.hamcache.work/guide/validation) and [headers and cookies](https://axum-autodoc.hamcache.work/guide/validation#headers-and-cookies): `garde` on `Body`, `Query`, `Params`, `Headers` and `Cookies`.
- [Uploads](https://axum-autodoc.hamcache.work/guide/uploads), [event streams](https://axum-autodoc.hamcache.work/guide/event-streams) and [WebSockets](https://axum-autodoc.hamcache.work/guide/websockets).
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

## Minimum supported Rust version

Supported Rust: 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x. The MSRV rises only when a dependency needs it or a language feature removes real code, never in a patch release, and each rise is announced in the changelog.

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/HamCache/axum-autodoc/blob/main/LICENSE-APACHE)
or [MIT license](https://github.com/HamCache/axum-autodoc/blob/main/LICENSE-MIT) at your option.
