---
title: "Add axum-autodoc to an existing axum app one route at a time"
description: "Move an existing axum router to ApiRouter step by step: keep your state, layers and services, document routes as you go and finish into the Router you already serve."
---

# Add to an existing axum app

You do not have to rewrite an axum app to document it. `ApiRouter` has the shape of `axum::Router`, passes everything it cannot document straight to axum, and finishes into an ordinary `axum::Router`. This page moves an app over in steps that each leave it building and serving.

## 1. Add the crate and the derive

```toml
axum-autodoc = "0.3"
schemars = "1"
```

Derive `JsonSchema` on every type that is a request or a response body, next to your `Serialize` and `Deserialize`. Nothing else about your types changes. For a type from another crate, such as `uuid::Uuid` or a `chrono` date, turn on its schemars feature ([Troubleshooting](/guide/troubleshooting#type-jsonschema-is-not-satisfied)). `garde` and `jwt` are features you add when you want validation or the bearer extractor; the quick start shows them.

## 2. Swap the router

Where you build the router, change the type, and `with_state` becomes `finish`. axum's:

<!-- unchecked -->
```rust
let app = Router::new()
    .route("/me", get(me))
    .route("/health", get(health))
    .with_state(state);
```

becomes:

```rust
Ok(ApiRouter::new()
    .openapi(openapi())
    .get("/health", health)
    .get("/me", me)
    .try_finish(state)?)
```

The differences:

| In axum                                   | In axum-autodoc                                        |
| ----------------------------------------- | ------------------------------------------------------ |
| `Router::new()`                           | `ApiRouter::new()`                                     |
| `.route("/x", get(a).post(b))`            | `.route("/x", routing::get(a).post(b))` with `axum_autodoc::routing`, or `.get("/x", a).post("/x", b)` |
| `.with_state(state)`                      | `.finish(state)` or `.try_finish(state)`, at the end   |
| `.nest("/v1", router)`, `.merge(router)`  | the same names, taking another `ApiRouter`             |
| `.layer(..)`, `.fallback(..)`, `.route_service(..)`, `.nest_service(..)` | the same names; served, not documented |

`.openapi(..)` is optional. Without it the document has the title `API`, the version `1.0.0` and the docs routes at their default paths ([Documentation page](/guide/documentation-page)).

Handlers, extractors, layers and state types stay as they are. A handler is documented when every argument and its return type is: axum's extractors and the common response types are ([What gets inferred](/guide/inference#axum-and-axum-extra-coverage)), and a handler that uses one that is not does not compile. The error names the fix: [Troubleshooting](/guide/troubleshooting).

## 3. State and what `finish` returns

`ApiRouter<S>` carries the same state type as `Router<S>`. You hand the state over once, at the end:

- `finish(state)` returns an `axum::Router`, which is `Router<()>`, with the state already applied and the docs routes added. Serve it with `axum::serve` as before.
- `try_finish(state)` returns it as a `Result`. Use it, so a failed export or a route that collides with a docs path stops the start-up rather than printing a line ([Troubleshooting](/guide/troubleshooting#a-docs-route-is-used-by-one-of-your-routes)).
- `FromRef` sub-state works as in axum: an extractor that asks for `State<Database>` or a type of your own `FromRef<AppState>` is resolved from the state you pass.

Because `finish` returns an ordinary `Router<()>`, anything that takes a router takes it: `axum::serve`, `into_make_service_with_connect_info`, a test with `tower::ServiceExt`, or a layer you add outside, such as tracing for every route including the docs routes.

## 4. Move routes when you want to

Only the routes added through `ApiRouter`'s own methods (`get`, `post`, `route`, `group`, `nest` and the others) are documented. Everything else is served and left out of the document, so you can move one module at a time:

- **A router you have not moved.** A finished router that has its own state (`Router<()>`) mounts with `nest_service(prefix, router)` and is served as it was.
- **A route that has no types to read.** A service, a fallback, a layer: `route_service`, `nest_service`, `fallback`, `layer` are the same calls as axum's ([Composing routers](/guide/composition#served-not-documented)).
- **A piece of axum you want to call directly.** `map_router` hands the inner `axum::Router` to a closure:

```rust
.map_router(|router| router.route("/ping", axum::routing::get(plain)))
```

Routes added there are served and not documented, and a collision with a docs path is not a `FinishError::RouteConflict`, because the crate cannot read a path added there. A `GET` on a docs path (`/openapi`, `/openapi/json`, `/client.ts`) is axum's own panic at startup. A route with another method on the same path is merged onto it with no warning, so the docs page keeps working and your route answers beside it.

A module that returns its own routes becomes a function that returns `ApiRouter<AppState>`, and the app puts the pieces together with `nest` and `merge`, so each module can define its own types, even two called `User` ([Composing routers](/guide/composition#nest-and-merge)):

```rust
fn composed() -> ApiRouter<AppState> {
    ApiRouter::new()
        .openapi(openapi())
        .nest("/v1/users", users_v1())
        .merge(status_routes())
}
```

## 5. Add the details inference cannot see

Inference reads the handler's signature. A summary, a tag, an extra status or a deprecation is a one-line `#[api(..)]` on the handler, or a `.detail(..)` on the route, added when you want it ([Route details](/guide/route-details)). `#[api]` also reads the handler's `///` comments for its summary and description, and `#[deprecated]` for the flag:

```rust
#[api(tag = "Users", summary = "List users", description = "Newest first")]
async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}
```

A handler that sits behind your own authentication layer is documented with a guard: `.guard(Detail::new().security(..))` describes it and enforces nothing ([Authentication](/guide/auth#security-schemes)).

## 6. Look at the result

Run the app and open `http://localhost:{port}/openapi`. The page lists the routes you moved. If a route is missing it is still served but was added by a call that documents nothing: check it against the list above. The document is at `/openapi/json`, and the client at `/client.ts`.

Before you ship, read [Production](/guide/production): the docs routes are public by default, also in a release build.

## If it does not compile

Most errors come from one type that axum accepts and axum-autodoc cannot describe: an extractor or response type of your own. [Troubleshooting](/guide/troubleshooting) shows each error with the fix. [Custom extractors](/guide/custom-extractors) explains `DocInput`, `DocOutput` and `DocError`.
