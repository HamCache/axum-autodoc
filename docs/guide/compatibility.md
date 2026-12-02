---
title: "Compatibility: axum, Rust and OpenAPI versions"
description: "Supported versions of axum (0.8), axum-extra (0.12), Rust (1.89 or later) and OpenAPI (3.2 by default, 3.1 and 3.0 on request) for axum-autodoc."
---

# Compatibility

What the crate is built and tested against, so you can tell whether it fits before you add it.

| Needs            | Supported                                                                 |
| ---------------- | ------------------------------------------------------------------------- |
| axum             | 0.8, the range `axum = "0.8"` allows (any 0.8.x)                          |
| axum-extra       | 0.12, behind the `extra` feature                                          |
| Rust             | 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x |
| OpenAPI document | 3.2.0 by default; 3.1.0 and 3.0.x with `.openapi_version(..)`             |

## axum-extra

Turn on the `extra` feature to document the axum-extra 0.12 extractors and responses. axum-autodoc enables axum-extra's `typed-header`, `cookie`, `cookie-signed`, `cookie-private`, `query`, `form`, `with-rejection`, `json-lines`, `erased-json`, `attachment` and `typed-routing` features itself.

```toml
axum-autodoc = { version = "0.3", features = ["extra"] }
```

A handler returns an axum-extra type like any other response:

```rust
async fn cache_control() -> (TypedHeader<CacheControl>, Json<User>) {
    (
        TypedHeader(CacheControl::new().with_no_store()),
        Json(ann()),
    )
}

async fn download() -> Attachment<String> {
    Attachment::new("id,name\n1,Ann\n".to_string())
        .filename("users.csv")
        .content_type("text/csv")
}
```

The [coverage tables](/guide/inference#axum-and-axum-extra-coverage) list each type and what it documents, and `examples/responses.rs` serves them.

## OpenAPI versions

The document is OpenAPI 3.2.0. `.openapi_version("3.1.1")` (the 0.1 default), `.openapi_version("3.1.0")` or `.openapi_version("3.0.3")` writes that version instead, and each version is a valid document of its own: CI lints the users example served as 3.2.0, 3.1.0 and 3.0.3 with Redocly.

| Output                                         | 3.2              | 3.1                  | 3.0                        |
| ---------------------------------------------- | ---------------- | -------------------- | -------------------------- |
| Schemas                                        | JSON Schema 2020-12 | JSON Schema 2020-12 | downgraded to the 3.0 Schema Object |
| Event-stream and sequential JSON items         | `itemSchema`, no `schema` | string `schema` plus `x-autodoc-item-schema` | the same as 3.1 |
| Cookie parameters                              | `style: cookie`  | no `style`           | no `style`                 |
| CONNECT operations                             | `additionalOperations` | left out       | left out                   |
| `$self`, server `name`, tag `summary`, `parent` and `kind`, response `summary` | written | left out | left out |
| `mutualTLS` security schemes                   | written          | written              | left out, with every requirement naming one |
| `info.license.identifier`                      | written          | written              | not written                |
| `info.license.url` from `.license(spdx)`      | not written      | not written          | `https://spdx.org/licenses/{id}.html` for a single SPDX id, none for an expression, a `LicenseRef-` or a `DocumentRef-` |

Streams are `text/event-stream` and the sequential JSON media types (`application/jsonl`, `application/x-ndjson`, `application/json-seq`, with or without parameters such as `charset`); see [Event streams](/guide/event-streams#what-gets-documented).

### What the 3.0 downgrade does

OpenAPI 3.0 has its own Schema Object, so under any `3.0.x` version every schema is rewritten to it:

- a type array with `null` becomes the type plus `nullable: true`, and a multi-type array becomes `anyOf`;
- a `null` branch of `anyOf` or `oneOf` becomes `nullable` on the parent. In 3.0 that is documentation only, since `nullable` binds only beside `type`;
- `const` becomes a one-value `enum`, and `examples` becomes `example` (the first item);
- `contentEncoding: base64` becomes `format: byte`, an octet-stream `contentMediaType` becomes `format: binary`, and other content keywords are dropped;
- numeric `exclusiveMinimum` and `exclusiveMaximum` take the boolean form;
- a `$ref` with sibling keywords becomes `allOf: [{ $ref }]` plus the siblings;
- keywords 3.0 does not have (`$defs`, `prefixItems`, `if`/`then`/`else`, `unevaluated*` and the like) are dropped, and an array without `items` gets `items: {}`.

The users example served as 3.0.3 lints with no Redocly error. Under 3.1 and 3.2 the schemas are written as they are.

### Linting 3.2

Redocly CLI 2.86.0 still lists only the 3.1 `style` values for parameters, so it rejects the `style: cookie` that OpenAPI 3.2.0 allows on cookie parameters. The repository's `bun lint.ts` generates `e2e/.redocly.lint-ignore.yaml` from the served document before each lint: under 3.2 it excepts the `style: cookie` of each cookie parameter by rule, wherever the parameter sits, and every other structural error of a 3.2 document still fails the lint. Do the same for your own cookie parameters, or serve 3.1 to a linter that predates 3.2.

## schemars type features

Schemas for types from other crates come from schemars, so turn on its feature in your own `Cargo.toml`; axum-autodoc forwards none, and Cargo unifies the features you ask for:

| Type                         | schemars feature |
| ---------------------------- | ---------------- |
| `chrono` dates and times     | `chrono04`       |
| `jiff` dates and times       | `jiff02`         |
| `uuid::Uuid`                 | `uuid1`          |
| `url::Url`                   | `url2`           |
| `rust_decimal::Decimal`      | `rust_decimal1`  |
| `bytes::Bytes`               | `bytes1`         |

```toml
schemars = { version = "1", features = ["chrono04", "uuid1"] }
```

A `format: date-time` or `date` string is typed `Date` in the [TypeScript client](/guide/typescript-client#dates).

## Rust

Supported Rust: 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x. The MSRV rises only when a dependency needs it or a language feature removes real code, never in a patch release, and each rise is announced in the changelog. CI checks the library, the tests and the examples on 1.89 (`cargo check --all-targets`), runs clippy and the tests on 1.100.0, and runs them on the latest stable without blocking a merge.
