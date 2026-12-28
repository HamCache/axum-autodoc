---
title: "Document custom axum extractors and responses"
description: "Implement DocInput, DocOutput and DocError so your own axum extractors, responses and errors appear in the OpenAPI document."
---

# Custom extractors

Your own extractors, responses and error types join the document by implementing one trait. That is also what makes an undocumented type a compile error: a handler only becomes a route when every argument and its return type can describe itself.

## Extractors: `DocInput`

```rust
struct TenantId(String);

impl DocInput for TenantId {
    fn describe(cx: &mut DocContext<'_>) {
        cx.response(403, "tenant is missing or suspended");
    }
}
```

`TenantId` still implements axum's `FromRequestParts` as usual; `DocInput` only adds what it means for the document. Here every route that takes a `TenantId` gets a `403`.

## Error types: `DocError`

A `Result<T, E>` handler documents the success response of `T` plus whatever `E` describes.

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

For an enum, derive it instead: one `#[doc_error(status = ..)]` per variant, its `///` line as the description and an enum-level `#[doc_error(body = ..)]` as the JSON body they share. A variant without a status, a status outside 100 to 599, a `status` on the enum itself or a `body` on a variant does not compile. [Error responses](/guide/error-responses) has the full example.

## Responses: `DocOutput`

`DocOutput` is the return-side twin of `DocInput`. `Json<T>`, `Created<T>`, axum's `NoContent`, `()`, `String`, `&'static str`, `Html<T>`, `Result<T, E: DocError>` and every response tuple axum accepts are already covered ([Inference](/guide/inference#axum-and-axum-extra-coverage) lists them); implement it for your own `IntoResponse` types. Its `describe` calls the same `DocContext` methods an input does:

```rust
impl DocOutput for Maintenance {
    fn describe(cx: &mut DocContext<'_>) {
        cx.json_response::<Notice>(503, "Down for maintenance");
    }
}
```

`examples/responses.rs` serves this response next to every other form.

To document the response of a value you return without a type of its own, wrap it: `Documented::new(value)` is a `Documented<R, D>` that forwards `IntoResponse` from `R` and documents `D: DocOutput`. `#[api(response(.., body = ..))]` on a handler that returns `impl IntoResponse` writes that wrapper for you ([Route details](/guide/route-details#impl-intoresponse)).

The same wrapper is the way to document your own `IntoResponseParts` type: put it in a tuple with the body, and wrap the tuple in `Documented`, naming the response it adds. The trait that documents a part inside a tuple is internal, so a part type of your own has no `DocOutput` of its own to implement:

```rust
impl IntoResponseParts for ServedBy {
    type Error = Infallible;

    fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        res.headers_mut().insert(
            HeaderName::from_static("x-served-by"),
            HeaderValue::from_static(self.0),
        );
        Ok(res)
    }
}

async fn served_by() -> Documented<(ServedBy, Json<User>), Json<User>> {
    Documented::new((ServedBy("api-1"), Json(ann())))
}
```

## `DocContext`

`DocContext` is the builder every `describe` receives.

| Method                                   | Adds                                                  |
| ---------------------------------------- | ----------------------------------------------------- |
| `body::<T>(content_type)`                | a request body                                        |
| `raw_body(content_type, schema)`         | a request body with a schema you build as an `openapi::Json` |
| `response(status, description)`          | a response without a body                             |
| `json_response::<T>(status, description)`| a JSON response                                       |
| `content_response::<T>(status, content_type)` | a response in another media type                 |
| `raw_response(status, content_type, schema)` | a response in a media type with a schema you build as an `openapi::Json` |
| `error_responses::<T>(&[(status, description)])` | several error responses sharing one body      |
| `path_params_from::<T>()`                | path parameters from a struct or tuple                |
| `query_params_from::<T>()`               | query parameters from a struct                        |
| `security_scheme(name, scheme)`          | a security requirement and its scheme                 |
| `require_security(name)`                 | a requirement of a scheme declared elsewhere          |
| `input_schema::<T>()`, `output_schema::<T>()` | a `$ref` to `T` as a request or response schema  |
| `inline_input_schema::<T>()`             | `T`'s request schema written inline, with no `$ref` at its top |
| `method()`                               | reads the `Method` of the operation being described   |
| `path_params()`                          | reads the route's path parameter names in order: `["id"]` for `/users/{id}` |
| `operation()`                            | direct access to the `openapi::Operation`             |

A scheme a custom input requires is required for the whole operation: it is added to every alternative of the operation's `security`, as [Auth](/guide/auth#how-security-requirements-combine) describes. `cx.require_security(name)` and `cx.operation().require_security(name)` do the same; the first also compiles with `AXUM_AUTODOC_ENABLED=false`, where `operation()` does not exist.

`raw_body` and `raw_response` take a schema built with `openapi::Json`, which the build with the documentation switched off does not have, and `operation()` does not exist there at all ([Compile-time switch](/guide/compile-time-switch)).

An extractor that answers its own `400` or `401` can document it with `RequestRejection::document(cx, 400)`, which writes the crate's own rejection body for that status; [Error responses](/guide/error-responses#the-400-and-401-body) has the types behind it.

Error types for the public API live in `axum_autodoc::error`.
