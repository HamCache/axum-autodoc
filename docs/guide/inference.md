# What gets inferred

Every extractor and return type in a handler signature describes itself. This page lists what each one adds to the document.

## Requests

| In the signature                        | In the document                                                     |
| --------------------------------------- | ------------------------------------------------------------------- |
| `Json<T>`, `Form<T>`, `String`, `Bytes` | request body, plus axum's own rejections (`400`, `413`, `415`, `422` as plain text) |
| `Path<T>` / `Params<T>`                 | path parameters: scalars, structs by field name, tuples by position, `#[serde(flatten)]` |
| `Query<T>` (axum or validated)          | query parameters with `required` taken from the schema, plus `400`  |
| `Body<T>`, `Query<T>`, `Params<T>`      | `400` (and `413`, `415` for bodies) with `RequestRejection`         |
| `Auth<C>` / `Option<Auth<C>>`           | `bearerAuth` security scheme, `security` (with `{}` when optional) and `401` |

Path parameters always match the route template: every `{name}` segment is documented (as a string when the extractor does not describe it), and a parameter that is not in the template is dropped.

## Responses

| In the signature                        | In the document                                   |
| --------------------------------------- | ------------------------------------------------- |
| `Json<T>` / `Created<T>` / `NoContent`  | `200` / `201` / `204`                             |
| `Result<T, E: DocError>`                | the success response plus every status `E` lists  |

A typed error lists its statuses once, in `DocError`, and every handler that returns it gets them:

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

## Operations

| From                  | In the document                                                    |
| --------------------- | ------------------------------------------------------------------ |
| handler function name | `operationId` (deduplicated across modules) and a default summary  |
| `///` doc comment     | summary (first line) and description (the rest), with `#[api]`    |
| `#[deprecated]`       | `deprecated: true`, with `#[api]`                                  |

`list_users` becomes operation `list_users` with the summary "List users". Generic arguments are stripped, so `search::<InMemory>` is still `search`. An explicit `operation_id` always wins and is reserved before generated ids are deduplicated.

## Schemas

Schemas live once under `#/components/schemas` and are referenced with `$ref`. Only schemas reachable from a published operation are kept, so hidden or excluded routes do not leak their types.

Request types are described the way serde **deserializes** them and response types the way serde **serializes** them:

- an `Option<T>` field is optional in a request body,
- but required and nullable in a response.

When one type is used in both directions and the two shapes differ, the request side is named `…Input`, for example `Note` and `NoteInput`.

::: info Nothing to register
There is no list of schemas or paths to maintain. If a type appears in a handler, it appears in the document.
:::
