# axum-autodoc

The vocabulary of the crate that turns axum routers into an OpenAPI document, a docs page and a typed TypeScript client.

## Language

### Routing

**ApiRouter**:
The router an API is built on: the shape of `axum::Router` plus `.openapi(..)`, groups and route details. Every handler added through it is a documented route.
_Avoid_: router builder, app

**Documented route**:
A route added through `ApiRouter` whose handler's types appear in the OpenAPI document and the client.
_Avoid_: API route, public route

**Served-only route**:
A route, service, fallback or layer that `ApiRouter` passes to axum without adding anything to the document.
_Avoid_: hidden route (that is a route kept out of the document by `hide`), raw route

**Hidden route**:
A route marked `#[api(hide)]` or `Detail::new().hide()`: served, but left out of the document together with every schema only it uses, and not checked by the test client.
_Avoid_: private route, internal route

**Excluded route**:
A route dropped from the document by the `OpenApi` filters `exclude_paths`, `exclude_methods` or `exclude_tags`. Served like a hidden route, but the configuration decides it, not the route.
_Avoid_: hidden route

**Anonymous route**:
A documented route that needs no credentials, written as `security: []` in the document.
_Avoid_: public route (that word is avoided for documented routes)

**Group**:
Routes mounted under one path prefix with `group(prefix, |g| ..)`; a `"/"` route inside it is the prefix itself, and a `.tag(..)` or `.guard(..)` inside it lasts until the group ends.
_Avoid_: scope

**Guard**:
A `Detail` applied to every route added after it inside a group, like Elysia's `guard`. It documents metadata and security requirements and enforces nothing at run time.
_Avoid_: middleware, auth guard

**Finish**:
The step that turns an `ApiRouter` into a served `axum::Router` and adds the docs routes: `finish` prints a failed export and keeps serving, `try_finish` returns it as a `FinishError`. `document()` assembles the document without serving anything.
_Avoid_: build, into_router

### The document

**Document**:
The OpenAPI document assembled from the documented routes, OpenAPI 3.2.0 by default, 3.1.0 or 3.0.3 with `.spec_version(..)`. Served as JSON at the spec path.
_Avoid_: spec, raw document, the JSON (all three appear in older pages; `spec_path` and `embed_spec` keep their names)

**Operation**:
The document's entry for one route and method: parameters, body, responses, security, operation id, summary and tags.
_Avoid_: endpoint (the code's `Endpoint` type), published operation

**Operation id**:
An operation's `operationId`: the handler's function name with generic arguments stripped, deduplicated across modules; an explicit `operation_id` always wins.
_Avoid_: handler name, route name

**Webhook**:
A request the API sends to its users' servers, documented with `ApiRouter::webhook`: a `POST` with a name instead of a path. Written under `webhooks` in a 3.1 or 3.2 document; the crate neither serves nor sends it.
_Avoid_: callback, event route

**Inference**:
Reading an operation's parameters, body, responses and security from the handler's signature, so nothing is said twice. A handler whose argument or return type cannot describe itself does not compile.
_Avoid_: generation, reflection

**Route details**:
The metadata inference cannot see: summary, description, tags, operation id, `deprecated`, `hide`, security and extra responses, attached with `#[api(..)]` (which also reads `///` comments and `#[deprecated]`) or with a `Detail` through `.detail(..)` or a guard.
_Avoid_: annotations, route meta (the code's `RouteMeta`)

**Default summary**:
The summary derived from the handler's name when neither `#[api(summary)]` nor a doc comment gives one: `list_users` becomes "List users".

**Request schema** and **Response schema**:
The two descriptions of one Rust type: how serde deserializes it and how serde serializes it. When the shapes differ, the request side is published as a separate `…Input` component.
_Avoid_: DTO

**Default response**:
The OpenAPI `default` response, used when the status is known only at run time (`StatusCode`, `(StatusCode, T)`, a `WithRejection` rejection). The test client accepts any status for it.
_Avoid_: fallback response, catch-all

**Item schema**:
The schema of one item of a stream (`text/event-stream` and the sequential JSON media types `application/jsonl`, `application/x-ndjson`, `application/json-seq`): `itemSchema` under 3.2, `x-autodoc-item-schema` beside a string `schema` under 3.1 and 3.0.
_Avoid_: event schema

**Registry**:
One router's pair of schema generators (request side and response side) whose definitions become `#/components/schemas`.
_Avoid_: schema store, generator

### Extraction and errors

**Input**:
A handler argument that describes itself to the document by implementing `DocInput`: an axum or axum-extra extractor, a validated extractor or the user's own extractor.
_Avoid_: custom input (say "your own extractor" for one the user writes)

**Output**:
A handler return type that describes its responses by implementing `DocOutput`.
_Avoid_: response type (axum's `Response` documents nothing)

**Typed error**:
The `E` of a `Result<T, E>` handler: it implements `DocError`, lists its statuses once in `responses()`, and every handler returning it gets them.
_Avoid_: error response, app error

**DocContext**:
What every `describe` receives, through which an input, output or typed error adds bodies, parameters, responses and security requirements to its operation.
_Avoid_: doc builder

**Validated extractor**:
`Body<T>`, `Query<T>`, `Params<T>`, `Headers<T>`, `Cookies<T>` or `Upload<T>`: deserializes, runs garde's validation (or validator's, for the ones in `with_validator`), then calls the handler, answering failures with a request rejection.
_Avoid_: garde extractor, typed extractor

**Request rejection**:
The JSON body (`RequestRejection`: an `error` kind and `issues`) that validated extractors, `Auth` and `ApiKey` answer with: `validation` or `malformed` 400, `unsupported_media_type` 415, `payload_too_large` 413, `unauthorized` 401. Published in the document.
_Avoid_: validation error (that is one kind only)

**axum rejection**:
The plain-text 400, 413, 415 or 422 that axum's own extractors (`Json`, `Form`, `Path`, `Query`, `String`, `Bytes`) answer with, documented as text responses.
_Avoid_: request rejection

### Auth

**Auth**:
The bearer extractor `Auth<C>`: verifies a JWT with the `JwtKeys` in state and decodes its claims into `C`. A missing or invalid token gets 401 without saying why; `Option<Auth<C>>` makes the token optional.
_Avoid_: auth middleware, guard

**JwtKeys**:
The keys `Auth` verifies with and `sign` issues with: HMAC, asymmetric, or verifier-only (which cannot sign), held in state through `FromRef` together with the validation rules.
_Avoid_: JWT secret (only HMAC keys are secrets)

**Security scheme**:
A named way to authenticate under `components.securitySchemes`. `bearerAuth` is added by `Auth` and the scheme of an `ApiKeyAuth` type by `ApiKey`; others are declared with `SecurityScheme`.
_Avoid_: auth scheme

**Security requirement**:
An operation's `security` list of alternatives: every scheme inside one object is needed, any one object is enough, and the anonymous `{}` stays only when nothing is required.
_Avoid_: allow anonymous (removed in 0.2)

### Output and configuration

**OpenApi configuration**:
The `OpenApi` value passed to `ApiRouter::openapi(..)`: the document's info, servers, tags and extensions, the docs routes' paths, the provider, exclusions, exports and the run-time `enabled` switch.
_Avoid_: config, settings

**Docs routes**:
The three routes `finish` adds for each document: the docs page, the spec path and the client.
_Avoid_: openapi routes, internal routes, documentation routes

**Docs page**:
The interactive HTML reference at `path` (default `/openapi`), drawn by the provider; it loads the document from the spec path or holds it inline with `embed_spec(true)`.
_Avoid_: reference page, documentation page, API reference

**Provider**:
The choice of docs page renderer: `Provider::Scalar` (the default), `Provider::SwaggerUi`, or `Provider::None`, which serves only the document.
_Avoid_: renderer (a provider holds a renderer)

**Spec path**:
The route serving the document as JSON, `spec_path`, by default `{path}/json`.
_Avoid_: JSON path, document URL

**Client**:
The TypeScript source the crate generates from the document, served at `/client.ts` and exported with `export_ts`.
_Avoid_: SDK, Eden (Eden is Elysia's client the generated one imitates)

**Export**:
Writing an artifact to a file when the router is finished, in debug builds only unless `export_in_release(true)`: the client with `export_ts` or the document with `export_spec`. A failure is printed by `finish` or returned by `try_finish`.
_Avoid_: codegen, generate

**Test client**:
The in-memory client from `ApiRouter::test_client(state)`: calls routes without a server and panics when a route answers with a status its operation does not document and, after `check_bodies()`, with a JSON body that does not match its schema.
_Avoid_: client (that is the generated TypeScript client)

**Disabled build**:
A binary built with `AXUM_AUTODOC_ENABLED=false`: the documentation engine is left out, the user's code still compiles, builders do nothing, validation, `Auth` and `ApiKey` still run, and only the APIs that read the document are missing.
_Avoid_: disabled docs (that is the run-time `OpenApi::enabled(false)`, which only turns the docs routes off), compiled out

## Relationships

- An **ApiRouter** holds **documented routes**, **served-only routes** and **groups**; **finish** adds the **docs routes**.
- Each **documented route** yields one **operation** per method, built by **inference** from its **inputs**, **output** and **typed error**, plus its **route details**.
- A **hidden route** and an **excluded route** are served but have no **operation** in the **document**.
- **Validated extractors**, **Auth** and **ApiKey** answer failures with a **request rejection**; axum's own extractors with an **axum rejection**.

## Flagged ambiguities

- "Spec", "the JSON" and "raw document" were used for the **document**; resolved: say document, keep the `spec_path` and `embed_spec` names.
- "Reference page", "documentation page" and "Scalar API reference" were used for the **docs page**; resolved: docs page.
- "Public route" meant both a documented route and one that needs no credentials; resolved: **anonymous route** for the second.
- An earlier line called a hidden route "a documented route marked `hide`", but a hidden route has no operation in the document; resolved: a hidden route is not a documented route.
- "Enabled" names three switches: the build-time **disabled build**, the run-time `OpenApi::enabled(false)`, and `client_path(None)`; say which one.
- "Client" names the generated **client** and the **test client**; always say "test client" for the second.
- "Renderer" names the docs page renderer and the client renderer; say which one.
- "Rejection" names the **request rejection**, the **axum rejection**, an extractor's `Rejection` type and `WithRejection`; say which one.
