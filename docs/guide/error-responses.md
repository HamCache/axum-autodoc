---
title: "Error responses: document and send errors from axum handlers"
description: "Document the statuses an axum handler can return in OpenAPI with DocError, #[derive(DocError)] and #[api(response(..))], and map extractor rejections to your own error body."
---

# Error responses

Inference documents the statuses a handler's types can produce. The wording and the body of an error are yours: one status per variant of your own error enum, or an `#[api(response(..))]` on the route. The runnable version of the snippets is `examples/readme.rs` and, for the `Result` forms below, `examples/errors.rs`, and `tests/error_overrides.rs` checks that the served document carries each status below. Run the second one from the repository root and open `http://127.0.0.1:3007/openapi`:

```sh
cargo run -p axum-autodoc --example errors
```

## An error enum with `#[derive(DocError)]`

An error enum that derives `DocError` documents one response per variant. The `///` comment of a variant is the response description, `#[doc_error(status = ..)]` its status and `#[doc_error(body = ..)]` on the enum the JSON body every variant shares:

```rust
#[derive(DocError)]
#[doc_error(body = ErrorResponse)]
#[allow(dead_code)]
enum ProfileError {
    /// Missing or expired access token
    #[doc_error(status = 401)]
    Unauthorized,
    /// Profile not found
    #[doc_error(status = 404)]
    NotFound,
    /// Profile store unavailable
    #[doc_error(status = 500)]
    StoreUnavailable,
}
```

The derive documents; the enum still has to be an `IntoResponse` that sends what it documents:

```rust
impl IntoResponse for ProfileError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Missing or expired access token"),
            Self::NotFound => (StatusCode::NOT_FOUND, "Profile not found"),
            Self::StoreUnavailable => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Profile store unavailable",
            ),
        };
        let body = ErrorResponse {
            message: message.to_string(),
        };
        (status, Json(body)).into_response()
    }
}
```

A handler that returns `Result<T, ProfileError>` gets the `200` from `T` and the three errors from the enum, each with the `ErrorResponse` schema. A variant without `status` does not compile, and neither does a status outside 100 to 599, a `status` on the enum or a `body` on a variant.

## Map the `Auth<C>` rejection to your own error

`Auth<C>` rejects with `AuthenticateError`, which answers `401` with the crate's own message. To answer with your own error instead, take the extractor as a `Result` and map the rejection:

```rust
#[api(summary = "Read your profile")]
async fn profile(
    auth: Result<Auth<Claims>, AuthenticateError>,
) -> Result<Json<Profile>, ProfileError> {
    let Auth(claims) = auth.map_err(|_| ProfileError::Unauthorized)?;
    match claims.sub.as_str() {
        "" => Err(ProfileError::NotFound),
        sub => Ok(Json(Profile {
            id: sub.to_string(),
            display_name: "Ann".to_string(),
        })),
    }
}
```

`AuthenticateError` is `axum_autodoc::error::AuthenticateError`. A `Result` input keeps the security requirement of `Auth<C>` (`bearerAuth`) but drops the `4xx` responses the extractor would document, so the `401` of the operation is the one `ProfileError` declares and the document names it once, with your message.

## Override the statuses with `#[api]`

For a route whose handler does not return an error type, declare the statuses on the route. `response(status, "description", body = ..)` replaces what inference documented for that status:

```rust
#[api(
    summary = "Read your profile settings",
    response(
        401,
        "Missing or expired access token",
        body = Json<ErrorResponse>
    ),
    response(500, "Profile store unavailable", body = Json<ErrorResponse>)
)]
async fn profile_settings(Auth(claims): Auth<Claims>) -> Json<Vec<String>> {
    Json(vec![claims.sub])
}
```

`Detail` has the same call for a route you describe with `.detail(..)`: `Detail::new().response_with::<Json<ErrorResponse>>(500, "Profile store unavailable")`.

## Text and JSON errors are sent with status 200

axum never changes the status of a `Result`: `Err(e)` answers `e.into_response()`. A `String`, `&'static str`, `Box<str>` or `Cow<'static, str>` answers `200` as `text/plain`, and a `Json<E>` answers `200` as `application/json`. So a handler that returns `Result<T, String>` or `Result<T, Json<E>>` sends its error with status 200, and the document says `200`, because that is what is on the wire.

These two handlers answer their error with status 200, and the document says so:

```rust
async fn string_error(Path(id): Path<u32>) -> Result<Json<User>, String> {
    Err(format!("user {id} not found"))
}

async fn json_error(Path(id): Path<u32>) -> Result<Json<User>, Json<ApiError>> {
    Err(Json(ApiError::not_found(id)))
}
```

For a real error status, return `(StatusCode, Json<E>)`, which the document lists under `default` since the status is only known at run time, or derive `DocError` on an enum as above and send each variant with its status:

```rust
async fn find(Path(id): Path<u32>) -> Result<Json<User>, (StatusCode, Json<ApiError>)> {
    Err((StatusCode::NOT_FOUND, Json(ApiError::not_found(id))))
}
```

`examples/errors.rs` serves each of these side by side, so the served document shows the difference.

## axum's own error types

`axum::response::Result<T>` (its error is `ErrorResponse`) documents an empty `default`, since the error is a finished response. axum's rejections (`JsonRejection`, `FormRejection`, `QueryRejection`, `PathRejection` and the others) document each status they can produce, with a `text/plain` string body. [Inference](/guide/inference#errors) lists them all.

```rust
async fn axum_result(Path(id): Path<u32>) -> axum::response::Result<Json<User>> {
    match id {
        1 => Ok(Json(user(1, "Ann"))),
        _ => Err(ErrorResponse::from(StatusCode::NOT_FOUND)),
    }
}

async fn reject(
    payload: Result<Json<NewUser>, JsonRejection>,
) -> Result<Json<User>, JsonRejection> {
    let Json(new) = payload?;
    Ok(Json(user(2, &new.name)))
}
```

Taken as a `Result` input, a rejection is yours to answer, and the operation drops the `4xx` the extractor would add. Map it to your own error and document that error:

```rust
async fn map_rejection(
    payload: Result<Json<NewUser>, JsonRejection>,
) -> Result<Json<User>, (StatusCode, Json<ApiError>)> {
    let Json(new) = payload.map_err(|rejection| {
        let body = ApiError {
            message: rejection.body_text(),
        };
        (rejection.status(), Json(body))
    })?;
    Ok(Json(user(2, &new.name)))
}
```

## The 400 and 401 body

The validated extractors and `Auth<C>` answer a failed request with one JSON body, `RequestRejection`, which the document publishes as a schema. It has an `error` that names the kind of failure and an `issues` list:

```json
{ "error": "validation", "issues": [{ "path": "email", "message": "not a valid email: value is missing `@`" }] }
```

| Type               | Is                                                                                       |
| ------------------ | ---------------------------------------------------------------------------------------- |
| `RequestRejection` | the body: `error: RejectionKind` and `issues: Vec<RequestIssue>`                         |
| `RejectionKind`    | `error`, written in snake case: `validation`, `malformed`, `unsupported_media_type`, `payload_too_large` or `unauthorized`; it may grow, so match it with a wildcard arm |
| `RequestIssue`     | one failure: `path`, such as `address.city`, empty when the whole request failed, and `message` |

All three are at the crate root. The status follows the kind: `400` for `validation` and `malformed`, `415` for `unsupported_media_type`, `413` for `payload_too_large` and `401` for `unauthorized`.

The error types behind the body are in `axum_autodoc::error`, so a handler can take an extractor as a `Result` and answer the failure itself:

| Type              | An extractor that fails with it              | Variants                                                        |
| ----------------- | -------------------------------------------- | --------------------------------------------------------------- |
| `BodyRejection`   | `Body<T>` and `Upload<T>` (feature `garde` or `validator`, `multipart`) | `Malformed`, `UnsupportedMediaType`, `PayloadTooLarge`, `Validation` |
| `InputRejection`  | `Query<T>`, `Params<T>`, `Headers<T>` and `Cookies<T>` (feature `garde` or `validator`) | `Malformed`, `Validation`                         |
| `AuthenticateError` | `Auth<C>` (feature `jwt`)                  | `Missing`, `Invalid`                                            |
| `ApiKeyRejection` | `ApiKey<T>`                                  | `Missing`, `Invalid`, `Failed` (the response `verify` returned, sent as it is) |

Each one, and the four failures inside them (`MalformedRequest`, `ValidationError`, `PayloadTooLarge`, `UnsupportedMediaType`), implements `IntoResponse` with this same body. As with the `Auth<C>` rejection above, a `Result` input keeps the extractor's body and parameters and drops its `4xx` responses, so document what you answer instead.

To use the body for an extractor of your own, return one of those failures from its `FromRequestParts` and document it with `RequestRejection::document(cx, status)` in its `describe` ([Custom extractors](/guide/custom-extractors)). It writes the `application/json` response for that status with the `RequestRejection` schema.

## Register the routes

Nothing changes in how the routes are added; the statuses come from the types and the attribute. Add both to the `ApiRouter` chain:

```rust
.get("/profile", profile)
.get("/profile/settings", profile_settings)
```

The served document then holds, for `GET /profile`, a `401` described as "Missing or expired access token", a `404` as "Profile not found" and a `500` as "Profile store unavailable", each with `#/components/schemas/ErrorResponse`, next to the `200` with `Profile`. `GET /profile/settings` has the `401` and the `500` the attribute declares.
