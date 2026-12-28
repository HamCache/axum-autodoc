---
title: "Validation in axum with garde or validator and OpenAPI schemas"
description: "One axum request struct that deserializes, validates with garde or validator and documents its rules in the OpenAPI schema, with structured 400 validation errors."
---

# Validation

With the `garde` feature, one struct gives you deserialization, validation and the schema, like `t.Object` in Elysia. If your types already use the `validator` crate, read this page for how the extractors work and [With the validator crate](#with-the-validator-crate) for what to write.

```toml
axum-autodoc = { version = "0.4", features = ["garde"] }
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
| `Headers<T>` | request headers                      | one header parameter per field and `400`   |
| `Cookies<T>` | the `Cookie` header                  | one cookie parameter per field and `400`   |
| `Upload<T>` | a multipart form                      | the form, `400`, `413` and `415`, see [Uploads](/guide/uploads) |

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

The `path` is the Rust name of the field, without the `r#` of a name such as `r#type`, also when serde renames the field. A field inside another one gives `address.city`, and one in a list gives `addresses[0].city`.

| `error`                  | Status |
| ------------------------ | :----: |
| `validation`             | `400`  |
| `malformed`              | `400`  |
| `unsupported_media_type` | `415`  |
| `payload_too_large`      | `413`  |
| `unauthorized`           | `401`  |

`RequestRejection`, `RejectionKind` and `RequestIssue`, the error types behind each row and how to document the same body for an extractor of your own are in [Error responses](/guide/error-responses#the-400-and-401-body).

A body larger than axum's `DefaultBodyLimit`, 2 MiB unless you change it, answers `413` with `error: "payload_too_large"` before your handler runs. `Body<T>` reads the whole body into memory to parse it, so raising the limit raises the memory one request can take; see [Uploads](/guide/uploads#how-big-and-how-much-memory) for the same trade with files.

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

## Headers and cookies

`Headers<T>` and `Cookies<T>` read a struct from the request the same way `Query<T>` does, then run `T::validate`:

```rust
#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct ClientInfo {
    #[serde(rename = "x-request-id")]
    #[garde(length(min = 8))]
    pub request_id: String,
    #[serde(rename = "x-retries")]
    #[garde(range(max = 5))]
    pub retries: Option<u8>,
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct Session {
    #[garde(length(min = 8))]
    pub sid: String,
    #[garde(range(min = 1))]
    pub theme: Option<u32>,
}
```

```rust
#[api(
    summary = "Read the session",
    description = "The session comes from the `sid` and `theme` cookies, the caller from two headers."
)]
pub async fn session(
    Headers(client): Headers<ClientInfo>,
    Cookies(session): Cookies<Session>,
) -> Json<SessionResponse> {
    Json(SessionResponse {
        sid: session.sid,
        theme: session.theme.unwrap_or(0),
        request_id: client.request_id,
        retries: client.retries.unwrap_or(0),
    })
}
```

Each field becomes one `in: header` or `in: cookie` parameter, `required` when the schema says so, and the route gets the `400` response.

- Header names are matched case-insensitively against the field names, so name the field the way you want the header documented, with `#[serde(rename = "x-request-id")]`. A `#[serde(flatten)]` field matches case-insensitively too, with two limits. Under `#[serde(flatten)]` a `#[serde(alias)]` name is matched only when it is written in lowercase (without `flatten`, an alias matches in any case), so write the alias in lowercase. A non-string field under `#[serde(flatten)]`, such as a plain `u32`, answers `400` because serde buffers flattened content as strings; give that field `#[serde(deserialize_with = "..")]`.
- Cookie names are case-sensitive. Every `Cookie` header is read, split on `;`, and each pair on its first `=`. Values are not percent-decoded.
- Values are coerced like a query string, so `x-retries: 3` fills a `u8`, a repeated header fills a `Vec` and `true` fills a `bool`.
- A missing required value or one that cannot be coerced answers `400` with `error: "malformed"`, and a failed rule answers `400` with `error: "validation"`, both as `RequestRejection`.

::: info Cookies in the TypeScript client
A browser manages cookies, so the client does not send them. They stay in the JSDoc of the call. Headers are typed in `options.headers`.
:::

## With the validator crate

The same six extractors exist for types that derive `Validate` from the [`validator`](https://docs.rs/validator) crate. Turn on the `validator` feature, which needs axum-autodoc 0.4. The `garde` feature is not needed:

```toml
axum = "0.8"
axum-autodoc = { version = "0.4", features = ["validator"] }
schemars = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
validator = { version = "0.21", features = ["derive"] }
```

Take the extractors from `axum_autodoc::with_validator` instead of the crate root:

```rust
use axum_autodoc::with_validator::{Body, Query};
use axum_autodoc::{ApiRouter, Created, api};
use schemars::JsonSchema;
use serde::Deserialize;
```

```rust
use validator::{Validate, ValidationError};

#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[validate(length(min = 1, max = 50))]
    name: String,
    #[validate(email(message = "not a valid email"))]
    email: String,
    #[validate(custom(function = "not_reserved"))]
    login: String,
    #[validate(nested)]
    addresses: Vec<Address>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Address {
    #[validate(length(min = 1))]
    city: String,
}

fn not_reserved(login: &str) -> Result<(), ValidationError> {
    if login == "admin" {
        return Err(ValidationError::new("reserved"));
    }
    Ok(())
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Options {
    #[validate(range(min = 1, max = 30))]
    trial_days: Option<u32>,
}

#[api(summary = "Create a user")]
async fn create_user(Query(options): Query<Options>, Body(user): Body<NewUser>) -> Created<String> {
    let days = options.trial_days.unwrap_or(14);
    Created(format!(
        "{} ({}, {}, {} addresses), {days} trial days",
        user.name,
        user.email,
        user.login,
        user.addresses.len()
    ))
}
```

Add the route and serve it as any other:

```rust
fn app() -> ApiRouter {
    ApiRouter::new().post("/users", create_user)
}
```

<!-- unchecked -->
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app().try_finish(())?).await?;
    Ok(())
}
```

`Body`, `Query`, `Params`, `Headers` and `Cookies` are there, and `Upload` when the `multipart` feature is on too. `multipart` turns on `garde`, so an app that takes uploads compiles both libraries. They read a request, answer a failure and write the document exactly as the ones above, so everything else on this page holds for them. An app can use both sets, even in one handler.

To move a handler that checks by hand, replace `Json<T>` and the `payload.validate()` call with `Body<T>`, and derive `JsonSchema` on the type. Your callers will see other answers when a request is refused. Each one now has this crate's [JSON body](/guide/error-format): a failed rule, in place of the body your handler built; bad JSON (`400`), a wrong content type (`415`) and a body that is too large (`413`), in place of axum's plain text; and a missing or mistyped field, which is a `400` where axum's `Json<T>` answers `422`.

### What a failed rule says

This body breaks four rules:

```sh
curl -H 'content-type: application/json' http://localhost:3000/users \
  -d '{ "name": "", "email": "ann", "login": "admin", "addresses": [{ "city": "Trang" }, { "city": "" }] }'
```

The answer is `400` with one issue for each, sorted by field:

```json
{
  "error": "validation",
  "issues": [
    { "path": "addresses[1].city", "message": "length (min: 1)" },
    { "path": "email", "message": "not a valid email" },
    { "path": "login", "message": "reserved" },
    { "path": "name", "message": "length (min: 1, max: 50)" }
  ]
}
```

- **`path`** is the Rust name of the field, without the `r#` of a name such as `r#type`, also when serde renames it. A rule on the whole struct, `#[validate(schema(..))]`, has the path of that struct, which is empty for the body itself. In a `nested` map the number is the position of the entry and not its key, as in `prices[0].amount`, because that is all validator reports.
- **`message`** is the `message` of the rule. validator has no text of its own, so without a `message` you get the name of the rule, or its `code` when you set one, followed by its limits. For a custom function it is the code you gave to `ValidationError::new`. Write a `message` for every rule a person will read. `required` is the exception: schemars does not compile `required(message = "..")`, so its message is always `required`.
- The value that was sent is never in the answer, so a password that is too short does not end up in a log. Your own `message` is sent as you wrote it.

validator does not run every rule each time, so a caller can fix one issue and then meet another:

- A `schema(..)` rule runs only when every field passed. To run it always, write `#[validate(schema(function = "..", skip_on_field_errors = false))]`.
- When a list fails its own `length`, its `nested` elements are not checked.

### Which rules the document shows

| Rule | In the schema |
| ---- | ------------- |
| `length(min, max, equal)` | `minLength` and `maxLength`, or `minItems` and `maxItems` on a list |
| `range(min, max)` | `minimum` and `maximum` |
| `email`, `url`, `ip` | `format: email`, `format: uri`, `format: ip` |
| `contains(pattern)`, `regex(path)` | `pattern` |
| `required` | the field is required and not nullable |
| `range(exclusive_min, exclusive_max)`, `does_not_contain`, `must_match`, `custom`, `schema`, `credit_card`, `non_control_character` | nothing: the rule runs, but clients do not see it. Say it in the field's doc comment, which becomes its description |

`credit_card` needs validator's `card` feature. `regex` takes a static, and the [`regex`](https://docs.rs/regex) crate (`regex = "1"`):

<!-- unchecked -->
```rust
use regex::Regex;
use std::sync::LazyLock;

static SLUG: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[a-z-]+$").unwrap());

#[derive(Deserialize, Validate, JsonSchema)]
struct NewPost {
    #[validate(regex(path = *SLUG))]
    slug: String,
}
```

### When it does not compile

- **`the trait bound Address: Serialize is not satisfied`.** validator keeps a copy of the value that failed, so a rule on a field needs a field type that serializes. Add `Serialize` to the derives of `Address` before you write `length(max = 5)` on a `Vec<Address>`, or `custom` or `required` on an `Address`. `nested` alone does not need it.
- **The same error for `File`.** A `File` does not serialize, so no rule can sit on a `File`, `Option<File>` or `Vec<File>` in `Upload<T>`. Check it in a function for the whole struct, where the message is yours:

  <!-- unchecked -->
  ```rust
  #[derive(Deserialize, Validate, JsonSchema)]
  #[validate(schema(function = "one_to_three_photos"))]
  struct Gallery {
      #[serde(default)]
      photos: Vec<File>,
  }

  fn one_to_three_photos(gallery: &Gallery) -> Result<(), ValidationError> {
      if (1..=3).contains(&gallery.photos.len()) {
          return Ok(());
      }
      Err(ValidationError::new("photos").with_message("send one to three photos".into()))
  }
  ```

- **`the trait bound T: Validate is not satisfied`, on a type with `#[validate(context = ..)]`.** Its rules need a value from your code, which an extractor cannot give. Take axum's `Json<T>` in the handler, call `validate_with_args(&context)`, a method of the trait `validator::ValidateArgs`, and answer a failure with [an error of your own](/guide/error-responses).

### Run it

The example is in the repository. It sends that body, prints the answer and exits:

```bash
cargo run -p axum-autodoc --example validator --features validator,test-client
```
