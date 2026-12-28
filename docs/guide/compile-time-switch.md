---
title: "Compile out OpenAPI from axum release builds"
description: "Turn the axum-autodoc documentation routes off at runtime, or keep the engine out of the binary with AXUM_AUTODOC_ENABLED=false at build time."
---

# Compile-time switch

`OpenApi::enabled(false)` turns the documentation routes off at runtime. To keep the documentation engine out of the binary entirely, switch it off when building. [Production](/guide/production) compares the two with protecting the routes.

## Turn it off

::: code-group

```toml [.cargo/config.toml]
[env]
AXUM_AUTODOC_ENABLED = "false"
```

```sh [command line]
AXUM_AUTODOC_ENABLED=false cargo build --release
```

:::

Accepted values are `true`/`false`, `1`/`0`, `yes`/`no` and `on`/`off`, in any letter case with surrounding spaces ignored. Unset, empty or `true` keeps the docs, which is the default. Anything else stops the build with an error (`AXUM_AUTODOC_ENABLED must be true or false, got "flase"`), so a typo cannot silently ship the docs. Cargo rebuilds the crate when the variable changes.

## What is left out

With `false`, these are not compiled:

- the spec builder and the schema generator,
- the docs routes that serve the Scalar and Swagger UI pages (`ScalarRenderer` and `SwaggerRenderer` are still compiled and render nothing unless called),
- the TypeScript client,
- `#[api]` registration.

`ApiRouter` becomes a thin wrapper over `axum::Router`, and `#[api]` leaves the function untouched.

## What keeps working

Your code compiles unchanged:

- every builder is still there and does nothing: `OpenApi` (`transform`, `export_spec` and the rest), `Detail`, `nest`, `merge`, `model`, `webhook`, `schema_settings`, `map_docs`, `add_openapi`, the `routing` method routers, `Provider::custom`, `#[api]` options, `#[api_impl]` and `Documented`, with `DocError`, `#[derive(DocError)]` and `DocContext`,
- `nest`, `merge` and the method routers still route; services, fallbacks and layers pass straight to axum as always,
- `ScalarRenderer` and `SwaggerRenderer` are the same types as with docs on (same builders and public fields, `DocsRenderer`), so `Provider::custom(..)` and a renderer wrapping one compile in both builds,
- `Body`, `Query`, `Params`, `Headers`, `Cookies` and `Upload` still validate, and so do those of `with_validator`,
- `Auth` and `ApiKey` still authenticate.

Only the APIs that read the generated document or export it are unavailable: `ApiRouter::document`, `typescript_client`, `DocContext::operation`, the `error` types `ClientDisabled`, `ExportClientError`, `ArtifactWriteError` and `SerializeError`, the `Serialize` and `Export` variants of `FinishError` (it keeps `RouteConflict` and `WebhookConflict`), and the `openapi` module's document types (`Document`, `Operation`, `Json` and the rest; `Method`, `ParameterLocation`, `SecurityScheme`, `OAuthFlows` and `OAuthFlow` stay). `examples/api_surface.rs` calls every other public builder and macro except the test client and the deprecated `route_method`, and every extractor but `ApiKey` and those of `with_validator`, and CI runs it in both builds (`cargo run -p axum-autodoc --example api_surface --all-features`, then the same with `AXUM_AUTODOC_ENABLED=false`).

## Which mode am I in?

`axum_autodoc::ENABLED` is a `const bool`:

```rust
if axum_autodoc::ENABLED {
    eprintln!("docs at http://localhost:{port}/openapi");
}
```
