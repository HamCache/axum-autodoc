---
title: "Why use it: OpenAPI inferred from axum handlers"
description: "axum-autodoc turns plain axum handlers into an OpenAPI document, validation and a typed TypeScript client with no per-handler annotations. Compared with utoipa and aide."
faq:
  - q: "How do I generate an OpenAPI document from axum without annotating every handler?"
    a: "Use axum-autodoc. Write ordinary async handlers, register them on an ApiRouter and call finish(state). The path and query parameters, the request body, the success response and the errors are read from each handler signature, and the document is served at /openapi/json with no further setup."
  - q: "Can I get a typed TypeScript client for an axum API?"
    a: "Yes. With the ts feature, which is on by default, axum-autodoc serves a typed TypeScript client at /client.ts in the style of Elysia's Eden Treaty. Every call returns a union built from the statuses that route can return, and no code generator or build step is needed."
  - q: "How is axum-autodoc different from utoipa, aide, rovo and axum-auto-openapi?"
    a: "axum-autodoc needs no per-handler annotation, validates requests from the same schema it documents, documents every status a route can return and serves a typed TypeScript client. In the comparison table on this page, utoipa and rovo ask for an annotation on each handler, and none of the other four crates offers the other three, going by their own READMEs."
  - q: "When should I use utoipa or aide instead of axum-autodoc?"
    a: "Use utoipa when you want the contract written by hand next to each handler, or when the service is not built on axum. Use aide when you already build on it or like its code-first transform functions. axum-autodoc is axum only and at version 0.4, so its API may still change."
  - q: "Which versions of axum, Rust and OpenAPI does it support?"
    a: "axum 0.8.4 or later 0.8, Rust 1.89 or later and an OpenAPI 3.2.0 document by default. OpenAPI 3.1 and 3.0 are available with .spec_version(..). The crate is at 0.4: a breaking change comes with a deprecation cycle first, but its API may still change before 1.0."
---

# Why axum-autodoc

axum-autodoc brings the developer experience of [`@elysiajs/openapi`](https://elysiajs.com/plugins/openapi) to [axum](https://github.com/tokio-rs/axum): you write ordinary handlers and the documentation is inferred from what they already say.

## The signature is the source of truth

An axum handler signature already tells you almost everything a client needs to know:

- which path, query and header parameters it reads,
- what body it accepts and in which media type,
- whether it needs a token,
- what it returns on success and which errors it can produce.

Most OpenAPI libraries ask you to say all of that a second time in an annotation. Two copies drift. axum-autodoc reads the first copy instead, so there is nothing to keep in sync.

::: tip It does not compile if it cannot be documented
If a handler uses an extractor or return type that cannot be documented, the route does not compile. The docs cannot silently fall behind the code.
:::

## Compared

|                                  | axum-autodoc | [utoipa 6.0.0](https://docs.rs/crate/utoipa/6.0.0) | [aide 0.15.1](https://docs.rs/crate/aide/0.15.1) | [rovo 0.4.20](https://docs.rs/crate/rovo/0.4.20) | [axum-auto-openapi 0.1.2](https://docs.rs/crate/axum-auto-openapi/0.1.2) |
| -------------------------------- | :----------: | :----: | :--: | :--: | :--: |
| No per-handler annotation        |     yes      |   no   | yes  |  no  | yes  |
| Validation from the same schema  |     yes      |   no   |  no  |  no  |  no  |
| Every status that can happen     |     yes      |   no   |  no  |  no  |  no  |
| Typed TypeScript client          |     yes      |   no   |  no  |  no  |  no  |

The competitor columns come from each crate's own README and its page on crates.io (for aide, whose README is two lines, the crate-level documentation in the 0.15.1 source), read on 2026-12-04 at the versions shown, and a "no" means that documentation does not mention it, not that it cannot be built with more code. rovo is driven by a `#[rovo]` attribute and a doc comment on each handler, and its responses are listed in that comment. axum-auto-openapi reads handlers without annotations like axum-autodoc, but a `Result` error is documented as `default` unless you add a status.

## When to pick utoipa or aide instead

axum-autodoc is built for one case: an axum service where the handler signature should be the whole contract. Pick another crate when that is not your case.

- **Pick utoipa** when you want the contract written by hand next to each handler, so a review sees every status and example in the diff and a refactor of your types cannot change it by accident. Pick it too when the service is not built on axum (it works with actix-web, rocket and plain Rust), or when you need a crate that is far more widely used (70.9 million downloads on crates.io on 2026-12-04, against 26 for axum-autodoc). axum-autodoc is at 0.4.
- **Pick aide** when you already build on it or prefer to describe each operation in code at its route. Pick rovo, which is built on top of aide, when you want the documentation written as doc comments.
- **Pick axum-autodoc** when you want no annotation to write, one schema for validation and documentation, every status a route can return in the document, and a TypeScript client that needs no generator.

[Migrating from utoipa or aide](/guide/migrating) shows what changes in a handler when you move across.

## What you get

| Route           | Serves                                 |
| --------------- | -------------------------------------- |
| `/openapi`      | Scalar API reference (or Swagger UI)   |
| `/openapi/json` | OpenAPI 3.2 document                   |
| `/client.ts`    | Typed TypeScript client (feature `ts`) |

The paths, the Scalar default and the builder options follow `@elysiajs/openapi`, so if you have used Elysia the configuration will feel familiar.

## Status

axum-autodoc is at `0.4`. From `0.3` on, a breaking change comes with a deprecation cycle first, and releases are less frequent; the API may still change before `1.0`. The [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md) lists every breaking change with its fix, [Upgrading from 0.3](/guide/upgrading-from-0-3) walks through the 0.4 ones and [Upgrading from 0.2](/guide/upgrading) through the 0.3 ones. The minimum supported Rust version is **1.89**, and it needs axum 0.8.4 or later.

## Common questions

<Faq />

Ready? Head to the [quick start](./getting-started).
