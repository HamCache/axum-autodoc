# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/HamCache/axum-autodoc/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/HamCache/axum-autodoc/releases/tag/v0.1.0
