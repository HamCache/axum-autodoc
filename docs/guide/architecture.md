---
title: "Architecture: domain, application and adapters"
description: "How the axum-autodoc crate is organised as a hexagon: a typed OpenAPI domain model, application services and axum, schemars and TypeScript adapters."
---

# Architecture

axum-autodoc is one library crate built as a hexagon, plus `axum-autodoc-macros`, the proc-macro crate behind `#[api]`, `#[api_impl]` and `#[derive(DocError)]` that the `macros` feature turns on. Dependencies of the library point inward:

```text
adapters (axum, schemars, serde_json, garde, validator, jsonwebtoken, Scalar, Swagger UI, TypeScript, fs)
   ↓
application (document assembly, publishing, authentication)
   ↓
domain (typed OpenAPI model, value objects, errors, ports)
```

## Domain

A typed OpenAPI 3.2 model, the value objects around it (methods, route paths, operation ids, bearer tokens) and the ports. It depends only on `serde` and `thiserror`.

## Application

The use cases:

- **Document assembly** runs once for each document the app serves. It filters excluded routes, places webhooks, assigns and deduplicates operation ids, reconciles path parameters, collects security schemes and tags, and keeps only the schemas that published operations and webhooks reach.
- **Publishing** serializes the document and renders the reference page and the TypeScript client.
- **Authentication** turns a bearer token into claims through a verifier port.

## Adapters

| Direction | Adapter                                                              |
| --------- | -------------------------------------------------------------------- |
| inbound   | axum: `ApiRouter`, the method routers of `routing`, extractors, `DocContext`, `#[api]` metadata |
| outbound  | schemars schemas, serde_json serializer, Scalar and Swagger UI pages, TypeScript client, `jsonwebtoken` verifier, garde and validator validation, file writer |

Renderers, serializers, token verifiers and file writers are ports, so each can be swapped or tested with a mock.

## Public surface

Only the root items and the modules `axum_autodoc::openapi`, `axum_autodoc::routing`, `axum_autodoc::error` and `axum_autodoc::with_validator` are public. Everything else is private, so internals can change without a breaking release. Full API docs are on [docs.rs](https://docs.rs/axum-autodoc).

## Quality gates

Every push runs:

- `cargo fmt`, `clippy` (pedantic, `-D warnings`) and tests across feature combinations,
- the same with the engine compiled out,
- a check on the minimum supported Rust version, 1.89, that checks every target (examples and tests included),
- the same check with every direct dependency resolved to its declared minimum (`-Z direct-minimal-versions`), so the floors in `Cargo.toml` are real,
- `cargo-deny` for advisories and licences, and `cargo-semver-checks` against the last release,
- an end-to-end run that lints the spec with Redocly, type-checks the client with `tsc --strict` and calls the server from Bun,
- a startup bench that fails when `finish()` takes 2 s at 1,000 routes,
- a `cargo publish` dry run,
- a build of this site, with every Rust snippet checked against the compiled examples.

A weekly job, and any change to the docs page, also checks that the integrity hashes pinned for the default Scalar and Swagger UI files still match what the CDNs serve.
