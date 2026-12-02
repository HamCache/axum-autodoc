# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Repository only: the document compatibility fixtures are one JSON file per test file (38 files, each an object keyed by `{test_name}.{document|served}.{n}`) instead of one file per pinned document (616 files). Each entry is still compared byte for byte, key order included, and `AXUM_AUTODOC_CAPTURE_COMPAT` and `AXUM_AUTODOC_RECAPTURE_COMPAT` work as before. Both crates now exclude `/tests/`, anchored to the package root, so a nested `tests/` folder elsewhere stays in the package.

## [0.3.4] - 2026-12-02

A patch release: the published packages no longer carry the test suite. It changes no code and no public item.

### Fixed

- The `axum-autodoc` package no longer includes its `tests/` folder (the compatibility fixtures, the compile-fail cases and the test keys). 0.3.3 shipped 693 test files, which made the crate 361 KiB; it is now 96 files and 170 KiB (the compressed `.crate` file). The `axum-autodoc-macros` package excludes its `tests/` folder the same way and is 8 files and 19 KiB. The README, the licenses, `src` and the examples stay in the packages.

### Changed

- CI's `package` job fails when `cargo package --workspace --list` names a path under `tests/`, so a manifest that loses its `exclude` is caught before a release.

## [0.3.3] - 2026-12-02

A patch release: more of axum's response forms are documented, every public item has rustdoc with feature badges on docs.rs, the guide's TypeScript snippets are checked against the generated clients, and the documented types are tested against what axum sends. It removes and renames no public item, and a handler that compiled in 0.3.2 gets the same document.

### Added

- Response tuples of one to sixteen parts are documented, each with no lead, a leading `StatusCode`, a leading `http::response::Parts` or a leading `Response<()>`. Before, a tuple of more than four parts was a compile error with no hint. A part may also be an `Option` (its headers become optional), `()`, `Extensions`, axum's `Extension` or a nested tuple of parts. A leading `Parts` or `Response<()>` moves the body to `default`, as a leading `StatusCode` does, since the status is not known from the type.
- `axum::response::NoContent` is documented as `204` with no content, as the crate's own `NoContent` is.
- A bare `axum::http::Extensions` (an empty `200`, as `Extension<T>`) and `bytes::buf::Chain<T, U>` (a `200` `application/octet-stream` body, as axum sends it) are documented as responses.
- axum-extra's `JavaScript<T>`, `Css<T>` and `Wasm<T>` (with the `extra` feature) are documented: what `T` documents, under `application/javascript`, `text/css` or `application/wasm`.
- `Response<B>` for every body type, and `http::response::Parts` returned alone, document nothing, as `axum::response::Response` does. Add what they return with `#[api(response(..))]` or `Documented`.
- More error types in `Result<T, E>`:
  - `axum::response::ErrorResponse` (and so `axum::response::Result<T>`) documents an empty `default`.
  - `String`, `&'static str`, `Box<str>`, `Cow<'static, str>` and `Json<E>` document a `200`, because axum sends them with status 200. The guide says so and points to `(StatusCode, Json<E>)` or a derived `DocError` for a real error status.
  - axum's rejections (`JsonRejection`, `FormRejection`, `QueryRejection`, `PathRejection`, `BytesRejection`, `StringRejection`, `ExtensionRejection` and the others the enabled features reach, `MultipartRejection` and `MultipartError` with `multipart`, and axum-extra's `TypedHeaderRejection`, `QueryRejection`, `OptionalQueryRejection` and `FormRejection` with `extra`) document each status they can produce, with a `text/plain` body.
- Every new type has its empty twin in the disabled build (`AXUM_AUTODOC_ENABLED=false`), so a bound that names it compiles in both builds.
- The guide's coverage tables list every new type, the error-responses guide explains the `200` trap, and the custom-extractors guide names `Documented` as the way to document your own response part.
- Rustdoc on every public item of both crates, a short crate summary, and a compiled example (doc test) reaching every public type and method a user calls. docs.rs shows a feature badge on each item that needs a feature.
- `DocTypedHandler`, the bound of the `typed_*` methods, is exported beside `DocHandler` (with the `extra` feature, in both builds).
- Three runnable examples: `responses` (every response form, `--features macros,extra`), `errors` (every error type, `--features macros`; add `extra,multipart` for the axum-extra and multipart rejections) and `inputs` (the axum and axum-extra extractors, `--features macros,extra,multipart`). The guide's snippets of them are checked against the compiled code.

### Fixed

- The guide's TypeScript snippets are fixed where the generated client rejected them: the POST example no longer passes a query, users ids are UUID strings, and the date example reads a real `created_at` date-time field (the users example gains it, and the client types it as a `Date`).
- The compatibility guide names axum-extra's `typed-routing` feature.
- The WebSocket description reads the same in the users example, the websocket example and the guide: "Every chat message is answered with its number and the same text; a frame that is not a chat message is skipped."

### Changed

- Repository only: new tests prove each documented type against what axum sends on the wire (status, content type and required headers), compare every example and test router's document byte for byte with the 0.3.2 fixtures, check that the disabled build names every documented type, and add trybuild cases for the tuple forms and tests for `method_not_allowed_fallback`, `reset_fallback`, the `$subscribe` path segment of the TypeScript client and the `AXUM_AUTODOC_ENABLED` typo error of `build.rs`.
- Repository only: CI type-checks the guide's TypeScript snippets against the generated clients, builds the docs warning-free on stable, builds them with `docsrs` on nightly (allowed to fail), builds the new examples under their own features, and checks the macros crate for an unused dependency. CONTRIBUTING's local commands set `CARGO_BUILD_WARNINGS=deny` as CI does.
- No public item is removed or renamed, and the MSRV stays 1.89.

## [0.3.2] - 2026-12-02

A patch release: the workspace moves to Rust edition 2024 and is tested on Rust 1.100, four focused examples and run commands for the guide pages are added, and the README is shorter, with no change to the public API.

### Added

- Four focused runnable examples, each with its run command in the guide page for its topic:
  - `event_stream`, Server-Sent Events: `cargo run -p axum-autodoc --example event_stream --features sse`.
  - `websocket`: `cargo run -p axum-autodoc --example websocket --features ws`.
  - `upload`, multipart: `cargo run -p axum-autodoc --example upload --features multipart`.
  - `typed_paths`, axum-extra typed paths: `cargo run -p axum-autodoc --example typed_paths --features extra`.
- The guide gives run commands for the `readme` and `jwt_keys` examples too.

### Changed

- The README is now a short page: the pitch, install, the feature table and compatibility, and a link from each topic to its page on the docs site. Every other topic lives in the guide.
- Repository only: CI runs the `api_surface` example in both builds and the `jwt_keys` example, and the docs snippet check also covers the README.
- The workspace is on Rust edition 2024 (internal: a crate on edition 2021 is unaffected, which the new downstream job checks) and resolver 3.
- CI has three new jobs: `rust-1-100-0` (clippy and tests on Rust 1.100.0), `stable` (the same on the latest stable, allowed to fail) and `downstream` (builds a crate on edition 2021 against the library).
- The docs state the support as 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x. The MSRV rises only when a dependency needs it or a language feature removes real code, never in a patch release, and each rise is announced in the changelog.
- The public API and the MSRV (1.89) are unchanged.

## [0.3.1] - 2026-12-01

A patch release: response fixes, a client type change, four deprecations and the documented limits of 0.3.

### Fixed

- `Detail::response_with` keeps the response headers a body type declares (for example `(TypedHeader<ETag>, Json<T>)`). A response header declared on a generic `#[api_impl]` method creates its status when the body adds none (302 `Redirect`, 204 `StatusCode`, 200 `Response`).
- A status declared by more than one source (both sides of a `Result`, an extractor's rejection and a typed error) lists every media type, a `oneOf` where schemas differ, every header once (matched case-insensitively, required only when every source requires it) and the last non-empty description. An empty placeholder response no longer changes it. Before, the first response won.
- Under OpenAPI 3.0, `.license("MIT")` writes `info.license.url` as `https://spdx.org/licenses/MIT.html` for a single SPDX id (3.0 has no `identifier` field). Expressions, `LicenseRef-` and `DocumentRef-` ids get no url, and an explicit `license_url` is unchanged. The id must be an exact, case-sensitive SPDX id.
- `Status<N, T>` describes its response with N's reason phrase (for example "Unprocessable Entity" for 422) instead of "OK", including after a merge. `Either` outputs with a side that has no headers keep the other side's headers optional, as in 0.3.0.
- Two sentences of the 0.3.0 notes were wrong and are corrected in place. The `Headers<T>` sentence now says that under `#[serde(flatten)]` an alias is matched only in lowercase and a non-string field answers `400`. The `nest` and `merge` sentence no longer claims the document equals one written with `group`; only the names of shared schemas can differ.
- Repository only: the users example lints with zero warnings at 3.2.0, 3.1.0 and 3.0.3. `e2e/lint.ts` generates the Redocly ignore file from the document, and a warning now fails the lint.

### Changed

#### Client types

The client types a status as every body it can carry, not only the first. A union is listed in media-type order, and an identical type is listed once.

- An extractor 400 beside a typed error 400 goes from `Err<400, string>` to `Err<400, ApiError | string>`.
- A shared `default` from a `Result` with different bodies: `Ok<number, User> | Err<number, User>` becomes `Ok<number, User | ApiError> | Err<number, User | ApiError>`.
- A caller narrows `error.value` before reading a field:

```ts
const result = await api.users.post(body);
if (result.error?.status === 400) {
  const failure = result.error.value;
  const message = typeof failure === "string" ? failure : failure.message;
}
```

- A client regenerated from an unchanged router changes only where 0.3.0 dropped a body. The users example's client is byte-identical.

### Deprecated

- `Method::accepts_body` and `Documented::into_inner` have no replacement; `Operation::has_tag` and `Parameter::describe` give way to the public `tags` and `description` fields. All four are removed in 0.4.0.

### Documented limits

- `Headers<T>` under `#[serde(flatten)]`: a `#[serde(alias)]` name is matched only when written in lowercase (write the alias lowercase), and a non-string field needs `deserialize_with` (a plain `u32` gets `400`).
- A security scheme whose only flow is `deviceAuthorization` is written with `flows: {}` under 3.0 and 3.1, so those versions show no way to get a token; add another flow or publish 3.2.
- `nest` and `merge` keep every operation's `$ref` on its own Rust type's schema, but identical schemas can be published twice under different names, and two different types with identical schemas can share one name.
- Below 3.2 a linter flags the stream item schema as unused, and `redocly bundle --remove-unused-components` drops it and leaves `x-autodoc-item-schema`'s `$ref` dangling; publish 3.2 or skip pruning.
- A linter flags WebSocket message schemas as unused in every version, because only `x-autodoc-websocket` refers to them.

## [0.3.0] - 2026-12-01

### Migrating from 0.2

Each item is a breaking change with its fix. The 0.2 `examples/` (readme, jwt_keys and the users service) compile against 0.3 unchanged, and the 0.2 users service, built against 0.3 and served beside the one built against 0.2, answers a document that differs only by `style: cookie` on the two cookie parameters and a `Cache-Control` header on the event stream (measured by diffing both).

- `ApiRouter::route(method, path, handler)` is now `route_method(method, path, handler)`. `route(path, method_router)` takes axum's shape, with `axum_autodoc::routing::get(a).post(b)` as the method router. Rename the call: `.route(Method::Get, "/x", h)` becomes `.route_method(Method::Get, "/x", h)`, or write `.get("/x", h)`.
- `Method` (which gains `Connect`), `ParameterLocation`, `openapi::Json` (the schema value) and `error::SignTokenError` are `#[non_exhaustive]` (the internal `PathPattern` is too, but it is not public). An exhaustive `match` on one needs a `_ =>` arm, and `Method::ALL` now has nine entries. `DocsPage` is new in 0.3 and is `#[non_exhaustive]` from the start, so nothing of yours breaks.
- `axum_extra::extract::JsonLines<S>` as a handler argument needs `S: JsonSchema` and as a return type needs the stream's `Ok` item to be `JsonSchema`, because the item schema is documented now. Derive `JsonSchema` on the item type.
- `impl FromRequestParts for Headers<T>` now needs `T: JsonSchema` (it was `DeserializeOwned + Validate + Send`), because the header names come from the schema. Only a use of `Headers<T>` outside `ApiRouter` is newly affected; a documented handler already needed it. Derive `JsonSchema` on `T`.
- `Headers<T>`: the `FromRequestParts` impl now requires `T: 'static` (already implied for any `T` used as a handler argument), so the flattened-field names are computed once per `T` and cached instead of on every request. Only a direct `from_request_parts` call with a non-`'static` `T` is affected.
- The TypeScript client's `createClient` option `fetch` (the fetch function) is now `fetcher`, and `fetch` is a default `RequestInit` for every call, as in Eden Treaty. Rename `createClient(url, { fetch: myFetch })` to `createClient(url, { fetcher: myFetch })`.
- Date fields (`format: date-time` and `date`) are typed `Date` in the client and revived from the response, and request bodies accept `Date | string`. Read them as `Date`, or pass `parseDate: false` to `createClient` to keep strings.
- The client leaves out CONNECT and TRACE operations, because the Fetch standard forbids those methods. The document still lists them. Call such a route with another HTTP client.
- `Detail` no longer implements `Eq` (it keeps `PartialEq`). Drop an `Eq` bound on a type that holds a `Detail`.
- With `AXUM_AUTODOC_ENABLED=false`, `ScalarRenderer` and `SwaggerRenderer` are now the same types as with docs on (they implement `DocsRenderer` and have the same public fields), so `Provider::custom(SwaggerRenderer::default())` compiles in both builds. The disabled stand-ins no longer derive `Eq`, which the enabled types never had: drop an `Eq` bound on them in a disabled build.
- `OpenApi` and `Provider` no longer implement `PartialEq` (they can hold closures and a custom renderer), and their `Debug` is written by hand. Compare the served document instead.
- A route of yours on a docs route path (`/openapi`, `/openapi/json`, `/client.ts`, or the paths you set), whichever method, is now `FinishError::RouteConflict { path }` from `try_finish`, and `finish` prints it and serves without that docs route. The same holds for a route of yours that only serves, with nothing documented: `route_service`, `get_service` and the other method services, `any(..).fallback_service(..)`, and a `nest_service` whose prefix is a docs path or contains one (`nest_service("/openapi", ..)` claims `/openapi/json`; `/openapi-assets` does not). In 0.2 it panicked or merged methods onto the docs path. Move your route or change `path`, `spec_path` or `client_path`.
- Under `.openapi_version("3.0.x")` the document is now a valid OpenAPI 3.0 document: every schema is written in the 3.0 dialect (below). Documents that relied on 3.1 keywords under a 3.0 version change.
- The minimum supported Rust version is 1.89 (it was 1.88): a dev-dependency, `uuid` 1.29, needs it, and the MSRV check now builds every target.
- The docs live at https://axum-autodoc.hamcache.work/ with base `/` (they were under the GitHub Pages project path). Update bookmarks and links; the crate's `homepage` points there.

### Added

- `axum_autodoc::routing` with `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `trace`, `connect`, `any` and `on`, returning an `ApiMethodRouter` that chains like axum's (`get(a).post(b)`) and carries each method's documentation, plus `MethodFilter`. `ApiRouter::route(path, method_router)` takes it. `on(filter, h)` documents exactly the methods in the filter, and `any(h)` documents GET, POST, PUT, PATCH and DELETE with the method appended to each operation id (`proxy_get`, `proxy_post`); HEAD, OPTIONS, TRACE and CONNECT are served undocumented.
- `ApiRouter::connect(path, handler)` beside the other method shortcuts, and `Method::Connect`, written as `additionalOperations: { CONNECT: .. }` under 3.2 and left out of 3.1 and 3.0.
- axum's remaining routing API on `ApiRouter` and `ApiMethodRouter`, served but not documented: `route_service`, `nest_service`, `fallback`, `fallback_service`, `method_not_allowed_fallback`, `reset_fallback`, `layer`, `route_layer` and a method router's `fallback_service`. `axum_autodoc::routing` also has the free service functions `get_service` to `connect_service`, `on_service` and `any_service`, which start an `ApiMethodRouter` from a service.
- `ApiRouter::nest(path, router)` and `merge(router)`. Each router keeps its own schemas until `document()` builds the document, so two modules can each define a different `User`: the second is renamed `User2`, `User3` and its references rewritten. A nested `/` route documents as the prefix with no trailing slash, `merge` does not prefix paths (as in axum), and the outer router's `tag` and `guard` apply to nested and merged routes. Each route of nested routers documents as it would in one router written with `group`; only the names of shared schemas can differ. Every operation's `$ref` resolves to the schema of its own Rust type (pinned by a property test), but identical schemas can be published twice under different names, and two different types with identical schemas can share one name; a name the union minted (`User2`) is reused only for the type it was minted from, and a self-referencing type merged into a third router reuses its earlier `Tree2`. An outer `guard` or group scope with a body schema resolves on absorbed routes and on routes added after them, `.detail(..)` right after `nest` or `merge` covers every absorbed route (and a whole group that contains a nest), the outer router's `OpenApi` wins while the inner router's `openapi(..)` and `map_docs(..)` are ignored, and the inner router's own routes keep its `schema_settings`, while an outer guard or group scope's body and a `.detail(..)` right after `nest` or `merge` are generated under the outer router's `schema_settings` and share their component with the outer router's own routes (an outer `Problem` the outer router already uses before the nest or merge, in a guard's body or an earlier route, stays `Problem` beside an inner router's different `Problem`; otherwise the router that defines it first keeps the name, as for any two routers). `route_service` and `nest_service` inside a `group` take the group prefix (a missing leading slash is added, as `route` does); `merge` takes none.
- `ApiRouter::model::<T>()` publishes a schema no route references, and `ApiRouter::schema_settings(|settings| ..)` adjusts the schemars settings of both generators. It panics when called after the first route, guard, detail or model, an inline-only guard or model included.
- axum-extra typed paths, behind `extra`: `typed_get` to `typed_connect` document a `TypedPath` argument's fields as path parameters, and `route_with_tsr` documents the canonical path and serves the trailing-slash twin as an undocumented `308`; the twin counts as taken, so a twin on a docs path is `FinishError::RouteConflict` like any other route.
- `#[derive(DocError)]` documents one response per variant of an error enum: `#[doc_error(status = ..)]` per variant (a variant without it does not compile), the variant's `///` line as the description and an optional enum-level `#[doc_error(body = ..)]` as the shared JSON body.
- `#[api(response(status, "description", body = T, header("name", T, "description"), example("name", "{..}")))]` documents a typed body, declared headers and named examples for any status, and `#[api(example("name", "{..}"))]` a request example; the JSON is checked at compile time and a name defaults to `default`.
- A handler returning `impl IntoResponse` compiles when a `#[api(response(.., body = T))]` names its body: the macro wraps it in `Documented`, a public wrapper (`Documented::new(..)` by hand, without the `macros` feature). Without one the compile error names the fix. Methods inside `#[api_impl]` follow the same rule; inside a generic `impl`, an opaque method may name the impl's generics and `Self` in its body and headers, and the document is written per instantiation (`Repo<u32>` and `Repo<String>` both compile; lifetime, const and `where` generics, unsized `where T: ?Sized` bounds and `where` predicates on `Self` work).
- `#[api_impl]` on an `impl` block lets its methods carry `#[api]`; in a generic impl, `Self` in an inline parameter bound (`impl<T: Tagged<Self>> Repo<T>`) is read like the same bound in a `where` clause; `#[api]` on a method without it is a compile error that names `#[api_impl]`. `Self` in a method's body or header schema means the impl's type. In a generic `#[api_impl]`, a method that does not return `impl IntoResponse` and whose `body` or `header(..)` schema names the impl's generics (or `Self`) is a compile error on that schema: "a body or header naming the impl's generics needs `-> impl IntoResponse` in a generic #[api_impl]". A `status` outside 100 to 599 in `response(..)` or `doc_error(status = ..)`, a `status` on a `DocError` enum, a `body` on a variant and a second `#[api]` on one function are compile errors too.
- `Detail::response_with::<T>(status, description)`, `response_header::<T>(status, name, description)`, `response_summary`, `request_example`, `response_example` and `security_scopes` for the builder style.
- `SecurityScheme::OAuth2` (with `openapi::OAuthFlows` and `OAuthFlow`), `OpenIdConnect` and `MutualTls`, declared with `OpenApi::security_scheme`, and `OpenApi::security_scheme_description(name, text)` to describe any registered scheme. Under 3.0.3, which has no `mutualTLS`, those schemes and every requirement naming them are left out.
- `OpenApi::transform(|document| ..)` rewrites the serialized document before it is served or exported; transforms run in call order and the served keys come out alphabetical. The client is rendered from the document before the transform.
- `OpenApi::export_spec(path)` writes the served document to a file at `finish`, and `export_in_release(true)` lets both `export_ts` and `export_spec` run in release builds. A write failure is `FinishError::Export`.
- `Provider::custom(renderer)` serves your own docs page from a `DocsRenderer` that receives a `DocsPage`; both are public at the crate root.
- `ApiRouter::map_docs(|docs| ..)` layers only the docs, spec and client routes, for example to protect them. Only the outer router's hooks run.
- `FinishError::RouteConflict { path }`: the docs routes are checked against every documented path, nested, hidden and excluded ones included, whatever the method.
- OpenAPI 3.2 output: `style: cookie` on cookie parameters, `additionalOperations` for CONNECT, and the document model now carries `$self`, server names, tag `summary`, `parent` and `kind`, and response `summary`, all written under 3.2 only (set the ones without a builder with `OpenApi::transform`). Response headers and named media-type examples are written under every version.
- Response headers are documented where the type knows the name: `Redirect` as `Location`, a `TypedHeader` response part under its own name, the cookie jars as `Set-Cookie`, `Attachment` as `Content-Disposition` and `EventStream` as `Cache-Control`. `HeaderMap`, header arrays and `AppendHeaders` stay silent because their names are known at run time only.
- A response lists each header once, whatever its casing (`Location` and `location` are one entry): the first spelling written is kept, the header is required if any source requires it, and the later schema wins, and the later description when it has one. This covers typed headers, the built-in ones (`Location`, `Cache-Control`, `Set-Cookie`), `#[api(response(.., header(..)))]` and `Detail::response_header`. A `Detail::response_header` (which documents its header as optional) over a built-in required header leaves it required. `Either` keeps its own rule below.
- `Either<A, B>` to `Either8` as a response: when two sides answer the same status, their response headers are merged, and a header is required only when every side answering that status requires it (`Either<Attachment<String>, Json<u8>>` documents `Content-Disposition` as optional).
- `BytesMut` as a binary body in both directions, axum's `Form<T>` as a `200 application/x-www-form-urlencoded` response, and `JsonLines` items documented from `T` (as an extractor) and from the stream's `Ok` item (as a response).
- Sequential media types match on type and subtype, so `application/jsonl; charset=utf-8` gets `itemSchema`. A `TypedHeader` for `Content-Length`, `Age`, `Access-Control-Max-Age` or `Max-Forwards` is an integer with `minimum: 0`.
- Query and path parameters are read through `allOf`, `oneOf` and `anyOf`, so a `#[serde(flatten)]` enum or an optional flattened struct keeps its parameters. A nested object stays one parameter.
- TypeScript client, in the style of Eden Treaty: a call takes the body, then `{ query, headers, fetch }` (`{ query, headers, fetch }` alone for GET and HEAD) with `query` typed from the route's query parameters; `createClient(url, config)` takes `headers` (an object, a function of the path or an array of either), `fetch` (a default `RequestInit`), `fetcher`, `onRequest`, `onResponse`, `throwHttpError` and `parseDate`; an `onResponse` hook that returns a value (not `undefined` or `null`) supplies the call's `data`, as in Eden Treaty: the first such hook wins, later hooks do not run, the body is not parsed or date-revived, and the value comes back with `error: null` even on a non-ok status and without `throwHttpError`; results carry `headers` and `response` next to `data`, `error` and `status`; `Data<F>` and `ErrorOf<F>` name a call's success and error types; a bare host gets `http://` for localhost and 127.0.0.1 and `https://` otherwise; models published with `model` are exported as types; WebSocket messages revive their date fields (`Date`, or strings under `parseDate: false`) and a union revives only the dates of the variant the value matches (a variant written as a `$ref` with a tag property, as schemars writes an internally tagged newtype, is matched by its tag, and a `$ref` with sibling fields revives the dates of the target and of the siblings; a string that could be a date or a plain string stays a string, and a literal variant's values stay strings even when one parses as a date); the client exports every runtime helper (among them `segment`, `openSocket`, `callable`, `createSender`, `reviveDate` and `reviveVariants`), so it passes `tsc --noUnusedLocals` whatever the API.
- `examples/api_surface.rs`, which touches every public builder, macro and extractor and compiles in both the enabled and the disabled build, and a guide page for error responses, composition and the 0.3 surface throughout the documentation.

### Changed

- `Form<T>` (axum's and axum-extra's) documents a query for GET and HEAD and a request body for every other method, OPTIONS, TRACE and CONNECT included, as axum reads it.
- OpenAPI 3.0 output: under any 3.0.x version every schema is downgraded to the 3.0 Schema Object. Type arrays with `null` become the type plus `nullable: true` and multi-type arrays become `anyOf`; a `null` branch of `anyOf` or `oneOf` becomes `nullable` on the parent (documentation-level in 3.0, since `nullable` binds only beside `type`); `const` becomes a one-value `enum`; `contentEncoding: base64` becomes `format: byte` and an octet-stream `contentMediaType` becomes `format: binary`, other content keywords are dropped; `examples` becomes `example`; numeric exclusive bounds take the boolean form; a `$ref` with siblings becomes `allOf: [{ $ref }]` plus the siblings; 3.1-only keywords (`$defs`, `prefixItems`, `if`/`then`/`else`, `unevaluated*` and so on) are dropped; an array without `items` gets `items: {}`; and `info.license.identifier` is not written. The users example under 3.0.3 lints with 0 Redocly errors (it had 11). 3.1 and 3.2 output is unchanged.
- Cookie parameters carry `style: cookie` under 3.2 (0.2 left it out). Redocly 2.85 still rejects it, so the e2e lint excepts those two parameters by name.
- A `#[serde(flatten)]` field of `Headers<T>` matches header names case-insensitively like every other field, whether it is required, `Option` or `#[serde(default)]`; names come from the schema of `T`. Under `#[serde(flatten)]` a `#[serde(alias)]` name is matched only when it is written in lowercase (without `flatten`, an alias matches in any case), so write the alias in lowercase; a non-string field under `#[serde(flatten)]`, such as a plain `u32`, answers `400` (serde buffers flattened content), so give it `deserialize_with`.
- CI checks each feature on its own and builds all targets on the MSRV; the users example serves the version `OPENAPI_VERSION` names and CI lints 3.2.0, 3.1.0 and 3.0.3.
- The documentation moved to https://axum-autodoc.hamcache.work/ and every page has its own description, canonical URL and structured data; the site writes `llms.txt` and `llms-full.txt`.

## [0.2.0] - 2026-11-30

### Added

- `Status<CODE, T>` to answer with another success status, and documentation for `StatusCode`, `(StatusCode, T)` (a `default` response), `Redirect` (`303`, `307`, `308`), `Response` and header-part tuples (`HeaderMap`, `[(K, V); N]`, `AppendHeaders`).
- `Upload<T>` and `File` for `multipart/form-data` forms with garde validation and documented `400`/`413`/`415`; plain `Multipart` is documented as a multipart object body (feature `multipart`).
- `EventStream<T>` for server-sent events. Under OpenAPI 3.2 each event is described by `itemSchema` (`data` required, with `contentMediaType` `application/json` and `contentSchema` `T`; optional `event`, `id`, `retry`); under 3.1 and 3.0 the schema of one event is `x-autodoc-item-schema`. Plain `Sse` is documented as `text/event-stream` (feature `sse`).
- `Socket<In, Out>`, `SocketConnection` and `SocketUpgrade` for typed JSON WebSockets, documented as `101` with `x-autodoc-websocket`; plain `WebSocketUpgrade` is documented too (feature `ws`).
- `Headers<T>` and `Cookies<T>` validated extractors documented as header and cookie parameters (feature `garde`).
- Asymmetric `JwtKeys` constructors: `rsa_pem`, `ec_pem`, `ed_pem` and the verifier-only `rsa_verifier_pem`, `ec_verifier_pem`, `ed_verifier_pem` (feature `jwt`).
- `DocContext::require_security(name)` for a custom input that requires a scheme declared elsewhere; it compiles with the documentation engine disabled too.
- `ApiRouter::test_client(state)` with `TestClient`, `TestRequest` and `TestResponse`, an in-memory client that fails on an undocumented status (feature `test-client`).
- TypeScript client: `default` responses, `FormData` uploads, `AsyncIterable` event streams and a typed `subscribe()` for WebSocket routes.
- Documentation pages for uploads, event streams, WebSockets, testing and compatibility, and a `jwt_keys` example.
- OpenAPI 3.2.0 is the default document version. `.openapi_version("3.1.1")`, `"3.1.0"` or `"3.0.3"` write that version instead. Cookie parameters carry no `style: cookie` yet.
- axum coverage: `StatusCode`, `(StatusCode, T)` with `String`, `&'static str` or `Json<U>`, `Infallible`, `Response` (a `default` response with no content) and `Redirect` as `Result` errors; `Result<T, T::Rejection>` extractors (the input is documented, the 4xx rejections are dropped because the handler decides); `Bytes`, `Vec<u8>`, `Box<[u8]>`, `Cow<[u8]>`, `&[u8]`, `[u8; N]` and `Body` as binary responses and `Cow<str>`/`Box<str>` as text; `Version`, `Parts`, `NestedPath`, `RawForm` (a form body plus `400`/`413`/`415` on every method but `GET`), `RawPathParams` and `Body` as extractors; `HeaderMap`, `[(K, V); N]`, `AppendHeaders` and `Extension<T>` alone and as parts of tuples of up to four parts, with or without a leading `StatusCode`.
- axum-extra 0.12 behind the new `extra` feature: `TypedHeader<H>` (a required header parameter), `CookieJar`, `SignedCookieJar`, `PrivateCookieJar`, `Host` (documents `400`), `Query<T>`, `OptionalQuery<T>`, `Form<T>`, `WithRejection<E, R>` (documents `E`'s input and a `default` response for its rejection), `JsonLines` (`application/jsonl`: `itemSchema` `{}` under 3.2, a string schema plus `x-autodoc-item-schema` under 3.1 and 3.0; `application/x-ndjson` and `application/json-seq` change form the same way), `ErasedJson` (open JSON schema plus `500`), `Attachment<T>` and `Either` to `Either8` as a union of both sides (as an input, each side's security is a separate alternative with the operation's required schemes added to it, and the anonymous `{}` appears only when a side needs none and nothing is required).

### Changed

- Breaking: the default document version is now `3.2.0` (it was `3.1.1`). `.openapi_version("3.1.1")` restores the 0.1 output.
- A path segment named `subscribe` gets a `$` prefix in the TypeScript client (`/chat/subscribe` becomes `api.chat.$subscribe`), as segments named after an HTTP method already did.
- The TypeScript client reserves more type names; a schema named `FormData`, `AsyncIterable`, `AsyncGenerator`, `ReadableStream`, `Uint8Array`, `TextDecoder`, `WebSocket`, `CloseEvent`, `Event`, `Socket`, `SocketOptions`, `SocketEvents` or `EventMode` is renamed with a trailing `_`.
- Cookie parameters appear in the JSDoc of a TypeScript call only, since the client cannot send them.
- Breaking: `axum_autodoc::error::SignTokenError` is now an enum with the variants `VerifyOnly` and `Encode`, where it was a struct, so code that built or matched the struct must match the variants.
- Breaking: every security scheme an operation requires (a required input, `cx.security_scheme`, `cx.require_security`, `cx.operation().require_security`, a route's `.detail(..security..)` and a group's `guard`) is now one requirement object, so all of them are needed: `Auth<C>` beside an API-key extractor is `[{"apiKeyAuth": [], "bearerAuth": []}]`, where it was `[{"bearerAuth": []}, {"apiKeyAuth": []}]` (either one). `Either` sides and `Option` stay separate alternatives, each with the required schemes added; alternatives are listed with the fewest schemes first, then by name. A route with one scheme is documented as before.
- Breaking: `openapi::Operation::allow_anonymous` is removed. It prepended `{}` regardless of what else the operation required; describe an optional requirement with `require_one_of(&[requirement, SecurityRequirement::new()])` instead, which adds `{}` only when nothing else is required.
- `InvalidJwtSecret`'s message now reads `invalid JWT key: …`, as it also covers the asymmetric key constructors.

### Fixed

- An `Option<Auth<C>>` (or any optional input that asks for security) no longer adds the anonymous `{}` alternative when the operation requires security elsewhere: through another input before or after it (`async fn h(_: Option<Auth<A>>, _: Auth<B>)`), a custom input calling `cx.operation().require_security(..)` with the same or another scheme, a route's `.detail(..security..)` or a group's `guard`. The document no longer depends on the order of the handler's arguments.

## [0.1.0] - 2026-11-30

### Added

- `ApiRouter` with `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `trace` and `route`.
- Separate request and response schemas: requests follow deserialization rules, responses follow serialization rules (`Option<T>` fields in responses are required and nullable). Types that differ between the two get a `…Input` component.
- Every schema lives in `components.schemas` and is referenced with `$ref`; only schemas reachable from a documented operation are published, so hidden and excluded routes leak none.
- Path parameters from scalars, structs (by field name), tuples (by position), `#[serde(flatten)]` structs and wildcards.
- Every status axum's own extractors can return (`400`, `413`, `415`, `422`) documented as plain-text responses.
- Handlers with up to 16 arguments.
- `operationId` and a default summary from the handler function name, deduplicated across modules; explicit ids always win over derived ones.
- Elysia-style `OpenApi` configuration: `path`, `spec_path`, `provider`, `exclude_*`, `enabled`, `embed_spec`, `openapi_version`, info, contact, terms of service, license, servers, tags, external docs and `x-` extensions.
- Scalar (default, pinned to 1.79.0) and Swagger UI (pinned to 5.35.0) documentation pages, with Swagger light and dark themes.
- `group`, `tag`, `guard` and `detail` for per-route and per-group metadata, including response description overrides.
- `#[api]` macro (feature `macros`) reading doc comments, `#[deprecated]` and options such as `tag`, `operation_id`, `response` and `hide`, for plain and generic handlers.
- `Body<T>`, `Query<T>` and `Params<T>` with garde validation and documented `400`/`413`/`415` (feature `garde`); `Query<T>` reads repeated keys as arrays.
- `Auth<C>` and `Option<Auth<C>>` bearer extractors and `JwtKeys` (HMAC only) with automatic security schemes and a `401` whose body never says why a token was refused (feature `jwt`).
- Typed TypeScript client served at `/client.ts` and exported with `export_ts` in debug builds (feature `ts`), with JSDoc, typed header parameters and bodies sent in each route's media type.
- Public `DocInput`, `DocOutput`, `DocError` and `DocContext` for custom extractors and responses, the document model in `openapi` and every error type in `error`.
- `AXUM_AUTODOC_ENABLED=false` at build time removes the whole documentation engine from the binary while keeping the public API source-compatible, and `axum_autodoc::ENABLED` reports the compiled mode.

[Unreleased]: https://github.com/HamCache/axum-autodoc/compare/v0.3.4...HEAD
[0.3.4]: https://github.com/HamCache/axum-autodoc/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/HamCache/axum-autodoc/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/HamCache/axum-autodoc/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/HamCache/axum-autodoc/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/HamCache/axum-autodoc/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/HamCache/axum-autodoc/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/HamCache/axum-autodoc/releases/tag/v0.1.0
