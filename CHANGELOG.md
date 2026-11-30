# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/HamCache/axum-autodoc/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/HamCache/axum-autodoc/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/HamCache/axum-autodoc/releases/tag/v0.1.0
