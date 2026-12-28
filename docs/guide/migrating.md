---
title: "Migrate from utoipa or aide to axum-autodoc"
description: "Move an axum API documented with utoipa or aide to axum-autodoc: what each annotation becomes, how to swap the router and docs page, and how to compare the two documents."
---

# Migrating from utoipa and aide

Both libraries document the same axum handlers, so the move is mostly deleting: what utoipa and aide ask you to write beside a handler, axum-autodoc reads from its signature. This page maps one to the other and shows how to check that the document did not change on the way.

The code shapes of utoipa and aide below are the ones in their own READMEs ([utoipa](https://github.com/juhaku/utoipa), [utoipa-axum](https://github.com/juhaku/utoipa/tree/master/utoipa-axum), [aide](https://github.com/tamasfe/aide) and its [axum example](https://github.com/tamasfe/aide/tree/master/examples/example-axum)); check them against the version you use. [Why axum-autodoc](/guide/why) compares what each of the three does, and when another library is the better choice.

## Plan the move

1. Move **one router at a time**. `ApiRouter` serves what it does not document, so an old and a new module can live in one app ([Add to an existing app](/guide/existing-app)).
2. Keep the old document. Serve both for a while, or save the old one with `curl`, and compare them at the end ([Compare the documents](#compare-the-documents)).
3. Start with a module whose handlers use `Json`, `Path` and `Query`. The rest (auth, multipart, streams) have their own pages.

## From utoipa

A handler that utoipa documents carries an attribute that repeats its signature:

<!-- unchecked -->
```rust
#[utoipa::path(
    get,
    path = "/pets/{id}",
    responses(
        (status = 200, description = "Pet found successfully", body = Pet),
        (status = NOT_FOUND, description = "Pet was not found")
    ),
    params(
        ("id" = u64, Path, description = "Pet database id to get Pet for"),
    )
)]
async fn get_pet_by_id(Path(id): Path<u64>) -> Result<Json<Pet>, StatusCode> {
    // ...
}
```

In axum-autodoc the path is on the route and the `Path` argument is the parameter, so the same handler needs only what the signature cannot say, here the description of the `404`:

```rust
#[api(summary = "Find a user")]
async fn find_user(Path(id): Path<u32>) -> Result<Json<User>, FindUserError> {
    match id {
        0 => Err(FindUserError::NotFound(id)),
        id => Ok(Json(User {
            id,
            name: "Ann".to_string(),
            nickname: None,
        })),
    }
}
```

`FindUserError` says its `404` once, for every handler that returns it ([Error responses](/guide/error-responses)). The route is `.get("/{id}", find_user)`.

| utoipa                                              | axum-autodoc                                                   |
| --------------------------------------------------- | -------------------------------------------------------------- |
| `#[derive(ToSchema)]`                               | `#[derive(JsonSchema)]` from schemars 1                        |
| `#[utoipa::path(get, path = "..")]`                 | `.get("/path", handler)`; the method and the path are the route's |
| `params(..)`, `IntoParams`                          | the `Path`, `Query` and `Headers` arguments                    |
| `request_body = T`                                  | the `Json<T>` or `Body<T>` argument                            |
| `responses((status = 200, body = T))`               | the return type; extra statuses with `#[api(response(404, "..", body = ..))]` or a `DocError` |
| `/// doc comment` as summary and description        | the same, read by `#[api]`                                     |
| `#[derive(OpenApi)] #[openapi(paths(..), components(schemas(..)))]` | `.openapi(OpenApi::new()..)` and `.model::<T>()` for a schema no route uses |
| `utoipa-swagger-ui`, `utoipa-scalar`                | built in: `Provider::scalar()` (default) or `Provider::swagger_ui()` |
| `OpenApiRouter` and `routes!`                       | `ApiRouter` and `.get(..)`                                     |
| `security(("bearer" = []))`                         | `Auth<C>` adds `bearerAuth`; `Detail::security(..)` names another scheme |
| `tag = ".."`                                        | `.tag(..)` on a group, or `#[api(tag = "..")]`                 |

A schema derive that carries attributes (`#[schema(..)]`, `value_type`) moves to schemars' own (`#[schemars(..)]`, for example `#[schemars(with = ..)]` for another type's schema); see its documentation for the list. Serde attributes carry over: schemars reads them the way serde does.

## From aide

aide's router lists each route with a documentation function beside it:

<!-- unchecked -->
```rust
ApiRouter::new()
    .api_route("/{id}", get_with(get_todo, get_todo_docs).delete_with(delete_todo, delete_todo_docs))
    .finish_api_with(&mut api, api_docs)
    .layer(Extension(Arc::new(api)))
    .with_state(state)
```

| aide                                              | axum-autodoc                                                    |
| ------------------------------------------------- | --------------------------------------------------------------- |
| `aide::axum::ApiRouter`                           | `axum_autodoc::ApiRouter`                                       |
| `.api_route(path, get_with(h, docs).post_with(..))` | `.route(path, routing::get(h).post(h2))`, or `.get(path, h)`; the `docs` closure becomes `#[api(..)]` or a `Detail` |
| `finish_api_with(&mut api, ..)` and `Extension(Arc::new(api))` | `.openapi(OpenApi::new().title(..))` and `.finish(state)`; there is no `OpenApi` value to share |
| `impl IntoApiResponse` as a return type           | a concrete type, or `impl IntoResponse` with `#[api(response(.., body = ..))]` ([Route details](/guide/route-details#impl-intoresponse)) |
| `#[derive(OperationIo)]` and `OperationInput` / `OperationOutput` | `DocInput` and `DocOutput` ([Custom extractors](/guide/custom-extractors)) |
| `.with_state(state)`                              | `.finish(state)`                                                |
| the docs routes you add (`Redoc`, `Scalar`, `Swagger`) | built in, at `/openapi`; `Provider::custom(..)` for another page |
| `TransformOperation` closures                     | `#[api(..)]` options, or `.detail(&Detail::new()..)`            |

aide builds its schemas with schemars, so the `JsonSchema` derives stay. axum-autodoc needs schemars **1**: check the one your aide version uses with `cargo tree -i schemars`, and move to 1 first if you are on an earlier one. A derive from another major version implements a different trait, and the compiler says `JsonSchema` is not satisfied ([Troubleshooting](/guide/troubleshooting#type-jsonschema-is-not-satisfied)).

## What the move changes

- **The default OpenAPI version is 3.2.0.** utoipa writes 3.1. If a consumer needs 3.1, set `.spec_version(OpenApiVersion::V3_1)` and the document stays 3.1 ([Compatibility](/guide/compatibility#openapi-versions)).
- **A handler that does not compile.** axum-autodoc refuses a route it cannot describe; an attribute-based library documents what the attribute says, whatever the signature. Each error has a fix ([Troubleshooting](/guide/troubleshooting)).
- **Request and response schemas are separate.** A type whose serialized and deserialized shapes differ is published twice, the request side as `…Input` ([What gets inferred](/guide/inference)).
- **Validation comes from the same types.** With `garde`, or [`validator`](/guide/validation#with-the-validator-crate), `Body<T>`, `Query<T>` and `Params<T>` validate and document their rules (for `validator`, import them from `axum_autodoc::with_validator`), and answer a failure with a [JSON error body](/guide/error-format). axum's own extractors answer with plain text, as before.
- **A TypeScript client is served** at `/client.ts` and exported with `export_ts` ([TypeScript client](/guide/typescript-client)).
- **The docs routes are public by default.** If your old docs page was behind a layer, put the layer in `map_docs` ([Production](/guide/production)).

## Compare the documents

Save the document of the old build, then the new one, and diff them with a tool that understands OpenAPI, such as [oasdiff](https://github.com/oasdiff/oasdiff), or with `diff` after sorting the keys with `jq -S`:

```sh
curl -s http://localhost:3000/openapi/json | jq -S . > new.json
diff <(jq -S . old.json) new.json
```

Expect these differences, and read the rest: the `openapi` field (unless you set the version), operation ids (axum-autodoc uses the handler's function name, deduplicated across modules), tags (a route has none unless you give it one), schema names and the `…Input` components, and the responses axum-autodoc adds because the signature says them (every status an extractor can answer).

Move the next router when the diff holds only what you meant to change. When the last router is moved, remove utoipa or aide and its UI crate from `Cargo.toml`.
