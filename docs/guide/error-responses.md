# Error responses

Inference documents the statuses a handler's types can produce. The wording and the body of an error are yours: one status per variant of your own error enum, or an `#[api(response(..))]` on the route. The runnable version of every snippet on this page is `examples/readme.rs`, and `tests/error_overrides.rs` checks that the served document carries each status below.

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

## Register the routes

Nothing changes in how the routes are added; the statuses come from the types and the attribute. Add both to the `ApiRouter` chain:

```rust
.get("/profile", profile)
.get("/profile/settings", profile_settings)
```

The served document then holds, for `GET /profile`, a `401` described as "Missing or expired access token", a `404` as "Profile not found" and a `500` as "Profile store unavailable", each with `#/components/schemas/ErrorResponse`, next to the `200` with `Profile`. `GET /profile/settings` has the `401` and the `500` the attribute declares.
