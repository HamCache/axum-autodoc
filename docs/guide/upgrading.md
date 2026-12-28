---
title: "Upgrade axum-autodoc from 0.2 to 0.3"
description: "Every breaking change of axum-autodoc 0.3 with the compiler symptom and the fix, the changes that compile but behave differently, the 0.3.x deprecations and how to check the result."
---

# Upgrading from 0.2

0.3 has a few breaking changes, all of them small and each with a one-line fix. The 0.2 examples (`readme`, `jwt_keys` and the users service) compile against 0.3 unchanged, and the 0.2 users service built against 0.3 answers a document that differs from the 0.2 one by `style: cookie` on two cookie parameters and a `Cache-Control` header on the event stream (measured by diffing both).

This page is the changelog's *Migrating from 0.2* section with the symptom added, followed by what changed in the 0.3.x patch releases and [what 0.4.0 removes](#what-0-4-0-removes). The [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md) has every entry.

## The steps

1. Change the dependency to `axum-autodoc = "0.3"` and make sure your Rust is 1.89 or later (0.3.0 raised the minimum from 1.88).
2. Run `cargo check` and fix what the list below names. Most projects hit none, or one.
3. Run your tests, then compare the document and the client ([Check the result](#check-the-result)).

## Breaking changes

### `route` takes a method router

`ApiRouter::route(method, path, handler)` is now `route_method(method, path, handler)`. `route(path, method_router)` takes axum's shape, with `axum_autodoc::routing::get(a).post(b)` as the method router. The compiler reports a call with the wrong number of arguments.

```diff
-.route(Method::Get, "/x", h)
+.route_method(Method::Get, "/x", h)
```

or write `.get("/x", h)`.

### `match` on a type that grew

`Method` (which gains `Connect`), `ParameterLocation`, `openapi::Json` (the schema value) and `error::SignTokenError` are `#[non_exhaustive]`. An exhaustive `match` on one fails with a non-exhaustive patterns error: add a `_ =>` arm. `Method::ALL` now has nine entries. `DocsPage` is new and `#[non_exhaustive]` from the start, so nothing of yours breaks.

### A bound on `JsonSchema`

- `axum_extra::extract::JsonLines<S>` as a handler argument needs `S: JsonSchema`, and as a return type its stream's `Ok` item must be `JsonSchema`, because the item schema is documented now.
- `impl FromRequestParts for Headers<T>` needs `T: JsonSchema` (it was `DeserializeOwned + Validate + Send`), because the header names come from the schema. Only a use of `Headers<T>` outside `ApiRouter` is newly affected; a documented handler already needed it.
- `Headers<T>` also requires `T: 'static`, already implied for any `T` in a handler argument, so the names are computed once per type. Only a direct `from_request_parts` call with a non-`'static` `T` is affected.

Derive `JsonSchema` on the type.

### The TypeScript client

- The `createClient` option `fetch` (the fetch function) is now `fetcher`, and `fetch` is a default `RequestInit` for every call, as in Eden Treaty:

```diff
-createClient(url, { fetch: myFetch })
+createClient(url, { fetcher: myFetch })
```

- Date fields (`format: date-time` and `date`) are typed `Date` in the client and revived from the response, and request bodies accept `Date | string`. Read them as `Date`, or pass `parseDate: false` to `createClient` to keep strings ([TypeScript client](/guide/typescript-client#dates)).
- The client leaves out `CONNECT` and `TRACE` operations, because the Fetch standard forbids those methods. The document still lists them. Call such a route with another HTTP client.

### Traits that went away

- `Detail` no longer implements `Eq` (it keeps `PartialEq`). Drop an `Eq` bound on a type that holds a `Detail`.
- `OpenApi` and `Provider` no longer implement `PartialEq`, because they can hold closures and a custom renderer, and their `Debug` is written by hand. Compare the served document instead.
- In a build with `AXUM_AUTODOC_ENABLED=false`, `ScalarRenderer` and `SwaggerRenderer` are the same types as with docs on, so `Provider::custom(SwaggerRenderer::default())` compiles in both builds. The disabled stand-ins no longer derive `Eq`, which the enabled types never had: drop an `Eq` bound on them in a disabled build.

### A route on a docs path

A route of yours on a docs route path (`/openapi`, `/openapi/json`, `/client.ts`, or the paths you set), whichever method, is now `FinishError::RouteConflict { path }` from `try_finish`, and `finish` prints it and serves without that docs route. The same holds for a route that only serves: `route_service`, the method services, `any(..).fallback_service(..)` and a `nest_service` whose prefix is or contains a docs path. In 0.2 it panicked, or merged methods onto the docs path. Move your route, or change `path`, `spec_path` or `client_path` ([Troubleshooting](/guide/troubleshooting#a-docs-route-is-used-by-one-of-your-routes)).

### OpenAPI 3.0 documents

Under a 3.0 version the document is now a valid OpenAPI 3.0 document, every schema written in the 3.0 dialect. A document that relied on 3.1 keywords under a 3.0 version changes ([Compatibility](/guide/compatibility#openapi-versions)). 3.1 and 3.2 output is unchanged.

### The docs moved

The documentation lives at https://axum-autodoc.hamcache.work/ with base `/`, where it was under the GitHub Pages project path. Update bookmarks and links; the crate's `homepage` points there.

## 0.3.x patch releases

These keep source compatibility and change behavior in the ways below. Each is in the changelog with its version.

- **0.3.1: the client types a status as every body it can carry.** An extractor `400` beside a typed error `400` goes from `Err<400, string>` to `Err<400, ApiError | string>`. A caller narrows `error.value` before reading a field (the [changelog](https://github.com/HamCache/axum-autodoc/blob/main/CHANGELOG.md#031---2026-12-01) has the example). A client regenerated from an unchanged router changes only where 0.3.0 dropped a body.
- **0.3.1: four deprecations**, all removed in 0.4.0: `Method::accepts_body` and `Documented::into_inner` have no replacement, and `Operation::has_tag` and `Parameter::describe` give way to the public `tags` and `description` fields.
- **0.3.1: a status declared by more than one source** lists every media type and every header once, where the first used to win.
- **0.3.3 and later: more of axum's response forms** are documented: response tuples of one to sixteen parts, `NoContent`, `Extensions`, axum-extra's `JavaScript`, `Css` and `Wasm`, more `Result` error types. A handler that compiled before compiles and documents the same.
- **0.3.5: `JwtKeys` rejects a token whose `nbf` is more than 60 seconds ahead.** It accepted one before. A token without `nbf`, or one past its `nbf`, is unaffected, and the rejection is the existing `401` `invalid token`. A malformed `nbf` claim is rejected too, where 0.3.4 accepted it ([Authentication](/guide/auth)).
- **0.3.6: the docs page links to its document relative to itself**, so it works under a prefix ([Documentation page](/guide/documentation-page#under-a-prefix)). A `DocsRenderer` of your own should link to `page.spec_href` instead of `page.spec_url`. If a `Content-Security-Policy` allows the page's inline script by hash, compute the hash again. If middleware also serves the page with a trailing slash, such as `/openapi/`, open it without the slash. If a proxy serves the page at a path of another depth, such as `/internal/docs` for `/openapi`, strip a prefix and keep the rest of the path, or use `embed_spec(true)`.
- **0.3.6: two deprecations**, `OpenApi::openapi_version` and `axum_autodoc::NoContent`, both listed below.

## What 0.4.0 removes

0.4.0 removes these six items. Each is deprecated today, so `cargo check --all-targets` on 0.3.6, with the features you build with, warns at each use:

| Removed in 0.4.0           | Deprecated in | Use instead                                      |
| -------------------------- | ------------- | ------------------------------------------------ |
| `OpenApi::openapi_version` | 0.3.6         | `OpenApi::spec_version` with an `OpenApiVersion` |
| `axum_autodoc::NoContent`  | 0.3.6         | `axum::response::NoContent`                      |
| `Operation::has_tag`       | 0.3.1         | the `tags` field                                 |
| `Parameter::describe`      | 0.3.1         | the `description` field                          |
| `Method::accepts_body`     | 0.3.1         | nothing: write the `match` yourself              |
| `Documented::into_inner`   | 0.3.1         | nothing: it has no replacement                   |

```diff
-use axum_autodoc::{ApiRouter, NoContent, OpenApi};
+use axum::response::NoContent;
+use axum_autodoc::{ApiRouter, OpenApi, OpenApiVersion};

-OpenApi::new().openapi_version("3.1.0")
+OpenApi::new().spec_version(OpenApiVersion::V3_1)
```

The document stays the same, byte for byte, for `"3.2.0"`, `"3.1.0"` and `"3.0.3"`. Any other 3.0, 3.1 or 3.2 number, such as `"3.1.1"`, is written as the one of those three with the same minor version. To keep the old number, set it in a [`transform`](/guide/documentation-page#transform-the-document).

axum's `NoContent` does not implement `PartialEq`, `Eq` or `Default`, which the crate's type does. Code that compares the value or calls `NoContent::default()` needs an edit.

## Check the result

Serve the old and the new build, or save the old document, and diff them, as in [Migrating from utoipa and aide](/guide/migrating#compare-the-documents):

```sh
curl -s http://localhost:3000/openapi/json | jq -S . > new.json
diff <(jq -S . old.json) new.json
```

Expect `style: cookie` on cookie parameters, a `Cache-Control` header on an event stream and, with the 0.3.1 changes, a client that is regenerated from the same router with wider error types. Anything else is worth a look, and an unexpected difference is a bug: [open an issue](https://github.com/HamCache/axum-autodoc/issues) with the two documents.

The [Compatibility](/guide/compatibility) page lists what the crate supports today.
