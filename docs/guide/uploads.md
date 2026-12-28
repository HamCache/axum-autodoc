---
title: "Multipart file uploads in axum with OpenAPI docs"
description: "Upload<T> reads a multipart/form-data body into one validated struct in axum and documents the form fields and files in OpenAPI."
---

# Uploads

With the `multipart` feature, `Upload<T>` reads a `multipart/form-data` body into one struct, validates it and documents it. It turns on `garde`. For a form type that uses the `validator` crate, turn on `validator` too and take `Upload` from [`with_validator`](/guide/validation#with-the-validator-crate); a rule on a `File` itself has to go [on the struct](/guide/validation#when-it-does-not-compile) there.

```toml
axum-autodoc = { version = "0.4", features = ["multipart"] }
```

## One struct for the form

Text fields, numbers, booleans and lists are plain fields. A file is a `File`, which keeps the file name, the content type and the bytes:

```rust
#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct NewAvatar {
    #[garde(skip)]
    pub image: File,
    #[garde(length(max = 100))]
    pub caption: Option<String>,
}
```

```rust
#[api(
    summary = "Upload an avatar",
    description = "A multipart form with the image and an optional caption."
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    Params(path): Params<UserPath>,
    Upload(form): Upload<NewAvatar>,
) -> Result<Status<201, Json<AvatarResponse>>, FindUserError> {
    state.users.find_user(UserId(path.id)).await?;
    Ok(Status(Json(AvatarResponse {
        bytes: form.image.bytes.len(),
        content_type: form.image.content_type,
        caption: form.caption,
    })))
}
```

A `Vec<File>` takes several files under one name, and an `Option<File>` makes the file optional. Fields are coerced the same way a query string is, so `age=3` fills a `u8`. A repeated name fills a `Vec`.

## Run it

[`examples/upload.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/upload.rs) serves `NewAvatar` on `POST /avatar` with its OpenAPI document. Run it from a checkout:

```bash
cargo run -p axum-autodoc --example upload --features multipart
```

It listens on `127.0.0.1:3004`, serves the docs page at `/openapi` and the document at `/openapi/json`. Post a file with `curl`:

```bash
curl -F image=@avatar.png -F caption=me http://127.0.0.1:3004/avatar
```

A caption over 100 characters fails the `garde` rule and answers `400`. The [`users` example](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples/users) serves the same form under `POST /users/{id}/avatar`.

## What gets documented

- the request body as `multipart/form-data`, with a `File` field as `{ "type": "string", "format": "binary" }` and a `Vec<File>` as an array of those,
- `400`, `413` and `415` with `RequestRejection`, as for `Body<T>`.

A body that is not `multipart/form-data` answers `415`. A failed validation, a missing field, a file where text was expected and an unreadable form all answer `400` with the same body as the other validated extractors. A form over axum's body limit answers `413`, so raise `DefaultBodyLimit` for large files.

## How big, and how much memory

axum's `DefaultBodyLimit` is 2 MiB, and a larger form answers `413`. `Upload<T>` reads every part into memory, each file as `Bytes`, before your handler runs, so a request can hold at least as many bytes as its form has. Raising the limit with `DefaultBodyLimit::max(..)` raises that for every concurrent upload: with a 100 MiB limit, ten uploads in flight can hold at least 1 GiB. Set the limit on the route that takes the form, not the whole app, and size it for how many uploads you expect at once. A file you do not need whole in memory (a large video, say) is better served by axum's own `Multipart` with `Field::chunk`, which streams.

::: info Plain `Multipart`
axum's own `Multipart` still works. It is documented as `multipart/form-data` with an object schema and no fields, since nothing says what the handler reads.
:::

The [TypeScript client](/guide/typescript-client#uploads) takes the same struct as a `FormData` body.
