---
title: "Configure the OpenAPI document and docs page"
description: "Set the title, version, servers, paths, Scalar or Swagger UI reference page and OpenAPI version served by an axum-autodoc router."
---

# Documentation page

Everything about the served document and the reference page is set on `OpenApi`, which you pass to `ApiRouter::openapi(..)`. The defaults follow `@elysiajs/openapi`.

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
| `.openapi_version("3.1.0")`             | the `openapi` field (default `3.2.0`; `3.1.x` and `3.0.x` change what is written, see [Compatibility](/guide/compatibility#openapi-versions)) |
| `.transform(\|document\| ..)`          | rewrites the serialized document, see [Transform the document](#transform-the-document) |

## Routes

| Method                       | Default         |                                                         |
| ---------------------------- | --------------- | ------------------------------------------------------- |
| `.path(..)`                  | `/openapi`      | the reference page                                      |
| `.spec_path(..)`             | `{path}/json`   | the JSON document                                       |
| `.client_path(Some(..))`     | `/client.ts`    | the TypeScript client; `None` turns it off              |
| `.export_ts(file)`           | off             | write the client to a file when the router is finished (debug builds) |
| `.export_spec(file)`         | off             | write the document to a file the same way               |
| `.export_in_release(true)`   | `false`         | let both exports run in release builds too              |
| `.embed_spec(true)`          | `false`         | put the document inside the page instead of fetching it |
| `.enabled(false)`            | `true`          | switch every documentation route off at runtime         |

## Leaving routes out

`exclude_paths` takes exact paths or prefixes ending in `*`, `exclude_methods` takes method names and `exclude_tags` drops every route with one of those tags. A route marked `#[api(hide)]` or `Detail::new().hide()` is left out the same way. Excluded routes are still served; only the document skips them, together with any schema nothing else uses.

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

## Scalar or Swagger UI

Scalar is the default, pinned to `@scalar/api-reference` 1.79.0. Swagger UI uses `swagger-ui-dist` 5.35.0. Both versions are pinned so a new CDN release cannot break your page.

```rust
vec![
    Provider::scalar(),
    Provider::swagger_ui(),
    Provider::SwaggerUi(
        SwaggerRenderer::default()
            .version("5.0.0")
            .cdn("https://cdn.example.com/swagger.js")
            .option("deepLinking", true)
            .theme("light.css")
            .dark_theme("dark.css"),
    ),
    Provider::None,
]
```

| Renderer          | Methods                                                                 |
| ----------------- | ----------------------------------------------------------------------- |
| `ScalarRenderer`  | `.version(..)`, `.cdn(url)`, `.config(key, value)` for Scalar's configuration |
| `SwaggerRenderer` | `.version(..)`, `.cdn(url)`, `.option(key, value)`, `.theme(css)`, `.dark_theme(css)` |

`Provider::None` serves only the JSON document.

## Your own docs page

Redoc, RapiDoc or any other page is a `DocsRenderer`. It receives a `DocsPage` (its `title`, the `spec_url` and, with `embed_spec(true)`, the `embedded_spec`) and returns the HTML:

```rust
struct Redoc;

impl DocsRenderer for Redoc {
    fn render(&self, page: &DocsPage) -> String {
        format!("<redoc spec-url=\"{}\"></redoc>", page.spec_url)
    }
}
```

Pass it with `Provider::custom(Redoc)`. `DocsRenderer` and `DocsPage` are public at the crate root; `DocsPage` is `#[non_exhaustive]`, so read its fields rather than building one.

## Transform the document

Anything OpenAPI has that this crate does not model, such as webhooks, callbacks, links, `x-tagGroups` or the 3.2 `$self`, is one `transform` away. It runs on the serialized JSON of the chosen version before the document is served, exported to a file or embedded in the page, and several run in the order you call them:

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

`map_docs` layers only the docs page, the spec and the client, which are added after your own routes, so a layer on the app would have to wrap everything. It receives a router holding just those three routes, which is then merged into the app:

```rust
fn protect_docs<S: Clone + Send + Sync + 'static>(router: ApiRouter<S>) -> ApiRouter<S> {
    router.map_docs(|docs| docs.layer(axum::middleware::from_fn(require_key)))
}
```

Only the hooks of the outermost router run; a router passed to `nest` or `merge` has its hooks ignored.

### Conflicts

The docs, spec and client routes are checked against every documented path, the nested, hidden and excluded ones included, whatever the method. A route of yours on one of them (even `POST /openapi/json`) is `FinishError::RouteConflict { path }` from `try_finish`, and `finish` prints it and serves your routes without the colliding docs route. The same holds for a route that only serves: `route_service`, `get_service` and the other method services, a method router with nothing documented (`any(..).fallback_service(..)`), and `nest_service`, whose whole prefix counts: `nest_service("/openapi", ..)` claims `/openapi/json` too, while `/openapi-assets` claims nothing. Flat, nested and merged routers alike, the error names the first docs path in conflict. A path added through `map_router` cannot be read, so a collision there is still axum's panic.

```rust
let conflict = ApiRouter::new()
    .get("/openapi/json", health)
    .try_finish(())
    .err();
let conflicted = matches!(conflict, Some(FinishError::RouteConflict { .. }));
```
