# Validation

With the `garde` feature, one struct gives you deserialization, validation and the schema, like `t.Object` in Elysia.

```toml
axum-autodoc = { version = "0.1", features = ["garde"] }
garde = { version = "0.23", features = ["derive", "email"] }
```

## One struct, three jobs

```rust
#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[garde(length(min = 1, max = 50))]
    name: String,
    #[garde(email)]
    email: String,
}
```

`schemars` reads `#[garde(...)]` directly, so `length`, `range`, `email`, `url`, `pattern` and friends show up in the schema as `minLength`, `maximum`, `format`, and so on. The rules you validate with are exactly the rules your clients see.

## Validated extractors

| Extractor   | Reads                                 | Documents                                  |
| ----------- | ------------------------------------- | ------------------------------------------ |
| `Body<T>`   | a JSON body                           | the request body, `400`, `413` and `415`   |
| `Query<T>`  | the query string                      | the query parameters and `400`             |
| `Params<T>` | path parameters                       | the path parameters and `400`              |

Each one deserializes, then runs `T::validate`, and only then calls your handler.

```rust
#[api(summary = "Create a user")]
async fn create_user(Auth(_claims): Auth<Claims>, Body(body): Body<NewUser>) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
        nickname: Some(body.email),
    })
}
```

## Errors

Failures respond with a `RequestRejection` body, also published in the document:

```json
{ "error": "validation", "issues": [{ "path": "email", "message": "not a valid email: value is missing `@`" }] }
```

| `error`                  | Status |
| ------------------------ | :----: |
| `validation`             | `400`  |
| `malformed`              | `400`  |
| `unsupported_media_type` | `415`  |
| `payload_too_large`      | `413`  |
| `unauthorized`           | `401`  |

## Arrays in the query string

The validated `Query<T>` reads repeated keys as arrays, so `?tag=a&tag=b` fills a `Vec<String>`. That is also how the TypeScript client sends arrays.

```rust
#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[garde(length(min = 1))]
    tag: Vec<String>,
}
```

::: warning axum's own `Query`
axum's `Query<T>` cannot read arrays. Use the validated one, or `axum_extra::extract::Query`, for those.
:::
