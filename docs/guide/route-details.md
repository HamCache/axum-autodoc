---
title: "Route details: summaries, tags and #[api]"
description: "Add summaries, descriptions, tags and deprecation to inferred axum routes with the #[api] attribute or with Elysia-style Detail."
---

# Route details

Inference covers the shape of a route. Summaries, tags and the like are yours to add, either with the `#[api]` attribute or with Elysia-style `Detail`.

## `#[api]`

`#[api]` attaches metadata without changing the handler.

```rust
#[api(tag = "Users", summary = "List users", description = "Newest first")]
async fn list_users() -> Json<Vec<User>> {
    Json(Vec::new())
}

#[api(response(429, "Too many requests"))]
async fn search<E: SearchEngine>(Query(query): Query<Search>) -> Json<Vec<String>> {
    Json(E::hits(&query.tag))
}

#[api(tags(Users, Admin), operation_id = "purgeUsers", deprecated)]
async fn purge() -> NoContent {
    NoContent
}

#[api(hide)]
async fn health() -> &'static str {
    "ok"
}
```

| Option                     | Effect                                         |
| -------------------------- | ---------------------------------------------- |
| `summary = ".."`           | operation summary                              |
| `description = ".."`       | operation description                          |
| `tag = ".."`, `tags(A, B)` | tags                                           |
| `operation_id = ".."`      | explicit `operationId`                         |
| `response(429, "..")`      | an extra documented status                     |
| `response(.., body = T, header(..), example(..))` | a typed body, headers and examples for that status, see below |
| `example("name", "{..}")`  | a named request body example                   |
| `deprecated`               | `deprecated: true`                             |
| `hide`                     | keep serving the route but leave it out of the document |

`#[api]` also reads `///` doc comments (the first line becomes the summary, the rest the description) and `#[deprecated]`. Without either, the summary comes from the function name: `list_users` becomes "List users".

Generic handlers work too, wherever they are declared, including inside a function body. A method of an `impl` block needs [`#[api_impl]`](#methods) on the block.

## Typed responses, headers and examples

`response(status, "description", ..)` takes three more options. They replace what inference documented for that status:

| Option                                    | Documents                                              |
| ----------------------------------------- | ------------------------------------------------------ |
| `body = T`                                | the response body as `T`'s schema, for any type that implements `DocOutput` (`Json<ErrorResponse>`, `Created<User>`, ..) |
| `header("name", T, "description")`        | a response header with `T`'s schema; the description is optional and defaults to empty |
| `example("name", "{..}")` or `example = "{..}"` | a named example of the body; the name defaults to `default` |

The JSON of an example is checked when the code compiles, and a request `example("name", "{..}")` beside it documents the request body the same way.

```rust
#[api(
    summary = "Invite a user",
    example(
        "ann",
        "{\"name\": \"Ann\", \"email\": \"ann@example.com\"}"
    ),
    response(
        201,
        "The invited user",
        body = Json<User>,
        header("location", String, "Where the user can be read"),
        example(
            "ann",
            "{\"id\": 1, \"name\": \"Ann\", \"nickname\": null}"
        )
    ),
    response(409, "The email is already invited", body = Json<ErrorResponse>)
)]
async fn invite(Body(body): Body<NewUser>) -> impl IntoResponse {
    let user = User {
        id: 1,
        name: body.name,
        nickname: None,
    };
    (StatusCode::CREATED, [("location", "/users/1")], Json(user))
}
```

Headers the response type already names (`Redirect`, a `TypedHeader` part, the cookie jars, `Attachment`, `EventStream`) are documented without `header(..)`; see [What gets inferred](/guide/inference#responses). A response lists each header once whatever its casing (`Location` and `location` are one entry): the first spelling written is kept, the header is required if any source requires it, and the later schema wins, and the later description when it has one. So a `Detail::response_header` (which documents its header as optional) over a built-in required header leaves it required. Examples on a schema come from `#[schemars(example = ..)]` on the type or field.

### `impl IntoResponse`

A handler may return `impl IntoResponse` when a `response(.., body = ..)` says what it sends. The macro wraps the return type in `Documented`, a public type that forwards `IntoResponse`, so the handler body stays as it is. A handler without a body in its `#[api(response(..))]` does not compile, and the error names the fix: add the body, or return a concrete type. Without the `macros` feature, write `Documented::<_, D>::new(..)` and implement `DocOutput` for `D` yourself. A method inside [`#[api_impl]`](#methods) works the same way. In a generic impl an opaque method may name the impl's generics and `Self` in its body and in its response headers (and `Self` in an inline parameter bound, `impl<T: Tagged<Self>> Repo<T>`, as in a `where` clause), and the document is written per instantiation: `Repo<u32>` and `Repo<String>` both compile and document their own types. A plain method (one that does not return `impl IntoResponse`) that does the same is a compile error on that schema, "a body or header naming the impl's generics needs `-> impl IntoResponse` in a generic #[api_impl]"; return `impl IntoResponse` or name a concrete type.

The macro checks the attribute at compile time: a `status` outside 100 to 599 in `response(..)`, and a second `#[api]` on one function, do not compile.

### Methods

`#[api]` on a method needs `#[api_impl]` on its `impl` block, which registers each method after the block. Without it the compile error says so:

```rust
struct Accounts;

#[api_impl]
impl Accounts {
    /// List the accounts
    #[api(tag = "Accounts", response(200, "All accounts"))]
    async fn list() -> Json<Vec<User>> {
        Json(Vec::new())
    }
}
```

Register `Accounts::list` like any handler: `.get("/accounts", Accounts::list)`. Generic impls and trait impls work too.

## `Detail`

`.detail(..)` applies to the route registered just before it, or to every route of a `group` that was just closed, the same way as Elysia's `detail`:

```rust
ApiRouter::new()
    .get("/tenant", tenant)
    .detail(&Detail::new().summary("Echo the tenant").tag("Tenants"))
```

`Detail` takes `.summary(..)`, `.description(..)`, `.tag(..)`, `.operation_id(..)`, `.deprecated()`, `.hide()`, `.security(..)` and `.response(status, description)`, and, for what `#[api]` writes with options, these:

| Method                                         | Documents                                              |
| ---------------------------------------------- | ------------------------------------------------------ |
| `.response_with::<T>(status, description)`     | a response whose body is `T`'s (`T: DocOutput`)        |
| `.response_header::<T>(status, name, description)` | a response header with `T`'s schema                |
| `.response_summary(status, summary)`           | the response's `summary` (written under 3.2 only)      |
| `.request_example(name, value)`                | a named request body example from any `Serialize` value |
| `.response_example(status, name, value)`       | a named example of that status's body                  |
| `.security_scopes(scheme, scopes)`             | a requirement of an OAuth2 or OpenID Connect scheme with scopes |

```rust
fn rate_limit_detail() -> Detail {
    Detail::new()
        .response_with::<Json<ErrorResponse>>(429, "Too many requests")
        .response_header::<u32>(429, "retry-after", "Seconds until the limit resets")
        .response_summary(429, "Rate limited")
        .request_example(
            "ann",
            serde_json::json!({ "name": "Ann", "email": "ann@example.com" }),
        )
        .response_example(
            429,
            "busy",
            serde_json::json!({ "message": "Try again in a minute" }),
        )
        .security_scopes("oauth", ["users:write"])
}
```

The schemes themselves are declared on `OpenApi`; see [Authentication](/guide/auth#security-schemes).

## Groups and guards

`group` mounts routes under a prefix. Inside it, `.tag(..)` tags the routes added after it and `.guard(..)` applies a `Detail` to them, like Elysia's `guard`. Both end with the group.

```rust
.group("/users", |users| {
    users
        .tag("Users")
        .get("/", list_users)
        .post("/", create_user)
        .get("/{id}", find_user)
})
.group("/admin", |admin| {
    admin
        .guard(Detail::new().tag("Admin"))
        .delete("/users", purge)
})
```

::: tip
Inside `group`, a route at `"/"` maps to the group prefix itself, so `/users` above, not `/users/`.
:::

## Plain axum routers

`ApiRouter` has axum's services, fallbacks and layers directly ([Composing routers](/guide/composition#served-not-documented)), and `map_router(..)` still gives you the underlying `axum::Router` for anything else axum offers:

```rust
.map_router(|router| router.route("/ping", axum::routing::get(plain)))
```

Routes added there are served but not documented, and the crate cannot read them, so a collision with a docs route is not a `RouteConflict`: a `GET` on a docs path there is axum's panic at startup, and a route with another method is merged onto the docs path without a warning. [Add it to an existing app](/guide/existing-app) shows how to document an axum `Router` you already have, route by route.
