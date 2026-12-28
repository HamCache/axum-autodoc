---
title: "Troubleshooting axum-autodoc compile errors and startup problems"
description: "Fix the axum-autodoc compile errors for an undocumented request input, response, handler or typed handler, a docs route conflict at startup, a missing schemars feature and a name that 0.4 removed."
---

# Troubleshooting

A handler that cannot be documented does not compile, so most problems show up as a compiler error. Each section below shows the error as you see it, what it means and the fix. The compiler prints the link to this page in a `note:` of the first four errors.

Each error comes from a compile-fail case in the repository, `axum-autodoc/tests/ui/fail/`, so what you read here is what the compiler printed. The path in the second line is that test's; in your project it is your own file. The long lists of other types that implement a trait, and the tail of the `required by a bound` note, are cut here and read `...`.

## Before you start

- Run `cargo check`, then read the **first** error. The others often follow from it.
- An error on a route (`this handler cannot be documented`) points at the handler, not at one of its types: the compiler cannot say which argument or return type is at fault, so check them one at a time. An error that names a type (`cannot be documented as a request input`) is the one to fix first.
- `Documented` is a wrapper type, not a derive. You never write `#[derive(Documented)]`.

## `{Type}` cannot be documented as a request input

A handler argument has no request documentation:

<!-- unchecked -->
```rust
struct Tenant;

impl<S: Send + Sync> FromRequestParts<S> for Tenant {
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Tenant)
    }
}
```

```text
error[E0277]: `Tenant` cannot be documented as a request input
  --> tests/ui/fail/input_without_doc_input.rs:19:13
   |
19 |     input::<Tenant>();
   |             ^^^^^^ this argument has no request documentation
   |
help: the trait `DocInput` is not implemented for `Tenant`
  --> tests/ui/fail/input_without_doc_input.rs:6:1
   |
 6 | struct Tenant;
   | ^^^^^^^^^^^^^
   = note: a handler argument is documented when it implements `DocInput`; axum extractors such as `Path`, `Query`, `Json` and `State` already do
   = note: for your own extractor, implement `DocInput` for it, or wrap it in one of the documented extractors
   = note: the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting
   = help: the following other types implement trait `DocInput`:
             Auth<C>
             ConnectInfo<T>
             ...
```

**Cause.** `Tenant` is an extractor of your own, and axum-autodoc cannot read what it takes from the request. The same error appears for a tuple of two extractors, such as `(Json<User>, Json<User>)`, because a tuple is not an extractor.

**Fix.** Implement `DocInput` for it. Its `describe` adds what the extractor contributes to the operation through the `DocContext`: parameters, a body, response statuses or a security requirement. This one adds the `403` it answers with (the readme example names its extractor `TenantId`):

```rust
impl DocInput for TenantId {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(403, "tenant is missing or suspended");
    }
}
```

An extractor that reads nothing the client could set can describe nothing, with an empty `describe`. [Custom extractors](/guide/custom-extractors) lists every `DocContext` method. If you would rather not implement it, take one of the documented extractors (`Path`, `Query`, `Json`, `Headers<T>`, `Extension<T>`) in the handler and read your value from it.

## `{Type}` cannot be documented as a response

A handler's return type has no response documentation:

<!-- unchecked -->
```rust
struct Protobuf;

impl IntoResponse for Protobuf {
    fn into_response(self) -> Response {
        Response::new(axum::body::Body::empty())
    }
}
```

```text
error[E0277]: `Protobuf` cannot be documented as a response
  --> tests/ui/fail/output_without_doc_output.rs:15:14
   |
15 |     output::<Protobuf>();
   |              ^^^^^^^^ this return type has no response documentation
   |
help: the trait `DocOutput` is not implemented for `Protobuf`
  --> tests/ui/fail/output_without_doc_output.rs:4:1
   |
 4 | struct Protobuf;
   | ^^^^^^^^^^^^^^^
   = note: a handler's return type is documented when it implements `DocOutput`; `Json<T>`, `StatusCode`, `String`, `Html<T>` and tuples of them already do
   = note: for your own response type, document it by implementing `DocOutput` for it, or by returning it wrapped in `Documented`; with the `macros` feature, `#[api(response(.., body = ..))]` documents it
   = note: the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting
   = help: the following other types implement trait `DocOutput`:
             ()
             (T,)
             ...
```

**Cause.** Your type implements axum's `IntoResponse`, which says how to send it but not what it looks like in the document.

**Fix.** Pick one of three:

1. Implement `DocOutput` for the type, once, and every handler that returns it is documented:

```rust
impl DocOutput for Maintenance {
    fn describe(cx: &mut DocContext<'_>) {
        cx.json_response::<Notice>(503, "Down for maintenance");
    }
}
```

2. Wrap the value you return in `Documented`, naming the type that documents it. Use this for a value without a type of its own, or for a part of a response tuple that is your own `IntoResponseParts` type:

```rust
async fn served_by() -> Documented<(ServedBy, Json<User>), Json<User>> {
    Documented::new((ServedBy("api-1"), Json(ann())))
}
```

3. With the `macros` feature, keep the handler as it is, return `impl IntoResponse` and say the body in the attribute. The macro writes the `Documented` wrapper for you ([Route details](/guide/route-details#impl-intoresponse)):

```rust
#[api(
    response(
        200,
        "the item",
        body = Json<Item>,
    ),
)]
```

A response tuple that fails with ``the trait bound `Marker: DocPart` is not satisfied`` has a part of your own in it. A part type of your own has no trait to implement; wrap the whole tuple in `Documented` as in the second fix ([Custom extractors](/guide/custom-extractors#responses-docoutput)).

## This handler cannot be documented

```text
error[E0277]: this handler cannot be documented
  --> tests/ui/fail/handler_with_undocumented_argument.rs:22:50
   |
22 |     let _ = ApiRouter::<()>::new().get("/items", list);
   |                                    ---           ^^^^ every argument and the return type of a documented handler must be documented
   |                                    |
   |                                    required by a bound introduced by this call
   |
   = help: the trait `DocHandler<_>` is not implemented for fn item `fn(Tenant) -> impl Future<Output = axum::Json<u32>> {list}`
   = note: one argument or the return type of this handler is not documented, and the compiler cannot say which; check each argument for `DocInput` and the return type for `DocOutput`
   = note: document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`
   = note: the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting
note: required by a bound in `ApiRouter::<S>::get`
  ...
```

**Cause.** This error stands on the route, not on the type. Rust cannot tell which of the handler's arguments or its return type has no documentation, so the message cannot name it. The `help` line shows the handler's signature: here `fn(Tenant) -> impl Future<Output = axum::Json<u32>>`.

**Fix.** Check each type of that signature, one at a time:

1. For each argument, ask whether axum-autodoc documents it. A bound written outside the handler finds the one at fault with an error of the first kind: `fn assert_input<T: DocInput>() {}`, then `assert_input::<Tenant>();`.
2. For the return type, do the same with `DocOutput`.
3. Fix what it names with the sections above.

The same happens with `post`, `put`, `patch`, `delete` and every other method shortcut, and with a handler in `routing::get(..)`. A handler returning `impl IntoResponse` with no `#[api(response(.., body = ..))]` ends here too.

## This typed handler cannot be documented

With the `extra` feature, the `typed_get` to `typed_connect` methods take a handler whose first argument is a `TypedPath`:

```text
error[E0277]: this typed handler cannot be documented
  --> tests/ui/fail/typed_handler_with_undocumented_response.rs:26:46
   |
26 |     let _ = ApiRouter::<()>::new().typed_get(find_user);
   |                                    --------- ^^^^^^^^^ the typed path, every argument and the return type must be documented
   |                                    |
   |                                    required by a bound introduced by this call
   |
   = help: the trait `DocTypedHandler<UserPath, _>` is not implemented for fn item `fn(UserPath) -> impl Future<Output = Protobuf> {find_user}`
   = note: the first argument must be a `TypedPath` type, and one other argument or the return type is not documented; the compiler cannot say which
   = note: document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`
   = note: the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting
note: required by a bound in `axum_autodoc::...::typed_get`
  ...
```

**Cause and fix.** The same as for a plain handler: one argument after the typed path, or the return type, is not documented, and the compiler cannot say which. Here the return type is `Protobuf`. The first argument must be a type that derives axum-extra's `TypedPath`. Apply the response fix above. [Composing routers](/guide/composition#typed-paths) has a working typed path.

## The trait bound `{Error}: DocError` is not satisfied

A handler returns `Result<T, E>` and `E` has no description of its statuses:

```text
error[E0277]: the trait bound `Teapot: DocError` is not satisfied
  --> tests/ui/fail/error_without_doc_error.rs:15:13
   |
15 |     error::<Teapot>();
   |             ^^^^^^ unsatisfied trait bound
   |
help: the trait `DocError` is not implemented for `Teapot`
  --> tests/ui/fail/error_without_doc_error.rs:4:1
   |
 4 | struct Teapot;
   | ^^^^^^^^^^^^^
   = help: the following other types implement trait `DocError`:
             !
             &'static str
             ...
```

**Fix.** Implement `DocError` for the error type, or derive it for an enum with `#[derive(DocError)]` and one `#[doc_error(status = ..)]` per variant. [Error responses](/guide/error-responses) shows both, and its `200` trap: `Result<T, String>` documents the error as a `200`, because axum sends a `String` with status 200.

```rust
impl DocError for FindUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "user not found")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(&Self::responses());
    }
}
```

## `{Type}: JsonSchema` is not satisfied

Schemas come from schemars. The first line of the error reads like ``the trait bound `User: JsonSchema` is not satisfied``, and it has two causes:

- **The type has no derive.** Add `#[derive(JsonSchema)]` next to `Serialize` or `Deserialize`, with `use schemars::JsonSchema;`. Any type in a handler that is sent or read as JSON needs it.
- **The type is from another crate.** `uuid::Uuid`, a `chrono` date or a `url::Url` has an implementation only when schemars' matching feature is on, and axum-autodoc turns on none of them. Enable it in your own `Cargo.toml`:

```toml
schemars = { version = "1", features = ["chrono04", "uuid1"] }
```

[Compatibility](/guide/compatibility#schemars-type-features) lists the feature for each crate.

axum-autodoc uses schemars 1. A `JsonSchema` derive from another major version of schemars implements a different trait, and the error says the trait is not implemented even though a derive is there. `cargo tree -i schemars` shows which versions your build has, and `schemars = "1"` in your `Cargo.toml` is the one to keep.

## A docs route is used by one of your routes

This is not a compile error. `finish` prints it to stderr when the server starts, and serves your route without the colliding docs route:

```text
axum-autodoc: route /openapi/json is used by both the documentation and your routes
```

With `try_finish`, the same condition is `FinishError::RouteConflict { path }`, so the build or the test can fail on it:

```rust
let conflict = ApiRouter::new()
    .get("/openapi/json", health)
    .try_finish(())
    .err();
let conflicted = matches!(conflict, Some(FinishError::RouteConflict { .. }));
```

**Cause.** A route of yours is on `/openapi`, `/openapi/json`, `/client.ts` or on the paths you set, with any method, or a service or a `nest_service` prefix covers one of them. A documented route, a hidden route and a route that only serves count alike.

**Fix.** Move your route, or move the docs routes with `OpenApi::path`, `spec_path` and `client_path` ([Documentation page](/guide/documentation-page#routes)). A route added through `map_router` cannot be read, so it never gives this error: a `GET` on a docs path is axum's own panic at startup, and a route with another method is merged onto that path without a warning. [Documentation page](/guide/documentation-page#conflicts) has the full rules.

## The docs page is missing

`/openapi` answers 404 when:

- the router was finished with `OpenApi::enabled(false)`, so the docs routes are off ([Production](/guide/production#switch-the-docs-routes-off)),
- the binary was built with `AXUM_AUTODOC_ENABLED=false`, which leaves the documentation engine out ([Compile-time switch](/guide/compile-time-switch)),
- the provider is `Provider::None`, which serves only the document at the spec path, or
- the document could not be serialized, or a route conflict removed the docs route: `finish` prints the reason to stderr.

An exported client or document that is not written in a release build is not a bug either: exports run in debug builds only, unless `export_in_release(true)` ([Production](/guide/production#export-in-ci)).

## A name is missing after moving to 0.4

```text
error[E0432]: unresolved import `axum_autodoc::NoContent`
 --> tests/ui/fail/removed_no_content.rs:1:5
  |
1 | use axum_autodoc::NoContent;
  |     ^^^^^^^^^^^^^^---------
  |                   |
  |                   no `NoContent` in the root
  |
help: a similar name exists in the module
  |
1 - use axum_autodoc::NoContent;
1 + use axum_autodoc::DocContext;
  |
```

or ``no method named `openapi_version` found``, and the same for `has_tag`, `describe` on a `Parameter`, `accepts_body` and `into_inner` on a `Documented`.

**Cause.** 0.4 removed six items that 0.3.6 warned about. The compiler suggests a name that looks alike, not the replacement: `DocContext` has nothing to do with `NoContent`, and `spec_version("3.1.0")` does not compile without the enum.

**Fix.** Find the name in [Upgrading from 0.3](/guide/upgrading-from-0-3#what-0-4-removes), which has the code before and after for each.

## Still stuck

[Open an issue](https://github.com/HamCache/axum-autodoc/issues) with the first compiler error and the signature of the handler. The [glossary](/guide/glossary) defines the words this guide uses, and [Architecture](/guide/architecture) shows where each part lives.
