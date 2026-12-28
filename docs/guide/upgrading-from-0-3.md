---
title: "Upgrade axum-autodoc from 0.3 to 0.4"
description: "Every item axum-autodoc 0.4 removes, with the code before and after, how to find each use on 0.3.6, the error 0.4 prints, and the new way to pick a route's method at run time."
---

# Upgrading from 0.3

0.4 removes six items, and each one has printed a deprecation warning since 0.3.6 or earlier. **If every target and feature of your code builds on 0.3.6 with no deprecation warning from `axum_autodoc`, it builds on 0.4 with no edit**, apart from the cases listed next. Do the work on 0.3.6, where the old and the new code both compile.

`cargo check` on 0.3.6 does not report three things. Step 2 has the searches for the first two:

- **A use that hides its warning**: code under `allow(deprecated)`, or code in a doc comment.
- **A call of `ApiRouter::route_method`**, which 0.4 deprecates and 0.3.6 does not warn about. It still works on 0.4. It stops your build only if you turn warnings into errors, with `#![deny(warnings)]`, `#![deny(deprecated)]` or `-D warnings`.
- **`use axum_autodoc::*` beside another `*` import** that has one of the [new root names](#new-names-in-the-crate-root). The compiler reports the name as ambiguous on 0.4.

At run time three things change: [a layer in `map_docs` no longer answers for a path your app does not have](#the-404-of-an-unknown-path), [which tags `exclude_tags` reads](#exclude-tags-reads-every-tag), and [the path of a field named after a Rust keyword](#the-path-of-a-field-named-after-a-keyword). Otherwise the same router answers the same requests and serves the same OpenAPI document and TypeScript client, byte for byte. CI builds [one program](https://github.com/HamCache/axum-autodoc/blob/main/downstream/upgrade/main.rs), which uses most of the builders, extractors and macros, against 0.3.6 from crates.io and against 0.4. It then compares the docs page, the document and the client that the two builds serve.

Coming from 0.2? Follow [Upgrading from 0.2](/guide/upgrading) to 0.3.6 first, then this page.

## The steps

### 1. Move to 0.3.6

`axum-autodoc = "0.3"` in `Cargo.toml` already allows 0.3.6. Update the lock file and check what you got:

```sh
cargo update -p axum-autodoc
cargo tree -p axum-autodoc --depth 0
```

The second command must print `axum-autodoc v0.3.6`. If it prints an older version, your version requirement or your Rust version holds it back. Write `axum-autodoc = "0.3.6"`, check that `rustc --version` prints 1.89 or later and that `rust-version` in your `Cargo.toml`, if you set it, is 1.89 or later. Then run both commands again.

Start your service and save the document it serves now, to compare at the end. Change the port and the path to yours:

```sh
curl -fsS http://localhost:3000/openapi/json > before.json
jq -r '.openapi, .info.title' before.json
```

The second command must print the OpenAPI version and your API's title. ([`jq`](https://jqlang.org/) reads JSON. Without it, open the file and look.) If `curl` prints an error instead:

- `Failed to connect`: the service is not running, or it listens on another port.
- `404`: the document is at another path. It is the `spec_path` of your `OpenApi`. If you set none, it is the path of your docs page followed by `/json`: `/openapi/json` by default, and `/docs/json` after `.path("/docs")`.
- `401` or `403`: a layer in `map_docs` or in front of the service protects it. Send what the layer asks for, for example `-H "x-api-key: ..."`.

If you use the TypeScript client, save it too. Take it from the service, or copy the file that `export_ts` writes:

```sh
curl -fsS http://localhost:3000/client.ts > before-client.ts
```

### 2. Clear the warnings

Check every crate of the workspace, with its tests, examples and features:

```sh
cargo check --workspace --all-targets --all-features
```

If some of your features exclude each other, run it once for each set you build, with `--features` in place of `--all-features`.

A use of a removed item prints a warning like this one:

```text
warning: use of deprecated method `axum_autodoc::OpenApi::openapi_version`: use `spec_version(OpenApiVersion::V3_1)`; removed in 0.4.0
 --> src/main.rs:9:28
  |
9 |     let _ = OpenApi::new().openapi_version("3.1.0");
  |                            ^^^^^^^^^^^^^^^
```

Find the name in [the table](#what-0-4-removes), make the edit and run the command again until no warning names `axum_autodoc`.

Three things do not show up in that output, so search for them:

```sh
grep -rnE '(allow|expect)\(.*(deprecated|warnings)|(deprecated|warnings) *=.*"allow"|-A[", ]*(deprecated|warnings)' --include='*.rs' --include='*.toml' --exclude-dir=target .
grep -rnE '//[/!].*(openapi_version|NoContent|has_tag|\.describe\(|accepts_body|into_inner)' --include='*.rs' --exclude-dir=target .
grep -rn 'route_method' --include='*.rs' --exclude-dir=target .
```

1. **Code that hides the warning.** Take the `allow` off, run the check again, and put it back if you need it for something else. The search does not find an `allow(` list that is split over several lines.
2. **Code in your doc comments.** `cargo check` does not compile it, so a removed item there fails in `cargo test --doc` on 0.4. A match can also be a method of another type with the same name. Leave that one. The search finds `///` and `//!` comments. If you also write `/** */`, `#[doc = ".."]` or `include_str!` of a Markdown file, look there too.
3. **Calls of `route_method`.** If you write the method in the call, such as `Method::Get`, [use its shortcut](#apirouter-route-method) now. If the method is a value at run time, leave the call until step 3.

### 3. Move to 0.4

```diff
-axum-autodoc = "0.3"
+axum-autodoc = "0.4"
```

Keep your `features = [..]` as they are. Then run:

```sh
cargo tree -p axum-autodoc --depth 0
cargo check --workspace --all-targets --all-features
```

The first command must print `axum-autodoc v0.4.0` or a later 0.4 version. The second must finish with no error. If it does not, find the message in [If the build fails on 0.4](#if-the-build-fails-on-0-4). A `route_method` call whose method is a value at run time prints a warning now, or an error if you deny warnings. [Change it to the new form](#apirouter-route-method).

If several crates of a workspace depend on axum-autodoc, change all of them together. An `ApiRouter` of 0.3 and one of 0.4 are different types, so they cannot be nested or merged into each other. `cargo tree -d` lists a crate that is in the build twice.

The minimum Rust version stays 1.89 and the minimum axum version stays 0.8.4.

### 4. Check the result

Run your tests, the ones in doc comments included:

```sh
cargo test --workspace --all-features
```

Start the service and compare its document with the one you saved:

```sh
curl -fsS http://localhost:3000/openapi/json > after.json
diff before.json after.json && echo "same document"
```

Expect `same document`, and no error from `curl`. The one edit on this page that can change the document is `openapi_version` with a number other than `3.2.0`, `3.1.0` or `3.0.3`. It has [its own way to compare](#openapi-openapi-version). A route that is gone from the document, and from the client, has a tag that [`exclude_tags` did not read before](#exclude-tags-reads-every-tag). Any other difference is a bug. [Open an issue](https://github.com/HamCache/axum-autodoc/issues) with the two documents.

If you saved the TypeScript client in step 1, compare it too:

```sh
curl -fsS http://localhost:3000/client.ts > after-client.ts
diff before-client.ts after-client.ts && echo "same client"
```

## What 0.4 removes

| Removed                                                         | Warns since | Write instead                              |
| --------------------------------------------------------------- | ----------- | ------------------------------------------ |
| [`OpenApi::openapi_version`](#openapi-openapi-version)          | 0.3.6       | `OpenApi::spec_version` and `OpenApiVersion` |
| [`axum_autodoc::NoContent`](#nocontent)                         | 0.3.6       | `axum::response::NoContent`                |
| [`Operation::has_tag`](#operation-has-tag)                      | 0.3.1       | the `tags` field                           |
| [`Parameter::describe`](#parameter-describe)                    | 0.3.1       | the `description` field                    |
| [`Method::accepts_body`](#method-accepts-body)                  | 0.3.1       | a `matches!` of your own                   |
| [`Documented::into_inner`](#documented-into-inner)              | 0.3.1       | keep the response, or call `into_response` |

The whole functions under these headings come from [`examples/upgrading.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/upgrading.rs), which CI compiles and runs. To run it yourself:

```sh
git clone https://github.com/HamCache/axum-autodoc
cd axum-autodoc
cargo run -p axum-autodoc --example upgrading
```

It checks its own results. They are right when it ends with no panic and prints nothing after the lines of Cargo.

### `OpenApi::openapi_version`

The version is an enum now, so a typing mistake such as `"3.1.O"` stops the build instead of reaching the document.

```diff
-use axum_autodoc::OpenApi;
+use axum_autodoc::{OpenApi, OpenApiVersion};

-OpenApi::new().title("Users").openapi_version("3.1.0")
+OpenApi::new().title("Users").spec_version(OpenApiVersion::V3_1)
```

| Before                      | After                                | The document says |
| --------------------------- | ------------------------------------ | ----------------- |
| no call                     | no call                              | `3.2.0`           |
| `openapi_version("3.2.0")`  | `spec_version(OpenApiVersion::V3_2)` | `3.2.0`           |
| `openapi_version("3.1.0")`  | `spec_version(OpenApiVersion::V3_1)` | `3.1.0`           |
| `openapi_version("3.0.3")`  | `spec_version(OpenApiVersion::V3_0)` | `3.0.3`           |

**The compiler's hint is not enough here.** On 0.4 the error reads ``no method named `openapi_version` found for struct `OpenApi` `` and suggests `spec_version("3.1.0")`. That does not compile either. The error is then `mismatched types`, with ``expected `OpenApiVersion`, found `&str` `` under the argument. Change the argument to the enum too.

**Another number.** `openapi_version` wrote any number you gave it, such as `3.1.1`. The enum writes the three numbers in the table. To keep yours, pick the enum value with the same first two numbers and set the field in a [`transform`](/guide/documentation-page#transform-the-document):

```rust
fn openapi_3_1_1() -> OpenApi {
    OpenApi::new()
        .title("Users")
        .spec_version(OpenApiVersion::V3_1)
        .transform(|document| document["openapi"] = "3.1.1".into())
}
```

A document that goes through a `transform` has its keys in alphabetical order, so the plain `diff` of step 4 reports a difference. Sort the keys of both files with `jq` first:

```sh
diff <(jq -S . before.json) <(jq -S . after.json) && echo "same document"
```

A `transform` changes only the document that is served or exported. In code, `ApiRouter::document()` says `3.1.0`.

**A version read at run time.** `OpenApiVersion` parses from text, with or without the third number. It refuses text that names no supported version, so the function that reads it returns a `Result`:

```diff
-OpenApi::new().title("Users").openapi_version(&version)
+OpenApi::new().title("Users").spec_version(version.parse()?)
```

The whole function:

```rust
fn openapi_from_env() -> Result<OpenApi, Box<dyn std::error::Error>> {
    let version = std::env::var("OPENAPI_VERSION").unwrap_or_else(|_| "3.2".to_string());
    Ok(OpenApi::new().title("Users").spec_version(version.parse()?))
}
```

| Text                       | Result                       | The document says |
| -------------------------- | ---------------------------- | ----------------- |
| `3.2` or `3.2.0`           | `OpenApiVersion::V3_2`       | `3.2.0`           |
| `3.1`, `3.1.0` or `3.1.1`  | `OpenApiVersion::V3_1`       | `3.1.0`           |
| `3.0`, `3.0.3` or `3.0.4`  | `OpenApiVersion::V3_0`       | `3.0.3`           |
| `3`, `3.3`, `2.0` or empty | an `UnknownOpenApiVersion`   |                   |

The third number is read and dropped, where `openapi_version` kept it. The error is `axum_autodoc::error::UnknownOpenApiVersion`, which holds the text.

### `NoContent`

axum has a type of the same name that answers the same `204` with no body and is documented the same way. Only the import changes:

```diff
-use axum_autodoc::{ApiRouter, NoContent};
+use axum::response::NoContent;
+use axum_autodoc::ApiRouter;
```

If you wrote `axum_autodoc::NoContent` in full, write `axum::response::NoContent` there. If you import everything with `use axum_autodoc::*;`, add `use axum::response::NoContent;`.

The handler stays as it is:

```rust
async fn delete_user(Path(_id): Path<u32>) -> NoContent {
    NoContent
}
```

**Do not take the compiler's hint.** On 0.4 the error reads ``unresolved import `axum_autodoc::NoContent` `` and suggests `axum_autodoc::DocContext`, because the names look alike. `DocContext` is an unrelated type.

**Comparing or defaulting the value.** The crate's type implemented `PartialEq`, `Eq` and `Default`; axum's does not. This matters only if you compare the value, usually in a test, or call `NoContent::default()`. Compare the status, and write `NoContent` for the value:

```diff
-assert_eq!(delete_user(Path(1)).await, NoContent);
+assert_eq!(delete_user(Path(1)).await.into_response().status(), StatusCode::NO_CONTENT);
```

The new line needs `use axum::http::StatusCode;` and `use axum::response::IntoResponse;`. If a struct of yours holds a `NoContent` and derives `PartialEq` or `Default`, use `()` in the struct and return `NoContent` from the handler.

### `Operation::has_tag`

You call `has_tag` when you read the generated document in code, for example in a test. `tags` is a public `Vec<String>`:

```diff
-operation.has_tag("Users")
+operation.tags.iter().any(|name| name == "Users")
```

If you call it in several places, keep the old name as a function of your own:

```rust
pub fn has_tag(operation: &Operation, tag: &str) -> bool {
    operation.tags.iter().any(|name| name == tag)
}
```

This function uses it to list the paths that carry a tag. `document` is what `ApiRouter::document()` returns:

```rust
pub fn paths_tagged(document: &Document, tag: &str) -> Vec<String> {
    document
        .operations()
        .filter(|(_, _, operation)| has_tag(operation, tag))
        .map(|(path, _, _)| path.to_string())
        .collect()
}
```

`Operation` and `Document` are in `axum_autodoc::openapi`. `add_tag` stays.

### `Parameter::describe`

You call `describe` in a [`DocInput` of your own](/guide/custom-extractors) that builds a parameter by hand. `description` is a public `Option<String>`. The old method returned the parameter, so the new code needs a `let mut`:

```diff
-Parameter::header("x-tenant", schema, true).describe("The tenant's id")
+let mut header = Parameter::header("x-tenant", schema, true);
+header.description = Some("The tenant's id".to_string());
+header
```

The whole function:

```rust
pub fn tenant_header() -> Parameter {
    let schema = Json::object([("type", Json::string("string"))]);
    let mut header = Parameter::header("x-tenant", schema, true);
    header.description = Some("The tenant's id".to_string());
    header
}
```

`Json` here is `axum_autodoc::openapi::Json`, the schema value, not axum's extractor. Inside `DocInput::describe`, add the parameter with `cx.operation().parameters.push(tenant_header())`.

The `describe` you implement for `DocInput`, `DocOutput` and `DocError` is another function and does not change.

### `Method::accepts_body`

The crate never used it, and what counts as "accepts a body" depends on your use. This function returns what `accepts_body` returned:

```rust
fn accepts_body(method: Method) -> bool {
    matches!(
        method,
        Method::Post | Method::Put | Method::Patch | Method::Delete
    )
}
```

```diff
-if method.accepts_body() {
+if accepts_body(method) {
```

`Method` here is `axum_autodoc::Method`.

### `Documented::into_inner`

`Documented<R, D>` is a wrapper you return from a handler, so the response is meant to go out through it. If you need the response itself, use it before you wrap it:

```diff
-let documented = Documented::<Response, Json<Vec<String>>>::new(response);
-let response = documented.into_inner();
-log_status(response.status());
+log_status(response.status());
+let documented = Documented::<Response, Json<Vec<String>>>::new(response);
```

**After you wrap it**, for example in a test that calls the handler, turn it into axum's `Response`, which has the status, the headers and the body:

```diff
-assert_eq!(names().await.into_inner().status(), StatusCode::OK);
+assert_eq!(names().await.into_response().status(), StatusCode::OK);
```

The new line needs `use axum::response::IntoResponse;`. `SocketConnection::into_inner`, which returns axum's raw socket, is a different method and stays.

**When you need the value inside.** `into_inner` returned the type you wrapped, such as `Json<Vec<String>>`, and `into_response` always returns axum's `Response`. To use the value itself, make it in a function of its own, which both the handler and the other code call. If `names` wrapped a `Json<Vec<String>>`, the edit is:

```diff
-let Json(names) = names().await.into_inner();
+let names = load_names();
```

The function and the handler that uses it:

```rust
fn load_names() -> Vec<String> {
    vec!["Ann".to_string()]
}

async fn names() -> Documented<Response, Json<Vec<String>>> {
    Documented::new(Json(load_names()).into_response())
}
```

## Deprecated in 0.4

### `ApiRouter::route_method`

`route_method(method, path, handler)` still works in 0.4 and prints a warning. It goes away in 0.5. There are two replacements, and which one you need depends on when you know the method.

**You know the method when you write the route.** Use the shortcut of that name. The document stays the same:

```diff
-.route_method(Method::Get, "/health", health)
+.get("/health", health)
```

There is one for each of the nine methods: `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `trace` and `connect`. Drop `Method` from the import if nothing else uses it.

**The method is a value**, read from a configuration file or passed to a function. Turn it into a filter with `.into()` and pass it to `routing::on`:

```diff
+use axum_autodoc::routing::on;

-ApiRouter::new().route_method(method, "/webhook", health)
+ApiRouter::new().route("/webhook", on(method.into(), health))
```

```rust
fn webhook_route(method: Method) -> ApiRouter {
    ApiRouter::new().route("/webhook", on(method.into(), health))
}
```

The conversion, `From<Method> for MethodFilter`, is new in 0.4, so this second form is the one edit you cannot make on 0.3.6. Keep `route_method` there, where it prints no warning, and change it in step 3. [Composing routers](/guide/composition#a-method-chosen-at-run-time) has more on it, reading the method from text included.

## What is new in 0.4

You need none of this to upgrade. Each one is off until you use it, and the program from before the upgrade compiles no new feature.

| To | Use | Read |
| -- | --- | ---- |
| find a response body that does not match its schema, in your tests | `client.check_bodies()`, feature `check-bodies` | [Testing](/guide/testing#check-the-bodies-too) |
| check tokens with the keys an identity provider publishes | `JwtKeys::from_jwks(&set)`, feature `jwt` | [Authentication](/guide/auth#keys-from-an-identity-provider) |
| take an API key in a header, a query parameter or a cookie | `ApiKey<T>` and `ApiKeyAuth` | [Authentication](/guide/auth#api-keys) |
| keep types that derive `Validate` from the `validator` crate | `axum_autodoc::with_validator`, feature `validator` | [Validation](/guide/validation#with-the-validator-crate) |
| document the requests your API sends | `.webhook::<T>(name, detail)` | [Webhooks](/guide/webhooks) |
| serve a public document and an internal one | `.add_openapi(openapi, protect)` | [Documentation page](/guide/documentation-page#more-than-one-document) |

### The 404 of an unknown path

On 0.3.6 a layer in `map_docs` also answered for every path your app does not have, unless you set a `.fallback(..)` of your own. With a login on the docs, a mistyped address got a `401`. On 0.4 it gets the `404` of your app. Change a test or a monitor that expects the old answer.

### `exclude_tags` reads every tag

A route can also get a tag from an extractor or a return type of yours that calls `cx.operation().add_tag("Internal")`. On 0.3.6 the document showed that tag, but `exclude_tags(["Internal"])` did not see it and left the route in. On 0.4 the route leaves the document and the TypeScript client, as every other route with the tag does. It is still served.

If your callers use such a route through the client, give it another tag, or take the tag out of `exclude_tags`.

### The path of a field named after a keyword

This is about a field written with `r#`, such as `r#type`, in a type that garde validates. When its rule failed, the answer on 0.3.6 had `"path": "r#type"`. On 0.4 it has `"path": "type"`, the name the client sent, and a field inside another one gives `event.type`. Change a client or a test that looks for the `r#`.

### The text of a route conflict

`finish` now prints `documentation route /openapi/json is also used by another route`. Change a log filter or a test that looks for the old words. `FinishError::RouteConflict` itself is the same.
### New names in the crate root

The root now has `ApiKey`, `ApiKeyAuth`, `ApiKeyLocation` and `api_key_matches`. If you write `use axum_autodoc::*` beside another `*` import that has one of them, the compiler calls the name ambiguous. Import the one you mean by name.

## If you cannot upgrade now

`axum-autodoc = "0.3"` never moves to 0.4 by itself, because Cargo treats 0.3 and 0.4 as incompatible. Your build stays on 0.3.6 until you edit `Cargo.toml`. Security fixes go into the latest minor release only ([Security policy](https://github.com/HamCache/axum-autodoc/blob/main/SECURITY.md)), so plan the move: 0.3 gets none once 0.4 is out.

## If the build fails on 0.4

Find the message here. The wording changes a little with how you wrote the use, so look for the name of the item:

| The compiler says                                                         | Go to                                                    |
| ------------------------------------------------------------------------- | -------------------------------------------------------- |
| ``no method named `openapi_version` found for struct `OpenApi` ``         | [`OpenApi::openapi_version`](#openapi-openapi-version)   |
| `mismatched types`, ``expected `OpenApiVersion`, found `&str` ``          | [`OpenApi::openapi_version`](#openapi-openapi-version)   |
| ``unresolved import `axum_autodoc::NoContent` ``                          | [`NoContent`](#nocontent)                                |
| ``no method named `has_tag` found for reference `&Operation` ``           | [`Operation::has_tag`](#operation-has-tag)               |
| ``no method named `describe` found for struct `Parameter` ``              | [`Parameter::describe`](#parameter-describe)             |
| ``no method named `accepts_body` found for enum `Method` ``               | [`Method::accepts_body`](#method-accepts-body)           |
| ``no method named `into_inner` found for struct `Documented<R, D>` ``     | [`Documented::into_inner`](#documented-into-inner)       |
| ``use of deprecated method `axum_autodoc::ApiRouter::<S>::route_method` `` | [`ApiRouter::route_method`](#apirouter-route-method)     |

For a removed item, the edit is the same as on 0.3.6. Step 2 missed the use because it is in a target, a feature or a platform you did not build, in a doc comment, or under an `allow`. The `route_method` message is new in 0.4, so step 2 could not show it.

For an error that names anything else, see [Troubleshooting](/guide/troubleshooting) or [open an issue](https://github.com/HamCache/axum-autodoc/issues), because code that builds without warnings on 0.3.6 is meant to build on 0.4.
