---
title: "Configure the OpenAPI document and docs page"
description: "Set the title, version, servers, paths, Scalar or Swagger UI reference page and OpenAPI version served by an axum-autodoc router."
---

# Documentation page

Everything about the served document and the reference page is set on `OpenApi`, which you pass to `ApiRouter::openapi(..)`. The defaults follow `@elysiajs/openapi`.

You do not have to call it: with no `.openapi(..)`, `finish` serves the page at `/openapi`, the document at `/openapi/json` and the client at `/client.ts`, and the document is titled "API" at version "1.0.0". Call `.openapi(..)` to change those, or anything below. The docs routes are on by default, in release builds too: [Production](/guide/production) shows how to protect or switch them off.

## A full configuration

```rust
fn openapi() -> OpenApi {
    OpenApi::new()
        .title("User API")
        .version("1.2.0")
        .description("Everything about users")
        .license("MIT")
        .server("https://api.example.com")
        .tag("Users", "User management")
        .path("/openapi")
        .spec_path("/openapi/json")
        .provider(Provider::Scalar(
            ScalarRenderer::default().version("1.79.0"),
        ))
        .exclude_paths(["/internal/*"])
        .exclude_methods(["OPTIONS"])
        .exclude_tags(["Internal"])
        .terms_of_service("https://example.com/terms")
        .contact(
            "API team",
            Some("https://example.com"),
            Some("api@example.com"),
        )
        .external_docs("https://docs.example.com", Some("Guides"))
        .extension("logo", serde_json::json!({ "url": "/logo.svg" }))
        .export_ts("web/api.ts")
}
```

## Document

| Method                                  | Sets                                                     |
| --------------------------------------- | -------------------------------------------------------- |
| `.title(..)`, `.version(..)`, `.description(..)` | `info`                                          |
| `.license(spdx)`, `.license_url(name, url)` | `info.license`; `spdx` must be an exact, case-sensitive SPDX id, because under 3.0 a single id is also written as a `https://spdx.org/licenses/{id}.html` url and a wrong id gives a url that answers 404 |
| `.terms_of_service(url)`                | `info.termsOfService`                                    |
| `.contact(name, url, email)`            | `info.contact`                                           |
| `.server(url)`                          | an entry in `servers`                                    |
| `.tag(name, description)`               | an entry in `tags`                                       |
| `.security_scheme(name, scheme)`        | an entry in `components.securitySchemes` (HTTP, API key, OAuth2, OpenID Connect, mutual TLS), see [Authentication](/guide/auth#security-schemes) |
| `.security_scheme_description(name, text)` | the `description` of a registered scheme               |
| `.external_docs(url, description)`      | `externalDocs`                                           |
| `.extension(name, value)`               | a top-level `x-` field (the prefix is added if missing)  |
| `.spec_version(OpenApiVersion::V3_1)`   | the OpenAPI version (default `V3_2`); `V3_1` and `V3_0` change what is written, see [Compatibility](/guide/compatibility#openapi-versions) |
| `.transform(\|document\| ..)`          | rewrites the serialized document, see [Transform the document](#transform-the-document) |

## Routes

| Method                       | Default         |                                                         |
| ---------------------------- | --------------- | ------------------------------------------------------- |
| `.path(..)`                  | `/openapi`      | the reference page                                      |
| `.spec_path(..)`             | `{path}/json`   | the JSON document                                       |
| `.client_path(Some(..))`     | `/client.ts`    | the TypeScript client; `None` turns it off              |
| `.export_ts(file)`           | off             | write the client to a file when the router is finished (debug builds) |
| `.export_spec(file)`         | off             | write the document to a file the same way               |
| `.export_in_release(true)`   | `false`         | let both exports run in release builds too, for CI to export from an optimized build ([Production](/guide/production)) |
| `.embed_spec(true)`          | `false`         | put the document inside the page instead of fetching it |
| `.enabled(false)`            | `true`          | switch every documentation route off at runtime         |

## Under a prefix

You can mount the finished router under a prefix with axum's `Router::nest`, or run it behind a proxy that strips one. The docs page links to the document relative to itself, so it loads at `/api/openapi` as it does at `/openapi`. The paths inside the document carry no prefix, so set `.server("/api")`. Without it the page's test requests and code samples go to `/users` instead of `/api/users`:

```rust
fn app() -> Result<Router, Box<dyn std::error::Error>> {
    let api = ApiRouter::new()
        .openapi(OpenApi::new().title("Users").server("/api"))
        .get("/users", list_users)
        .try_finish(())?;
    Ok(Router::new()
        .route("/", get(|| async { "home" }))
        .nest("/api", api))
}
```

That is [`examples/mounted.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/mounted.rs). The TypeScript client takes the prefix in its base URL: `createClient("https://example.com/api")`.

The page does not load its document in these cases:

- `.path("/")` or `.spec_path("/")` in a nested app. axum serves a nested `/` at `/api`, not at `/api/`, so the relative link misses. Give both a path of their own.
- A page on a wildcard path, such as `.path("/docs/{*page}")`, under a prefix. Its depth changes with the request, so it links to the spec path as configured.
- A page opened with a trailing slash that its path does not have, such as `/openapi/` through a layer that trims it. Open it without the slash.
- A proxy that serves the page at a path of another depth, such as `/internal/docs` for `/openapi`. The link is resolved from the address in the browser. Strip a prefix and keep the rest of the path.

To avoid the link altogether, put the document inside the page with `.embed_spec(true)`.

## Leaving routes out

`exclude_paths` takes exact paths or prefixes ending in `*`, `exclude_methods` takes method names and `exclude_tags` drops every route with one of those tags. A `*` prefix matches what follows it: `/internal/*` matches `/internal/users` and not `/internal`, so list both when the prefix is a route too. A route marked `#[api(hide)]` or `Detail::new().hide()` is left out the same way. Excluded routes are still served; only the document skips them, together with any schema nothing else uses. `exclude_tags` and `.hide()` also leave out [webhooks](/guide/webhooks#names-and-routers).

```rust
OpenApi::new()
    .exclude_paths(["/internal/*"])
    .exclude_methods(["OPTIONS"])
    .exclude_tags(["Internal"])
```

```rust
#[api(hide)]
async fn health() -> &'static str {
    "ok"
}
```

## More than one document

One app can serve several documents of the same routes, such as a public reference and an internal one. `openapi(..)` sets the main document, and each `add_openapi(..)` adds another with an `OpenApi` of its own and a closure that protects it. It needs axum-autodoc 0.4.

The steps below make one program, with these crates and imports:

```toml
axum = "0.8"
axum-autodoc = "0.4"
axum-extra = { version = "0.12", features = ["typed-header"] }
schemars = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

```rust
use axum::Json;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::WWW_AUTHENTICATE;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum_autodoc::error::FinishError;
use axum_autodoc::{ApiRouter, OpenApi, api, api_key_matches};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Basic;
use schemars::JsonSchema;
use serde::Serialize;
```

**1. Write the routes.** There is one for everyone and one for staff:

```rust
#[derive(Serialize, JsonSchema)]
struct Product {
    id: u32,
    name: String,
}

#[derive(Serialize, JsonSchema)]
struct Margin {
    product_id: u32,
    percent: u32,
}

#[api(summary = "List the products")]
async fn list_products() -> Json<Vec<Product>> {
    Json(vec![Product {
        id: 1,
        name: "Tea".to_string(),
    }])
}

#[api(summary = "List the margins")]
async fn list_margins() -> Json<Vec<Margin>> {
    Json(vec![Margin {
        product_id: 1,
        percent: 40,
    }])
}
```

**2. Tag the internal routes, leave the tag out of the public document** with `exclude_tags`, and add a second document that keeps it. The second needs a `path` and a `client_path` of its own; its JSON is at `{path}/json`:

```rust
fn app(password: StaffPassword) -> Result<axum::Router, FinishError> {
    ApiRouter::new()
        .openapi(OpenApi::new().title("Shop API").exclude_tags(["Internal"]))
        .add_openapi(
            OpenApi::new()
                .title("Shop API, internal")
                .path("/internal/openapi")
                .client_path(Some("/internal/client.ts")),
            |docs| docs.layer(from_fn_with_state(password, staff_only)),
        )
        .get("/products", list_products)
        .group("/margins", |margins| {
            margins.tag("Internal").get("/", list_margins)
        })
        .try_finish(())
}
```

**3. Write the check for the closure.** It receives a router that holds only the routes of this document. This one asks for a user name and a password, which a browser can send, so people can open the page:

```rust
#[derive(Clone)]
struct StaffPassword(String);

async fn staff_only(
    State(password): State<StaffPassword>,
    login: Option<TypedHeader<Authorization<Basic>>>,
    request: Request,
    next: Next,
) -> Response {
    let is_staff = login.is_some_and(|TypedHeader(Authorization(login))| {
        login.username() == "staff" && api_key_matches(login.password(), &password.0)
    });
    if is_staff {
        next.run(request).await
    } else {
        let ask = [(WWW_AUTHENTICATE, "Basic realm=\"internal docs\"")];
        (StatusCode::UNAUTHORIZED, ask).into_response()
    }
}
```

Open the page without the password in the address and type it when the browser asks. With `http://staff:dev@localhost:3011/..` the page opens but cannot load its document, because browsers refuse such an address in a script. The browser sends this password with every request for the page, so serve it over HTTPS only. Everyone who has it is the same user to your app, and nothing limits how often someone may guess, so make it long and random, such as the output of `openssl rand -hex 32`. If you have a login already, check that in the closure instead.

**4. Serve it.** The password comes from the environment, and an empty one lets nobody in:

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let password = std::env::var("STAFF_PASSWORD").map_err(|_| "set STAFF_PASSWORD")?;
    let port = std::env::var("PORT").unwrap_or_else(|_| "3011".to_string());
    let app = app(StaffPassword(password))?;
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    eprintln!("public docs at http://localhost:{port}/openapi");
    eprintln!("internal docs at http://localhost:{port}/internal/openapi");
    axum::serve(listener, app).await?;
    Ok(())
}
```

The app now serves:

| Path | Who | Lists |
| ---- | --- | ----- |
| `/openapi`, `/openapi/json`, `/client.ts` | everyone | `/products` |
| `/internal/openapi`, `/internal/openapi/json`, `/internal/client.ts` | `staff` with the password | `/products` and `/margins` |

This is [`examples/multiple_documents.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/multiple_documents.rs). In a clone of the repository, run it with:

```bash
STAFF_PASSWORD=dev cargo run -p axum-autodoc --example multiple_documents --features extra
```

### What is shared and what is not

- **Documents hide routes, they do not protect them.** `/margins` still answers everyone in the example. Put your login on the route too, with [`Auth`](/guide/auth) or a layer.
- **Everything on `OpenApi` is per document**: title, servers, tags, security schemes, OpenAPI version, page, filters, transforms, exports and `enabled`. `enabled(false)` on one leaves the others on. Give each export a file of its own.
- **A route left out takes its schemas with it**, and its tag, so the public document and client do not name `Margin`. The exception is a type published with [`model::<T>()`](/guide/composition#models): it is in every document, so do not publish an internal type that way.
- **Use `.tag(..)` to choose, not a path.** `.tag("Internal")` on a group, or before a `nest` or `merge`, reaches the routes and the [webhooks](/guide/webhooks) in it. `exclude_paths` does not reach webhooks, and `"/margins/*"` does not match `/margins` itself, so you would have to list both. A tag inside `guard(Detail::new().tag(..))` does not reach webhooks either.
- **Look at the public document before you ship it**, or compare it in a test. Schema names are chosen for all documents together, so a public type can be called `Product2` or `ProductInput` because an internal route uses another `Product`. That tells a careful reader that the other one exists, but not what is in it. Rename one of them with `#[schemars(rename = "..")]` to avoid it.
- **`#[api(hide)]` and `.hide()` hide from every document.** Use a tag for a route that one of them should show.
- **`map_docs` wraps all documents**, after the closure of each. An app that protects its docs with `map_docs` therefore protects the ones it adds later. To have one public and one protected, protect the second in its closure, as above, and leave `map_docs` out.
- **Each path is used once.** When two documents share a path, the first keeps it and `try_finish` returns `FinishError::RouteConflict { path }`. A second document with no `client_path` meets the first at `/client.ts`; set another path, or `.client_path(None)`.
- **`document()` returns the main document**, and `typescript_client(&document)` the client of the document you give it. The [test client](/guide/testing) checks each route against the first document that has it, so internal routes are checked too.
- **`add_openapi` on a router you pass to `nest` or `merge` is ignored**, as `openapi` is. Call it on the outermost router.

## Scalar or Swagger UI

Scalar is the default, pinned to `@scalar/api-reference` 1.79.0. Swagger UI uses `swagger-ui-dist` 5.35.0. Both versions are pinned so a new CDN release cannot break your page.

The default Scalar page uses a soft light and dark palette that follows the visitor's system setting, and Scalar's own light and dark toggle keeps working. Set `.config("theme", "purple")` or any other Scalar theme, or `.config("customCss", "...")`, and the page uses exactly that instead, with no palette added.

```rust
vec![
    Provider::scalar(),
    Provider::swagger_ui(),
    Provider::SwaggerUi(
        SwaggerRenderer::default()
            .version("5.0.0")
            .option("deepLinking", true)
            .theme("light.css")
            .dark_theme("dark.css"),
    ),
    Provider::None,
]
```

| Renderer          | Methods                                                                 |
| ----------------- | ----------------------------------------------------------------------- |
| `ScalarRenderer`  | `.version(..)`, `.cdn(script_url)`, `.config(key, value)` for Scalar's configuration |
| `SwaggerRenderer` | `.version(..)`, `.cdn(base_url)`, `.option(key, value)`, `.theme(css)`, `.dark_theme(css)` |

The two `.cdn(..)` methods take different things. `ScalarRenderer::cdn` takes the full URL of the Scalar script, such as `https://assets.example.com/scalar.js`. `SwaggerRenderer::cdn` takes a base URL, such as `https://assets.example.com/swagger-ui`, and the page loads `swagger-ui.css` and `swagger-ui-bundle.js` from under it. `.version(..)` has no effect once `.cdn(..)` is set.

`Provider::None` serves only the JSON document.

### Integrity hashes

With the pinned default version and the default CDN, the page loads each script (and Swagger UI's stylesheet) with an `integrity` hash and `crossorigin="anonymous"`, so a CDN that serves other bytes is refused by the browser. A custom `.cdn(..)` or `.version(..)` loads without the `integrity` hash, since the crate cannot know the hash of a file you host or a version it has not pinned. [Production](/guide/production) covers hosting the files yourself.

### Caching

The docs page, the document and the client are built once, when the router is finished. Each answers with a strong `ETag` and `Cache-Control: no-cache`, and a request whose `If-None-Match` matches gets `304 Not Modified` with no body, so a reload costs a header exchange instead of the whole document.

## Your own docs page

Redoc, RapiDoc or any other page is a `DocsRenderer`. It receives a `DocsPage` (its `title`, the link to the document in `spec_href`, the configured spec path in `spec_url` and, with `embed_spec(true)`, the `embedded_spec`) and returns the HTML:

```rust
struct Redoc;

impl DocsRenderer for Redoc {
    fn render(&self, page: &DocsPage) -> String {
        format!("<redoc spec-url=\"{}\"></redoc>", page.spec_href)
    }
}
```

Pass it with `Provider::custom(Redoc)`. `DocsRenderer` and `DocsPage` are public at the crate root; `DocsPage` is `#[non_exhaustive]`, so read its fields rather than building one. Link to `spec_href`: it is relative to the page, so it still works when the app is mounted under a prefix, where `spec_url` does not.

## Transform the document

Anything OpenAPI has that this crate does not model, such as callbacks, links, `x-tagGroups` or the 3.2 `$self`, is one `transform` away. ([Webhooks](/guide/webhooks) have a method of their own.) It runs on the serialized JSON of the chosen version before the document is served, exported to a file or embedded in the page, and several run in the order you call them:

```rust
fn openapi_hooks() -> OpenApi {
    OpenApi::new()
        .security_scheme(
            "bearer",
            SecurityScheme::Http {
                scheme: "bearer".to_string(),
                bearer_format: Some("JWT".to_string()),
            },
        )
        .security_scheme_description("bearer", "A signed access token")
        .transform(|document| document["x-audience"] = serde_json::json!("public"))
        .export_spec("web/openapi.json")
        .export_in_release(false)
        .provider(Provider::custom(Redoc))
}
```

With a transform, the served and exported keys come out in alphabetical order, because the document passes through `serde_json::Value`. The TypeScript client is rendered from the typed document before the transform, so a transform does not reach it.

`export_spec` writes the served document, transform included, when the router is finished, in debug builds only, and a write failure is handled like `export_ts`'s: `finish` prints it, `try_finish` returns it as `FinishError::Export`. `export_in_release(true)` lets CI export from an optimized build.

## Protect the docs routes

The docs routes are public unless you protect them. [Production](/guide/production) puts the choices together: `.enabled(false)`, `map_docs`, and the compile-time switch. `map_docs` layers only the docs page, the spec and the client, which are added after your own routes, so a layer on the app would have to wrap everything. It receives a router holding just those three routes, and those of every document you [added](#more-than-one-document), which is then merged into the app:

```rust
fn protect_docs<S: Clone + Send + Sync + 'static>(router: ApiRouter<S>) -> ApiRouter<S> {
    router.map_docs(|docs| docs.layer(axum::middleware::from_fn(require_key)))
}
```

Only the hooks of the outermost router run; a router passed to `nest` or `merge` has its hooks ignored.

### Conflicts

The docs, spec and client routes are checked against every documented path, the nested, hidden and excluded ones included, whatever the method. A route of yours on one of them (even `POST /openapi/json`) is `FinishError::RouteConflict { path }` from `try_finish`, and `finish` prints it and serves your routes without the colliding docs route. The same holds for a route that only serves: `route_service`, `get_service` and the other method services, a method router with nothing documented (`any(..).fallback_service(..)`), and `nest_service`, whose whole prefix counts: `nest_service("/openapi", ..)` claims `/openapi/json` too, while `/openapi-assets` claims nothing. Flat, nested and merged routers alike, the error names the first docs path in conflict. A path added through `map_router` cannot be read, so it is not checked: a `GET` route on a docs path there is axum's panic at startup, while a route with another method is merged onto the docs path without a warning.

```rust
let conflict = ApiRouter::new()
    .get("/openapi/json", health)
    .try_finish(())
    .err();
let conflicted = matches!(conflict, Some(FinishError::RouteConflict { .. }));
```
