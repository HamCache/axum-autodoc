---
title: "Compose axum routers: nest, merge and method routers"
description: "Build an axum API from modules with ApiRouter nest and merge, chain method routers like axum, publish named models and tune the schema settings, with one OpenAPI document."
---

# Composing routers

`ApiRouter` takes axum's routing API, so an app can be split into modules and still have one document. What has types is documented; what does not (services, fallbacks, layers) is served.

## Nest and merge

`nest(path, router)` and `merge(router)` combine `ApiRouter`s the way axum's do:

```rust
fn users_v1() -> ApiRouter<AppState> {
    ApiRouter::new()
        .tag("Users")
        .get("/", list_users)
        .get("/{id}", find_user)
}

fn status_routes() -> ApiRouter<AppState> {
    ApiRouter::new().get("/status", status)
}
```

```rust
fn composed() -> ApiRouter<AppState> {
    ApiRouter::new()
        .openapi(openapi())
        .nest("/v1/users", users_v1())
        .merge(status_routes())
}
```

Each route documents as it would in a single router written with [`group`](/guide/route-details#groups-and-guards); only the names of shared schemas can differ (see below):

- A nested route documents under the prefix: `/` of the router nested at `/v1/users` is `/v1/users`, with no trailing slash.
- `merge` does not add a prefix, as in axum, even when it is called inside a `group`.
- The outer router's current `tag` and `guard` apply to every nested and merged route, as they do inside a `group`.
- The outer router's `OpenApi` configuration wins. Call `.openapi(..)` on the outermost router only: the `openapi(..)`, `add_openapi(..)` and `map_docs(..)` of a nested or merged router are ignored, while its own routes keep its `schema_settings`.
- A `guard` or group scope that adds a body schema resolves on the routes `nest` and `merge` absorb and on the routes added after them. Its body and a `.detail(..)` right after `nest` or `merge` are generated under the outer router's `schema_settings` and share their component with the outer router's own routes: an outer `Problem` the outer router already uses before the nest or merge (a guard's body, or an earlier route) stays `Problem` beside an inner router's different `Problem`; otherwise the router that defines it first keeps the name, as for any two routers.
- `.detail(..)` right after `nest(..)` or `merge(..)` applies to every route they absorbed, and after a `group` that contains a nest it covers the whole group.
- `route_service` and `nest_service` inside a `group` take the group prefix; outside one a missing leading slash is added, as `route` does.
- A `{name}` in the prefix of `nest` becomes a `string` path parameter unless the inner handler's `Path` types it.

Each router keeps its own schemas until the document is built, so two modules can each define a different type named `User`. The first keeps `User`, the next are named `User2`, `User3`, and each route's `$ref` points at its own type. Two routers that define the same type with the same schema share one component, and so does a self-referencing type met again in a third router. A name the union minted (`User2`) is reused only for the type it was minted from. Every operation's `$ref` resolves to the schema of its own Rust type (a property test pins this), but the names are not guaranteed to follow the types: identical schemas can be published twice under different names, and two different types with identical schemas can share one name. When a single router holds two different types with the same name, schemars names the second `Sha2`; if that equals another router's `Sha`, both names are published.

## Method routers

`axum_autodoc::routing` has axum's `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `trace`, `connect`, `any` and `on`. Each returns an `ApiMethodRouter` that chains like axum's and carries every method's documentation into `ApiRouter::route(path, method_router)`:

```rust
.route("/people", routing::get(list_users).post(create_user))
```

| Call                      | Documents                                                              |
| ------------------------- | ---------------------------------------------------------------------- |
| `get(h).post(h2)`         | one operation per method, as with `.get(..)` and `.post(..)`           |
| `on(MethodFilter::GET.or(MethodFilter::POST), h)` | exactly the methods in the filter               |
| `any(h)`                  | GET, POST, PUT, PATCH and DELETE, each `operationId` ending in its method (`proxy_get`, `proxy_post`); HEAD, OPTIONS, TRACE and CONNECT are served but not documented |

`MethodFilter` mirrors axum's constants. `.detail(..)` after `route` applies to every operation that call added.

### A method chosen at run time

When the method is a value, not something you write in the route, convert it to a `MethodFilter` with `.into()` and pass it to `on`:

```rust
fn webhook_route(method: Method) -> ApiRouter {
    ApiRouter::new().route("/webhook", on(method.into(), health))
}
```

`Method` is `axum_autodoc::Method`. `on` and `MethodFilter` are in `axum_autodoc::routing`. This needs 0.4, where the conversion is new. The route serves that one method, answers `405` to the others and documents one operation. A `GET` route also answers `HEAD`, as in axum.

To read the method from text, such as a configuration file, use `Method::parse`. It ignores case and returns `None` for a name that is not one of the nine methods:

```rust
fn webhook_from_text(name: &str) -> Result<ApiRouter, String> {
    let method = Method::parse(name).ok_or_else(|| format!("unknown method: {name}"))?;
    Ok(webhook_route(method))
}
```

For several methods chosen at run time, join the filters: `on(MethodFilter::from(first).or(second.into()), handler)`. `webhook_route` and `webhook_from_text` are in [`examples/upgrading.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/upgrading.rs).

`ApiRouter::route_method(method, path, handler)`, the older way to write the same route, is deprecated since 0.4 and removed in 0.5. [Upgrading from 0.3](/guide/upgrading-from-0-3#apirouter-route-method) has the edit.

## Served, not documented

A service, a fallback or a layer exposes no types the crate could read, so these pass straight to axum and add nothing to the document: `route_service`, `nest_service`, `fallback`, `fallback_service`, `method_not_allowed_fallback`, `reset_fallback`, `layer` and `route_layer` on `ApiRouter`, and the `fallback_service`, `layer`, `route_layer` and `fallback` methods of an `ApiMethodRouter`. `axum_autodoc::routing` has the free service functions that mirror axum's (`get_service` to `connect_service`, `on_service` and `any_service`) and start an `ApiMethodRouter` from a service; they are served and add nothing to the document. A served route on a docs path (a service at `/openapi/json`, or a `nest_service` prefix that is or contains a docs path) is a `FinishError::RouteConflict`, see [Conflicts](/guide/documentation-page#conflicts). axum's own panics (overlapping routes, `route_layer` before any route) stay axum's and happen at the same call.

```rust
async fn passthrough(request: Request, next: Next) -> Response {
    next.run(request).await
}

async fn fallback() -> StatusCode {
    StatusCode::NOT_FOUND
}

ApiRouter::new()
    .route_service(
        "/svc",
        service_fn(|_: Request| async { Ok::<_, Infallible>("svc") }),
    )
    .nest_service(
        "/nsvc",
        service_fn(|_: Request| async { Ok::<_, Infallible>("svc") }),
    )
    .fallback(fallback)
    .layer(from_fn(passthrough))
```

A layer on an `ApiRouter` does not reach the `404` that axum answers for an unknown path, so that answer has no CORS headers and is missing from a request log. This holds while the app serves its docs. In an app that serves none, because of `.enabled(false)` or a build with `AXUM_AUTODOC_ENABLED=false`, the layer does reach that `404`: a login in it answers `401` to an unknown path. If you serve the docs only in development, the same request then gets two different answers. To get the same one everywhere, set your own `.fallback(..)` before the `.layer(..)`, or add the layer to the router that `finish` returns.

A layer that adds authentication is documented with a guard, `.guard(Detail::new().security(..))`, which describes it without enforcing anything.

## Typed paths

With the `extra` feature, `typed_get` to `typed_connect` mirror axum-extra's `RouterExt`. The handler's first argument is the `TypedPath`, and when it also derives `JsonSchema` its fields are documented as path parameters of the path:

```rust
#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/typed/{id}")]
struct TypedItem {
    id: u32,
}
```

The complete program is [`examples/typed_paths.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/typed_paths.rs). It serves two typed paths and their document on port 3005:

```sh
cargo run -p axum-autodoc --example typed_paths --features extra
```

`route_with_tsr(path, method_router)` documents the canonical path and serves the trailing-slash twin as an undocumented `308` redirect that keeps the query string and the group prefix. The twin counts as a route of yours: one on a docs path (`route_with_tsr("/openapi/json/", ..)`) is a `FinishError::RouteConflict`, as for a documented route.

## Models

Only schemas reachable from a documented route are published, so a payload used only on a WebSocket or an event stream, or a type the frontend wants, needs `model::<T>()`. A payload you post to your users' servers has its own method, [`webhook`](/guide/webhooks).

```rust
.model::<Profile>()
```

The schema is registered under its schemars name in the serialize form, is never pruned, and the TypeScript client exports it as a type. Rename a model with `#[schemars(rename = "..")]` on the type.

## Schema settings

`schema_settings` changes how schemars writes both the request and the response schemas, after the defaults. It is the first call on the router, because it panics once a route, webhook, guard, detail or model exists, a guard or model that only carries inline schemas included:

```rust
.schema_settings(|settings: &mut SchemaSettings| {
    settings.untagged_enum_variant_titles = true;
})
```

`SchemaSettings` is `schemars::generate::SchemaSettings`; see its fields for what can change. The split between request and response schemas stays.

## Types from other crates

Schemas for `chrono`, `uuid`, `url`, `rust_decimal` and similar types come from schemars, so enable its matching feature in your own `Cargo.toml`: `chrono04`, `jiff02`, `uuid1`, `url2`, `rust_decimal1` or `bytes1`. axum-autodoc forwards none of them, and Cargo unifies the features you ask for.
