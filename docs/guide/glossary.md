---
title: "axum-autodoc glossary: the words this guide uses"
description: "Definitions of the terms in the axum-autodoc guide, such as documented route, hidden route, inference, request rejection, docs routes and disabled build, with the page for each."
---

# Glossary

The words the guide, the API documentation and the error messages use, each with one meaning. The list is the repository's `CONTEXT.md`, which the pages are written against.


## Routing

**ApiRouter**: The router an API is built on: the shape of `axum::Router` plus `.openapi(..)`, groups and route details. Every handler added through it is a documented route. [Read more](/guide/getting-started#build-the-router).

**Documented route**: A route added through `ApiRouter` whose handler's types appear in the OpenAPI document and the client. [Read more](/guide/inference).

**Served-only route**: A route, service, fallback or layer that `ApiRouter` passes to axum without adding anything to the document. [Read more](/guide/composition#served-not-documented).

**Hidden route**: A route marked `#[api(hide)]` or `Detail::new().hide()`: served, but left out of the document together with every schema only it uses, and not checked by the test client. [Read more](/guide/documentation-page#leaving-routes-out).

**Excluded route**: A route dropped from the document by the `OpenApi` filters `exclude_paths`, `exclude_methods` or `exclude_tags`. Served like a hidden route, but the configuration decides it, not the route. [Read more](/guide/documentation-page#leaving-routes-out).

**Anonymous route**: A documented route that needs no credentials, written as `security: []` in the document. [Read more](/guide/auth#what-gets-documented).

**Group**: Routes mounted under one path prefix with `group(prefix, |g| ..)`; a `"/"` route inside it is the prefix itself, and a `.tag(..)` or `.guard(..)` inside it lasts until the group ends. [Read more](/guide/route-details#groups-and-guards).

**Guard**: A `Detail` applied to every route added after it inside a group, like Elysia's `guard`. It documents metadata and security requirements and enforces nothing at run time. [Read more](/guide/route-details#groups-and-guards).

**Finish**: The step that turns an `ApiRouter` into a served `axum::Router` and adds the docs routes: `finish` prints a failed export and keeps serving, `try_finish` returns it as a `FinishError`. `document()` assembles the document without serving anything. [Read more](/guide/getting-started#finishing-the-router).


## The document

**Document**: The OpenAPI document assembled from the documented routes, OpenAPI 3.2.0 by default, 3.1.0 or 3.0.3 with `.spec_version(..)`. Served as JSON at the spec path. [Read more](/guide/documentation-page).

**Operation**: The document's entry for one route and method: parameters, body, responses, security, operation id, summary and tags.

**Operation id**: An operation's `operationId`: the handler's function name with generic arguments stripped, deduplicated across modules; an explicit `operation_id` always wins. [Read more](/guide/route-details).

**Webhook**: A request the API sends to its users' servers, documented with `ApiRouter::webhook`: a `POST` with a name instead of a path. Written under `webhooks` in a 3.1 or 3.2 document; the crate neither serves nor sends it. [Read more](/guide/webhooks).

**Inference**: Reading an operation's parameters, body, responses and security from the handler's signature, so nothing is said twice. A handler whose argument or return type cannot describe itself does not compile. [Read more](/guide/inference).

**Route details**: The metadata inference cannot see: summary, description, tags, operation id, `deprecated`, `hide`, security and extra responses, attached with `#[api(..)]` (which also reads `///` comments and `#[deprecated]`) or with a `Detail` through `.detail(..)` or a guard. [Read more](/guide/route-details).

**Default summary**: The summary derived from the handler's name when neither `#[api(summary)]` nor a doc comment gives one: `list_users` becomes "List users".

**Request schema** and **Response schema**: The two descriptions of one Rust type: how serde deserializes it and how serde serializes it. When the shapes differ, the request side is published as a separate `…Input` component. [Read more](/guide/inference).

**Default response**: The OpenAPI `default` response, used when the status is known only at run time (`StatusCode`, `(StatusCode, T)`, a `WithRejection` rejection). The test client accepts any status for it. [Read more](/guide/error-responses).

**Item schema**: The schema of one item of a stream (`text/event-stream` and the sequential JSON media types `application/jsonl`, `application/x-ndjson`, `application/json-seq`): `itemSchema` under 3.2, `x-autodoc-item-schema` beside a string `schema` under 3.1 and 3.0. [Read more](/guide/event-streams).

**Registry**: One router's pair of schema generators (request side and response side) whose definitions become `#/components/schemas`.


## Extraction and errors

**Input**: A handler argument that describes itself to the document by implementing `DocInput`: an axum or axum-extra extractor, a validated extractor or the user's own extractor. [Read more](/guide/custom-extractors).

**Output**: A handler return type that describes its responses by implementing `DocOutput`. [Read more](/guide/custom-extractors#responses-docoutput).

**Typed error**: The `E` of a `Result<T, E>` handler: it implements `DocError`, lists its statuses once in `responses()`, and every handler returning it gets them. [Read more](/guide/error-responses).

**DocContext**: What every `describe` receives, through which an input, output or typed error adds bodies, parameters, responses and security requirements to its operation. [Read more](/guide/custom-extractors#doccontext).

**Validated extractor**: `Body<T>`, `Query<T>`, `Params<T>`, `Headers<T>`, `Cookies<T>` or `Upload<T>`: deserializes, runs garde's validation (or validator's, for the ones in `with_validator`), then calls the handler, answering failures with a request rejection. [Read more](/guide/validation).

**Request rejection**: The JSON body (`RequestRejection`: an `error` kind and `issues`) that validated extractors, `Auth` and `ApiKey` answer with: `validation` or `malformed` 400, `unsupported_media_type` 415, `payload_too_large` 413, `unauthorized` 401. Published in the document. [Read more](/guide/error-format).

**axum rejection**: The plain-text 400, 413, 415 or 422 that axum's own extractors (`Json`, `Form`, `Path`, `Query`, `String`, `Bytes`) answer with, documented as text responses. [Read more](/guide/error-responses).


## Auth

**Auth**: The bearer extractor `Auth<C>`: verifies a JWT with the `JwtKeys` in state and decodes its claims into `C`. A missing or invalid token gets `401`, and the body says only `missing credentials` or `invalid token`, never why a token was refused; `Option<Auth<C>>` makes the token optional. [Read more](/guide/auth).

**JwtKeys**: The keys `Auth` verifies with and `sign` issues with: HMAC, asymmetric, or verifier-only (which cannot sign), held in state through `FromRef` together with the validation rules. [Read more](/guide/auth#keys-in-state).

**Security scheme**: A named way to authenticate under `components.securitySchemes`. `bearerAuth` is added by `Auth` and the scheme of an `ApiKeyAuth` type by `ApiKey`; others are declared with `SecurityScheme`. [Read more](/guide/auth#security-schemes).

**Security requirement**: An operation's `security` list of alternatives: every scheme inside one object is needed, any one object is enough, and the anonymous `{}` stays only when nothing is required. [Read more](/guide/auth#how-security-requirements-combine).


## Output and configuration

**OpenApi configuration**: The `OpenApi` value passed to `ApiRouter::openapi(..)`: the document's info, servers, tags and extensions, the docs routes' paths, the provider, exclusions, exports and the run-time `enabled` switch. [Read more](/guide/documentation-page).

**Docs routes**: The three routes `finish` adds for each document: the docs page, the spec path and the client. [Read more](/guide/documentation-page#routes).

**Docs page**: The interactive HTML reference at `path` (default `/openapi`), drawn by the provider; it loads the document from the spec path or holds it inline with `embed_spec(true)`. [Read more](/guide/documentation-page#scalar-or-swagger-ui).

**Provider**: The choice of docs page renderer: `Provider::Scalar` (the default), `Provider::SwaggerUi`, or `Provider::None`, which serves only the document. [Read more](/guide/documentation-page#scalar-or-swagger-ui).

**Spec path**: The route serving the document as JSON, `spec_path`, by default `{path}/json`.

**Client**: The TypeScript source the crate generates from the document, served at `/client.ts` and exported with `export_ts`. [Read more](/guide/typescript-client).

**Export**: Writing an artifact to a file when the router is finished, in debug builds only unless `export_in_release(true)`: the client with `export_ts` or the document with `export_spec`. A failure is printed by `finish` or returned by `try_finish`. [Read more](/guide/production#export-in-ci).

**Test client**: The in-memory client from `ApiRouter::test_client(state)`: calls routes without a server and panics when a route answers with a status its operation does not document and, after `check_bodies()`, with a JSON body that does not match its schema. [Read more](/guide/testing).

**Disabled build**: A binary built with `AXUM_AUTODOC_ENABLED=false`: the documentation engine is left out, the user's code still compiles, builders do nothing, validation, `Auth` and `ApiKey` still run, and only the APIs that read the document are missing. [Read more](/guide/compile-time-switch).


## How the terms relate

- An **ApiRouter** holds **documented routes**, **served-only routes** and **groups**; **finish** adds the **docs routes**.
- Each **documented route** yields one **operation** per method, built by **inference** from its **inputs**, **output** and **typed error**, plus its **route details**.
- A **hidden route** and an **excluded route** are served but have no **operation** in the **document**.
- **Validated extractors**, **Auth** and **ApiKey** answer failures with a **request rejection**; axum's own extractors with an **axum rejection**.


## Words that mean more than one thing

- **Document, spec, the JSON.** The guide says *document* for the OpenAPI document. The names `spec_path`, `export_spec` and `embed_spec` keep "spec" because they are in the API.
- **Docs page.** The interactive HTML page at `/openapi`. Older text calls it the reference page, the documentation page or the Scalar API reference.
- **Public route.** It can mean a documented route or one that needs no credentials. The guide says *documented route* for the first and *anonymous route* for the second.
- **Hidden route.** It is served but has no operation in the document, so it is not a documented route.
- **Enabled.** Three switches have the word. The build-time **disabled build** (`AXUM_AUTODOC_ENABLED=false`) leaves the engine out of the binary. The run-time `OpenApi::enabled(false)` only turns the docs routes off. `client_path(None)` turns off the client route alone. Say which one you mean.
- **Client.** The generated TypeScript **client** and the in-memory **test client** are different things.
- **Renderer.** A docs page renderer draws the page (`ScalarRenderer`, `SwaggerRenderer` or your own `DocsRenderer`). The client renderer writes the TypeScript client.
- **Rejection.** A **request rejection** is this crate's JSON body, an **axum rejection** is axum's plain-text one, an extractor's `Rejection` type is a Rust associated type, and `WithRejection` is axum-extra's wrapper. Say which one.
