---
title: "Run axum-autodoc in production: protect, switch off and export the docs"
description: "The axum-autodoc docs routes are public by default in release builds. Switch them off, protect them with map_docs, compile them out, host the assets yourself and export in CI."
---

# Production

Before you ship, decide who may read the docs routes. This page covers the defaults that matter in a release build, the three ways to change them and the CI side: self-hosted assets and exports.

## What a release build serves by default

The docs routes are **public by default, in release builds too**. `OpenApi::enabled` is `true` unless you set it, and `finish` adds three routes whatever the build profile:

| Route           | Serves                          |
| --------------- | ------------------------------- |
| `/openapi`      | the docs page                   |
| `/openapi/json` | the OpenAPI document            |
| `/client.ts`    | the TypeScript client (`ts`)    |

Anyone who can reach your server can read them, and the document lists every documented route, its parameters, its schemas and the security schemes it needs. Hidden and excluded routes are left out of it ([Documentation page](/guide/documentation-page#leaving-routes-out)), and so are the schemas only they use. A public API may want the page public. An internal one usually wants it off, or behind the same login as the rest.

Only the exports (`export_ts`, `export_spec`) depend on the build profile: they run in debug builds unless `export_in_release(true)` ([below](#export-in-ci)).

Pick one of the three, or combine them.

## Switch the docs routes off

`enabled(false)` leaves the docs routes out, and `finish` serves only your routes. It is a run-time value, so one binary can decide from its own configuration:

<!-- unchecked -->
```rust
let config = OpenApi::new()
    .path("/docs")
    .spec_path("/docs/openapi.json")
    .embed_spec(true)
    .client_path(None)
    .enabled(cfg!(debug_assertions));
```

That is the `OpenApi` doc test of the crate: the docs are on in debug builds and off in release builds. `cfg!(debug_assertions)` can be any `bool` you read at start-up, for example one from your own environment variable. The documentation engine is still in the binary, but `finish` returns before it builds the document, so a router with `enabled(false)` pays nothing at start-up, writes no export (not even with `export_in_release(true)`) and reports no route conflict.

## Protect the docs routes

`map_docs` layers only the docs page, the document and the client, so the rest of the app, its `404` included, is unaffected. Put your login in the layer. `require_key` below only checks that an `x-api-key` header is present, to keep the example short: replace the check with your own:

```rust
fn protect_docs<S: Clone + Send + Sync + 'static>(router: ApiRouter<S>) -> ApiRouter<S> {
    router.map_docs(|docs| docs.layer(axum::middleware::from_fn(require_key)))
}

async fn require_key(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if request.headers().contains_key("x-api-key") {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}
```

Only the outermost router's `map_docs` runs; a router passed to `nest` or `merge` has its hooks ignored. Browsers do not send a custom header when you open the page, so for a page people open in a tab, use what your gateway already offers (a session cookie, mutual TLS, a VPN) rather than a header. `map_docs` is the right place to attach it.

## Compile the docs out

To keep the whole documentation engine out of the binary, build with `AXUM_AUTODOC_ENABLED=false`:

```sh
AXUM_AUTODOC_ENABLED=false cargo build --release
```

No docs routes, no document, no client and no schema generation are compiled in, and your code builds unchanged. Validation and `Auth` still run. [Compile-time switch](/guide/compile-time-switch) lists what is left out and what keeps working, and how to set it in `.cargo/config.toml`. A value other than `true`, `false`, `1`, `0`, `yes`, `no`, `on` or `off` stops the build, so a typo cannot ship the docs by accident.

This is not `enabled(false)`. That one keeps the engine and turns the routes off at run time; this one removes the engine, and the APIs that read the document (`document()`, `typescript_client`) are gone with it. `axum_autodoc::ENABLED` tells which build you are in.

| You want                                        | Use                                   |
| ----------------------------------------------- | ------------------------------------- |
| docs on in development, off in production       | `enabled(cfg!(debug_assertions))` or a setting you read |
| docs for staff only                             | `map_docs` with your login            |
| public docs, and more for staff                 | a second document with `add_openapi` ([Documentation page](/guide/documentation-page#more-than-one-document)) |
| no trace of the docs in the binary              | `AXUM_AUTODOC_ENABLED=false`          |
| docs for everyone                               | nothing: this is the default          |

## Behind a proxy that strips a prefix

If your proxy forwards `/api/users` to the app as `/users`, the docs page is at `/api/openapi` and finds its document there. Set `.server("/api")` so the requests sent from the page carry the prefix ([Documentation page](/guide/documentation-page#under-a-prefix)).

## Self-hosted CDN assets

The default docs page loads its JavaScript from a CDN: Scalar from `cdn.jsdelivr.net` and Swagger UI from `unpkg.com`. The versions are pinned (Scalar `@scalar/api-reference` 1.79.0, `swagger-ui-dist` 5.35.0), and the script tag carries a Subresource Integrity hash with `crossorigin="anonymous"`, so a browser refuses a file that is not the one the crate was released with. A weekly CI job refetches the pinned files and checks the hashes.

The integrity attributes are written only for the pinned defaults. With another `.version(..)` or a custom `.cdn(..)` the page has **no** integrity attribute, because the crate cannot know the hash of a file it has not seen. A custom Swagger CDN keeps a bare `crossorigin` attribute on the script and the stylesheet gets none. If you host the files yourself, you pin the content yourself: serve a copy you have checked, from a path you control.

To host the assets yourself, download them, serve them from your own origin and point the renderer at them. Scalar takes the full URL of the script, Swagger UI the base URL that holds `swagger-ui.css` and `swagger-ui-bundle.js`:

<!-- unchecked -->
```rust
let scalar = ScalarRenderer::default().cdn("https://assets.example.com/scalar.js");
let swagger = SwaggerRenderer::default().cdn("https://assets.example.com/swagger-ui");
```

Pass either one to `Provider::Scalar(..)` or `Provider::SwaggerUi(..)`. Both lines are doc tests of the renderers.

The page itself holds one inline `<script>` that starts the viewer, so a strict `Content-Security-Policy` for the docs path has to allow it (a nonce or a hash) and the script host. If that does not fit, serve your own page: a `DocsRenderer` returns any HTML ([Your own docs page](/guide/documentation-page#your-own-docs-page)), and `Provider::None` serves only the document.

## Export in CI

`export_ts(path)` writes the TypeScript client and `export_spec(path)` the document when the router is finished. In a release build they do nothing, unless you ask:

<!-- unchecked -->
```rust
let config = OpenApi::new()
    .export_ts("web/src/api/client.ts")
    .export_spec("openapi.json")
    .export_in_release(true);
```

The call is the `OpenApi` doc test. A write error is `FinishError::Export` from `try_finish`, and `finish` prints it and keeps serving. Two ways to use it in a pipeline:

- **Run the binary's own start-up path and exit.** Build the router with `try_finish`, so a failed export fails the job, then `git diff --exit-code` on the exported files to catch a client or document that was not committed.
- **Skip the server.** A test or a small command builds the router and renders the files from the document itself. This works in a debug test run and needs no flag:

```rust
let document = router().document();
let client = axum_autodoc::typescript_client(&document);
```

`document()` and `typescript_client` read the document, so they are not in a build with the engine compiled out; run this step in a build that has it.

If you commit `openapi.json` and the client, a pull request shows the API change as a diff. The [TypeScript client](/guide/typescript-client) page covers what to do with the client file.

## A short checklist

- Decide the docs routes' audience: public, protected with `map_docs`, split in two with `add_openapi`, off with `enabled(false)` or compiled out.
- Keep the JWT secret out of the source and make it at least as long as the algorithm needs ([Authentication](/guide/auth)).
- Self-host the page assets if your policy forbids a third-party script, and remember that a custom `.cdn(..)` has no integrity hash.
- Export the client and the document in CI and fail the job on a diff.
- Run the tests in both builds, with docs on and with `AXUM_AUTODOC_ENABLED=false`, if you ship the compiled-out build.
- Look at the [performance numbers](/guide/performance) before you worry about start-up time.
