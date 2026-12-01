---
title: "Why use it: OpenAPI inferred from axum handlers"
description: "axum-autodoc turns plain axum handlers into an OpenAPI document, validation and a typed TypeScript client with no per-handler annotations. Compared with utoipa and aide."
faq:
  - q: "How do I generate an OpenAPI document from axum without annotating every handler?"
    a: "Use axum-autodoc. Write ordinary async handlers, build an ApiRouter and call .openapi(..) on it. The path and query parameters, the request body, the success response and the errors are read from each handler signature, and the document is served at /openapi/json."
  - q: "Can I get a typed TypeScript client for an axum API?"
    a: "Yes. With the ts feature, which is on by default, axum-autodoc serves a typed TypeScript client at /client.ts in the style of Elysia's Eden Treaty. Every call returns a union built from the statuses that route can return, and no code generator or build step is needed."
  - q: "How is axum-autodoc different from utoipa and aide?"
    a: "axum-autodoc needs no per-handler annotation, validates requests from the same schema it documents, documents every status a route can return and serves a typed TypeScript client. In the comparison table on this page, utoipa asks for an annotation on each handler, and neither utoipa nor aide offers the other three."
  - q: "Which versions of axum, Rust and OpenAPI does it support?"
    a: "axum 0.8, Rust 1.89 or later and an OpenAPI 3.2.0 document by default. OpenAPI 3.1 and 3.0 are available with .openapi_version(..). The crate is at 0.3, so its API may change before 1.0."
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

|                                  | axum-autodoc | utoipa | aide |
| -------------------------------- | :----------: | :----: | :--: |
| No per-handler annotation        |     yes      |   no   | yes  |
| Validation from the same schema  |     yes      |   no   |  no  |
| Every status that can happen     |     yes      |   no   |  no  |
| Typed TypeScript client          |     yes      |   no   |  no  |

## What you get

| Route           | Serves                                 |
| --------------- | -------------------------------------- |
| `/openapi`      | Scalar API reference (or Swagger UI)   |
| `/openapi/json` | OpenAPI 3.2 document                   |
| `/client.ts`    | Typed TypeScript client (feature `ts`) |

The paths, the Scalar default and the builder options follow `@elysiajs/openapi`, so if you have used Elysia the configuration will feel familiar.

## Status

axum-autodoc is at `0.3`. The API may still change before `1.0`, and the [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md) lists every breaking change with its fix. The minimum supported Rust version is **1.89**.

## Common questions

<Faq />

Ready? Head to the [quick start](./getting-started).
