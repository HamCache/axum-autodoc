---
title: "What gets inferred from axum handler signatures"
description: "How each axum extractor and return type, such as Path, Query, Json and Result, becomes parameters, request bodies and responses in the OpenAPI document."
---

# What gets inferred

Every extractor and return type in a handler signature describes itself. This page lists what each one adds to the document.

## Requests

| In the signature                        | In the document                                                     |
| --------------------------------------- | ------------------------------------------------------------------- |
| `Json<T>`, `Form<T>`, `String`, `Bytes` | request body, plus axum's own rejections (`400`, `413`, `415`, `422` as plain text) |
| `Path<T>` / `Params<T>`                 | path parameters: scalars, structs by field name, tuples by position, `#[serde(flatten)]` |
| `Query<T>` (axum or validated)          | query parameters with `required` taken from the schema, plus `400`  |
| `Body<T>`, `Query<T>`, `Params<T>`      | `400` (and `413`, `415` for bodies) with `RequestRejection`         |
| `Auth<C>` / `Option<Auth<C>>`           | `bearerAuth` security scheme, `security` and `401` |
| `ApiKey<T>` / `Option<ApiKey<T>>`       | the `apiKey` security scheme `T` names, `security` and `401` |
| `Headers<T>` / `Cookies<T>`             | one `header` or `cookie` parameter per field, plus `400`; header names match in any case ([Validation](/guide/validation#headers-and-cookies)) |
| `Upload<T>`                             | a `multipart/form-data` body, `File` fields as binary strings, plus `400`, `413`, `415` ([Uploads](/guide/uploads)) |
| `Multipart`, `WebSocketUpgrade`         | a `multipart/form-data` object body, a `101` response |
| `Socket<In, Out>`                       | a `101` response and `x-autodoc-websocket` with both schemas ([WebSockets](/guide/websockets)) |

Security is decided once per operation, whatever the order of the arguments. Every scheme the route requires (a required input, `.detail(..security..)`, a group's `guard`) is in one requirement object, so all of them are needed. The sides of an `Either` and an `Option` (the input or nothing) are alternatives, and the required schemes are added to each, so the anonymous `{}` is left only when nothing is required ([Auth](/guide/auth#how-security-requirements-combine)).

Path parameters always match the route template: every `{name}` segment is documented (as a string when the extractor does not describe it), and a parameter that is not in the template is dropped.

## Responses

| In the signature                        | In the document                                   |
| --------------------------------------- | ------------------------------------------------- |
| `Json<T>` / `Created<T>` / `axum::response::NoContent` | `200` / `201` / `204`              |
| `Form<T>`                               | `200` as `application/x-www-form-urlencoded` with `T`'s schema |
| `impl IntoResponse`                     | what `#[api(response(.., body = ..))]` names, see below |
| `Status<201, T>`                        | the responses of `T`, with its success status moved to `201` |
| `StatusCode`                            | a `default` response with no body                 |
| `(StatusCode, T)`                       | `T`'s responses under `default`, since the status is only known at run time |
| `(HeaderMap, T)`, `([(K, V); N], T)`, `AppendHeaders<_>` | as `T`; with a leading `StatusCode`, as `(StatusCode, T)`; any tuple axum accepts, one to sixteen parts, is covered below |
| `EventStream<T>` / `Sse<S>`             | `200` as `text/event-stream` ([Event streams](/guide/event-streams)) |
| `Redirect`                              | `303`, `307` and `308`, described as "Redirect", each with a `Location` header |
| `Response`, `Response<B>`, `Parts`      | nothing                                           |
| `Result<T, E: DocError>`                | the success response plus every status `E` lists, `axum::response::Result<T>` and axum's rejections included ([Error responses](/guide/error-responses)) |
| `(CookieJar, T)`, `(TypedHeader<H>, T)`, `Attachment<T>`, `EventStream<T>` | `T`'s responses plus `Set-Cookie`, the header's name, `Content-Disposition` and `Cache-Control` as response headers |

`Status<C, T>` is the way to answer with another success status while keeping the body documented:

```rust
pub async fn upload_avatar(
    State(state): State<AppState>,
    Params(path): Params<UserPath>,
    Upload(form): Upload<NewAvatar>,
) -> Result<Status<201, Json<AvatarResponse>>, FindUserError> {
```

`C` must be between 100 and 999, or the code does not build. A tuple that starts with a `StatusCode` can answer with any status at run time, so the document says `default`, which the [test client](/guide/testing) accepts for every status.

### Response parts

A tuple puts parts before the body, one to sixteen of them: `HeaderMap`, header arrays, `AppendHeaders`, `Option<P>`, `()`, `Extensions`, `Extension<T>` and a nested tuple of parts, and with the `extra` feature `TypedHeader` and the cookie jars. A part whose header name is known (`TypedHeader`, a cookie jar) is documented as a response header, and `Option<P>` makes it optional. [`examples/responses.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/responses.rs) serves the response forms on this page, [`event_stream.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/event_stream.rs) serves `EventStream` and axum's own `Sse`, [`errors.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/errors.rs) every error type of the table below, and [`inputs.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/inputs.rs) the axum and axum-extra extractors of the Extractors table. Run the three from the repository root and open the address in the comment:

```sh
cargo run -p axum-autodoc --example responses --features extra            # http://127.0.0.1:3006/openapi
cargo run -p axum-autodoc --example errors                                # http://127.0.0.1:3007/openapi
cargo run -p axum-autodoc --example inputs --features extra,multipart     # http://127.0.0.1:3008/openapi
```

The handlers:

```rust
async fn optional_header() -> (Option<TypedHeader<CacheControl>>, Json<User>) {
    (
        Some(TypedHeader(CacheControl::new().with_no_cache())),
        Json(ann()),
    )
}

async fn many_parts() -> (
    (),
    Extensions,
    Extension<RequestId>,
    (HeaderMap, [(HeaderName, &'static str); 1]),
    Json<User>,
) {
    (
        (),
        Extensions::new(),
        Extension(RequestId),
        (
            HeaderMap::new(),
            [(HeaderName::from_static("x-region"), "eu")],
        ),
        Json(ann()),
    )
}

async fn append_headers() -> (AppendHeaders<[(HeaderName, &'static str); 2]>, Json<User>) {
    (
        AppendHeaders([(SET_COOKIE, "a=1"), (SET_COOKIE, "b=2")]),
        Json(ann()),
    )
}
```

A lead of `StatusCode`, `Parts` or `Response<()>` leaves the status to run time, so the body is documented under `default`. `(T,)` is `T`, and axum's own `NoContent` is a `204`:

```rust
async fn parts_lead() -> (Parts, Extension<RequestId>, Json<User>) {
    let mut parts = HttpResponse::new(()).into_parts().0;
    parts.status = StatusCode::ACCEPTED;
    (parts, Extension(RequestId), Json(ann()))
}

async fn one_element() -> (Json<User>,) {
    (Json(ann()),)
}

async fn axum_no_content() -> NoContent {
    NoContent
}
```

`Extensions` and `Extension<T>` alone, like a header map alone, document an empty `200`.

### Other media types

`JavaScript<T>`, `Css<T>` and `Wasm<T>` (feature `extra`) document what `T` documents with their own content type, and `bytes::buf::Chain` is a binary body like `Bytes`:

```rust
async fn script() -> JavaScript<&'static str> {
    JavaScript("console.log('ready');")
}

async fn style() -> Css<&'static str> {
    Css("body { margin: 0 }")
}

async fn module() -> Wasm<&'static [u8]> {
    Wasm(b"\0asm\x01\0\0\0")
}

async fn chained() -> Chain<Bytes, Bytes> {
    Bytes::from_static(b"head").chain(Bytes::from_static(b"tail"))
}
```

### Responses you build by hand

`Response<B>` for any body type and a `Parts` returned alone document nothing, so name the statuses with `#[api(response(..))]`:

```rust
#[api(
    response(200, "The service banner")
)]
async fn banner_body() -> HttpResponse<Full<Bytes>> {
    HttpResponse::new(Full::new(Bytes::from_static(b"user-api")))
}

#[api(
    response(202, "Accepted for processing")
)]
async fn accepted() -> Parts {
    let mut parts = HttpResponse::new(()).into_parts().0;
    parts.status = StatusCode::ACCEPTED;
    parts
}
```

### Results with a plain error

A `Result<T, E>` whose `E` is `StatusCode`, `(StatusCode, String)`, `Infallible`, `Response` or `Redirect` documents `T` and the statuses of `E`:

```rust
async fn text_error() -> Result<Json<User>, (StatusCode, String)> {
    Err((StatusCode::BAD_REQUEST, "no such user".to_string()))
}

async fn redirect_error() -> Result<Json<User>, Redirect> {
    Err(Redirect::to("/login"))
}
```

::: tip Returning `impl IntoResponse`
An opaque `impl IntoResponse` hides what the handler returns, so the route says it with `#[api(response(.., body = ..))]`. The macro wraps the return type in `Documented`, and the handler body stays as it is. Without a `body` the route does not compile, and the error names the fix; this holds for methods inside `#[api_impl]` too. [Route details](/guide/route-details#impl-intoresponse) has the whole example.

Return `Response` when you build the response by hand, which documents nothing, and add the statuses with `#[api(response(..))]`:

```rust
#[api(response(200, "The service banner"))]
async fn banner() -> Response {
    (StatusCode::OK, "user-api").into_response()
}
```
:::

A typed error lists its statuses once, and every handler that returns it gets them. On an enum, derive it: each variant is one status, its `///` line the description, and `body` the JSON every variant shares ([Error responses](/guide/error-responses) has the whole example):

```rust
#[derive(DocError)]
#[doc_error(body = ErrorResponse)]
#[allow(dead_code)]
pub(crate) enum ProfileError {
    /// Missing or expired access token
    #[doc_error(status = 401)]
    Unauthorized,
    /// Profile not found
    #[doc_error(status = 404)]
    NotFound,
}
```

For a type the derive does not fit, implement the trait by hand:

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

## axum and axum-extra coverage

Every row compiles as a handler argument or return type and documents what it says. axum 0.8 types need no feature unless noted; axum-extra 0.12 types need the `extra` feature (see [Compatibility](/guide/compatibility)).

### Extractors

| Type                                   | In the document                                              |
| -------------------------------------- | ------------------------------------------------------------ |
| `Json<T>`, `Form<T>`                   | request body and the `400`, `413`, `415`, `422` rejections (`Form<T>` is read as the query on GET and HEAD and as the body on every other method, OPTIONS, TRACE and CONNECT included) |
| `Path<T>`, `Query<T>`                  | path and query parameters, plus `400`                        |
| `String`, `Bytes`                      | a `text/plain` or `application/octet-stream` body, plus `400`/`413` or `413` |
| `Body`                                 | an `application/octet-stream` body, no rejection             |
| `RawForm`                              | an untyped `application/x-www-form-urlencoded` object body plus `400`, `413` and `415` on every method but `GET`; nothing on `GET` |
| `RawPathParams`                        | every `{name}` of the route as a string path parameter, plus `400` |
| `Multipart`                            | a `multipart/form-data` object body (feature `multipart`)    |
| `WebSocketUpgrade`                     | a `101` response (feature `ws`)                              |
| `State`, `Extension`, `ConnectInfo`, `HeaderMap`, `Method`, `Uri`, `OriginalUri`, `MatchedPath`, `NestedPath`, `RawQuery`, `Request`, `Parts`, `Version` | nothing, they read the request but add no parameter |
| `Option<T>`                            | `T`, with its body and parameters optional                   |
| `Result<T, T::Rejection>`              | `T`'s body and parameters without its `4xx` rejections, since the handler sees the rejection and decides what to answer |
| `axum_extra::TypedHeader<H>`           | a required `header` parameter named `H::name()` with a string schema (an integer with `minimum: 0` for `Content-Length`, `Age`, `Access-Control-Max-Age` and `Max-Forwards`), plus `400`; `Option<TypedHeader<H>>` makes it optional |
| `CookieJar`, `SignedCookieJar<K>`, `PrivateCookieJar<K>` | nothing, the cookie names are not known |
| `axum_extra::extract::Host`            | `400` as plain text; deprecated in axum-extra 0.12, which says it will be removed, and still documented here |
| `axum_extra::extract::{Query<T>, OptionalQuery<T>, Form<T>}` | like axum's, and arrays are read; `OptionalQuery` makes the parameters optional |
| `axum_extra::extract::WithRejection<E, R>` | `E`'s input, with `E`'s own rejection responses replaced by one `default` response with no body, since `R` is yours |
| `JsonLines<S>` as an input             | a required `application/jsonl` body with `S`'s schema as the item schema: `itemSchema` under 3.2 (no `schema`), a string `schema` plus `x-autodoc-item-schema` under 3.1 and 3.0 |
| `Either` to `Either8` as an input      | every side's parameters and body, all optional (path parameters stay required); each side's security is an alternative, with the schemes the operation requires added to it (a side that needs none adds the anonymous `{}` only when nothing is required); the last side keeps its rejections |

The inputs the table lists are used like any other handler argument:

```rust
async fn raw_path(params: RawPathParams) -> String {
    params
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(",")
}

async fn optional_query(OptionalQuery(filter): OptionalQuery<Filter>) -> String {
    format!("{}", filter.is_some())
}

async fn extra_form(extra::Form(filter): extra::Form<Filter>) -> String {
    format!("{} tags", filter.tags.len())
}
```

```rust
async fn optional_body(body: Option<Json<NewUser>>) -> String {
    body.map_or_else(|| "none".to_string(), |Json(user)| user.name)
}

async fn seen_rejection(id: Result<Path<u32>, PathRejection>) -> String {
    id.map_or_else(|rejection| rejection.to_string(), |Path(id)| id.to_string())
}

async fn either_input(input: Either<extra::Query<Filter>, extra::Query<Login>>) -> String {
    match input {
        Either::E1(extra::Query(filter)) => format!("{} tags", filter.tags.len()),
        Either::E2(extra::Query(login)) => login.email,
    }
}
```

A rejection of your own goes through `WithRejection`, and the request itself is read without adding a parameter:

```rust
async fn own_rejection(WithRejection(Json(user), _): WithRejection<Json<NewUser>, ApiRejection>) -> String {
    user.name
}

async fn peer(ConnectInfo(address): ConnectInfo<SocketAddr>) -> String {
    address.to_string()
}

async fn matched(path: MatchedPath, original: OriginalUri) -> String {
    format!("{} for {}", path.as_str(), original.0)
}
```

### Responses

| Type                                   | In the document                                              |
| -------------------------------------- | ------------------------------------------------------------ |
| `Json<T>`, `Html<T>`, `String`, `&'static str`, `Cow<'static, str>`, `Box<str>` | `200` as `application/json`, `text/html` or `text/plain` |
| `Bytes`, `BytesMut`, `Vec<u8>`, `Box<[u8]>`, `Cow<'static, [u8]>`, `&'static [u8]`, `[u8; N]`, `Body` | `200` as `application/octet-stream`, a binary string (a `Blob` in the TypeScript client) |
| `HeaderMap`, `[(K, V); N]`, `AppendHeaders<I>`, `Extension<T>` alone | an empty `200`                              |
| `(Extension<T>, U)`, parts followed by `U`, with an optional leading `StatusCode` | as `U`, or `U` under `default` with a leading `StatusCode`; one to sixteen parts, each of `HeaderMap`, arrays, `AppendHeaders`, `Option<P>` (its headers become optional), `()`, `Extensions`, `Extension<T>` and a nested tuple of parts, plus `TypedHeader` and the cookie jars with `extra`. The four lead forms are the one above (none or a `StatusCode`) and the two rows below |
| `(Parts, P1.., U)`                     | `http::response::Parts` as the lead, one to sixteen parts: like a leading `StatusCode`, the body of `U` moves to `default`, since the status is not known from the type |
| `(Response<()>, P1.., U)`              | `Response<()>` as the lead, one to sixteen parts: documented like `(Parts, P1.., U)` |
| `Extensions`                           | an empty `200`, as `Extension<T>` alone                      |
| `Chain<T, U>`                          | `200` as `application/octet-stream`, a binary string, as `Bytes` (`bytes::buf::Chain`) |
| `(T,)`                                 | as `T`, the one-element tuple axum answers as `T`            |
| `Result<T, E>` where `E` is `StatusCode`, `(StatusCode, String)`, `(StatusCode, &'static str)`, `(StatusCode, Json<U>)`, `Infallible`, `Response` or `Redirect` | `T`'s responses, plus for `E` respectively: `default` with no body, `default` as `text/plain`, `default` as `text/plain`, `default` with `U`'s JSON, nothing, `default` with no body, `303`, `307` and `308` |
| `JsonLines<S>` as a response           | `200` as `application/jsonl` with the stream's `Ok` item schema, written like the input above (`application/x-ndjson` and `application/json-seq` too, with any media type parameters) |
| `ErasedJson`                           | `200` as `application/json` with an open schema, plus a `500` as plain text |
| `Attachment<T>`                        | as `T`                                                       |
| `Either` to `Either8` as a response    | every side's responses; the media types of a shared status become a `oneOf`, and the response headers of a shared status are merged (a header is required only when every side requires it), and the description of a shared status is the last side's non-empty one |
| `axum::response::NoContent`            | `204` with no content and no `content-type`                  |
| `JavaScript<T>`                        | what `T` documents with every content type replaced by `application/javascript`, a string body (feature `extra`) |
| `Css<T>`                               | what `T` documents with every content type replaced by `text/css`, a string body (feature `extra`) |
| `Wasm<T>`                              | what `T` documents with every content type replaced by `application/wasm`, a binary string body (feature `extra`) |
| `Response<B>`                          | nothing, for every body type axum accepts, as `Response` does: the status, headers and body are not known from the type |
| `Parts` returned alone                 | nothing, the same: add the statuses with `#[api(response(..))]` or `Documented` |

The older axum-extra types (feature `extra`) and axum's `Html`, `Form` and `Redirect` are used like any other response:

```rust
async fn either() -> Either<Json<User>, Html<String>> {
    Either::E1(Json(ann()))
}

async fn lines()
-> JsonLines<futures_util::stream::Iter<std::vec::IntoIter<Result<User, Infallible>>>, AsResponse> {
    JsonLines::new(futures_util::stream::iter(vec![Ok(ann())]))
}

async fn erased() -> ErasedJson {
    ErasedJson::new(ann())
}

async fn download() -> Attachment<String> {
    Attachment::new("id,name\n1,Ann\n".to_string())
        .filename("users.csv")
        .content_type("text/csv")
}
```

```rust
async fn cookie(jar: CookieJar) -> (CookieJar, Json<User>) {
    (jar.add(Cookie::new("session", "abc")), Json(ann()))
}

async fn cache_control() -> (TypedHeader<CacheControl>, Json<User>) {
    (
        TypedHeader(CacheControl::new().with_no_store()),
        Json(ann()),
    )
}

async fn page() -> Html<&'static str> {
    Html("<h1>Users</h1>")
}

async fn form() -> Form<User> {
    Form(ann())
}

async fn moved() -> Redirect {
    Redirect::permanent("/users/1")
}
```

#### More response forms

These forms compile and document as the list says; the table above holds the types the parity and wire tests cover one by one.

- `&'static [u8; N]` is a binary `200` like `[u8; N]`.
- `()` is an empty `200`, described as "OK".
- `Infallible` documents no response, since a handler returning it never answers; as the `E` of a `Result` it adds nothing.
- `(StatusCode, T)` for any `T: DocOutput` puts `T`'s responses under `default`, since the status is only known at run time; as the `E` of a `Result`, `T` goes under `default` plus an empty `default`.
- `TypedHeader<H>` alone (feature `extra`) is an empty `200` with the header named `H::name()` (in lower case) as a required response header.
- `CookieJar`, `SignedCookieJar<K>` and `PrivateCookieJar<K>` alone (feature `extra`) are an empty `200` with `Set-Cookie` as a response header.

### Errors

The `E` of a `Result<T, E>` documents the statuses it can produce next to the success response of `T`. Besides the `E` types in the table above, derived and hand-written `DocError` types ([Error responses](/guide/error-responses)), these are covered. Rejections answer a `text/plain` string body.

| Type                                   | In the document                                              |
| -------------------------------------- | ------------------------------------------------------------ |
| `ErrorResponse`                        | an empty `default`, as `Response` is as an error; also `axum::response::Result<T>` |
| `Result<T, String>`                    | a `200` as `text/plain`, since axum sends a string error with status 200 |
| `Result<T, &'static str>`              | a `200` as `text/plain`, the same                            |
| `Result<T, Box<str>>`                  | a `200` as `text/plain`, the same                            |
| `Result<T, Cow<'static, str>>`         | a `200` as `text/plain`, the same                            |
| `Result<T, Json<E>>`                   | a `200` as `application/json` with `E`'s schema, the same: axum sends the status 200 ([the `200` trap](/guide/error-responses#text-and-json-errors-are-sent-with-status-200)) |
| `JsonRejection`                        | `422`, `400`, `415` and `413`                                |
| `FormRejection`                        | `415`, `400`, `422` and `413`                                |
| `RawFormRejection`                     | `415`, `413` and `400`                                       |
| `QueryRejection`                       | `400`                                                        |
| `PathRejection`                        | `400` and `500`                                              |
| `RawPathParamsRejection`               | `400` and `500`                                              |
| `BytesRejection`                       | `413` and `400`                                              |
| `StringRejection`                      | `413` and `400`                                              |
| `ExtensionRejection`                   | `500`                                                        |
| `MatchedPathRejection`                 | `500`                                                        |
| `NestedPathRejection`                  | `500`                                                        |
| `MultipartRejection`                   | `400` (feature `multipart`)                                  |
| `MultipartError`                       | `400`, `413` and `500` (feature `multipart`)                 |
| `axum_extra::typed_header::TypedHeaderRejection` | `400` (feature `extra`)                            |
| `axum_extra::extract::QueryRejection`  | `400` (feature `extra`)                                      |
| `axum_extra::extract::OptionalQueryRejection` | `400` (feature `extra`)                               |
| `axum_extra::extract::FormRejection`   | `415`, `413`, `400` and `422` (feature `extra`)              |

`axum::response::Result<T>` and a rejection as the error, and the same rejection taken as a `Result` input, which keeps `T`'s body and drops the `4xx` the extractor would add. [`examples/errors.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/errors.rs) has every error form:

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

### axum-extra types the crate does not document

These axum-extra 0.12 types have no `DocInput` or `DocOutput` of their own, so a handler that takes or returns one does not compile and the error points at [Troubleshooting](/guide/troubleshooting). Each needs an axum-extra feature that `extra` does not turn on, since every extra feature adds compile time for everyone who uses `extra`. Add the feature to your own `axum-extra` dependency to use the type, and document it with the workaround, which keeps the route compiling:

| Type | axum-extra feature | Workaround |
| ---- | ------------------ | ---------- |
| `Cached<T>` | `cached` | Take `T` itself, which runs its extractor on each use. To keep the caching, wrap `Cached<T>` in a type of your own that implements `FromRequestParts` by calling it and `DocInput` by calling `T::describe(cx)`. |
| `JsonDeserializer<T>` | `json-deserializer` | Take `axum::Json<T>` when `T` owns its data. Otherwise wrap it in a type of your own whose `DocInput` calls `<axum::Json<U> as DocInput>::describe(cx)`, where `U: JsonSchema` is an owned type with the same fields. |
| `InternalServerError<E>` | `error-response` | Wrap it in a type of your own that implements `IntoResponse` by delegating and `DocError` with `responses()` returning `vec![(500, "..")]`, then return `Result<T, YourType>`. Returning `(StatusCode::INTERNAL_SERVER_ERROR, body)` compiles, but the document lists that response as `default`, not `500`. |
| `Scheme` | `scheme` | Deprecated in axum-extra 0.12. Take `Parts` (which documents nothing) and read `parts.uri.scheme_str()`, or the `Forwarded` and `X-Forwarded-Proto` headers it resolves from. |
| axum-extra's `Multipart` | `multipart` | Take axum's own `Multipart`, documented as a `multipart/form-data` object body (feature `multipart`), or `Upload<T>` for typed fields. |
| `MultipartForm` (a response) | `multipart` | Return `Documented<MultipartForm, D>` (`axum_extra::response::multiple::MultipartForm`), where `D` is a type of your own that implements `DocOutput` with `cx.raw_response(200, "multipart/form-data", schema)`. The form is sent as `multipart/form-data` with a boundary. |
| `FileStream<S>` | `file-stream` | Return `axum::body::Body`, `([(CONTENT_TYPE, ..)], Body)` or `Attachment<Body>`, all binary responses; set the `Content-Type` yourself, since `Body` sets none. |
| `Protobuf<T>` | `protobuf` | Return `([(CONTENT_TYPE, "application/x-protobuf")], Bytes)`, which the document describes as `application/octet-stream`; for the exact media type, a type of your own with `DocOutput` calling `cx.raw_response(200, "application/x-protobuf", schema)`. |

`DocInput`, `DocOutput` and `DocError` are the crate's traits, so you can implement them for a type of your own, as [Custom extractors](/guide/custom-extractors) shows; the orphan rule only stops you from implementing them for the axum-extra types themselves. A wrapper in your own crate is the way round it. `raw_response` and `raw_body` take an `openapi::Json` schema, which the build with the documentation switched off does not have ([Compile-time switch](/guide/compile-time-switch)).

### What the document does not see

These are written by the type at run time, so the document and the wire can differ:

- `axum::body::Body` as a response sets no `content-type`, though it is documented as `application/octet-stream`. Set the header in the handler, with a `([(CONTENT_TYPE, "application/octet-stream")], body)` tuple.
- `axum_extra::response::JsonLines` sets no `Content-Type` either, though it is documented as `application/jsonl`. Set it in the handler the same way.
- `Attachment`'s `content_type()` is chosen at run time and the document does not see it, so it shows `T`'s media type.
- `ErasedJson` documents a `500` because it answers one when serialization fails.
- `Host` documents `400`, the status its rejection answers.
- `WithRejection<E, R>` documents `E`'s input and a `default` response with no body for the rejection, since `R` is yours.
- `HeaderMap`, `[(K, V); N]` and `AppendHeaders` document no response header, since their names are known at run time only. Declare them with `header(..)` or `Detail::response_header`.
- The header of a response part (`TypedHeader`, a cookie jar) is documented on every status below `400` that the tuple documents.
- `Response<B>` and `Parts` returned alone document nothing, and a leading `Parts` or `Response<()>` moves the body to `default`, like a leading `StatusCode`.
- A string or `Json<E>` error is sent with status 200 by axum, and that is what the document says. Use `(StatusCode, Json<E>)` or a derived `DocError` for a real error status.
- A `Response` or `ErrorResponse` error documents `default` with no content, though axum sends a body whose status and content are not known from the type. Use `(StatusCode, Json<E>)`, a derived `DocError` or `#[api(response(..))]` to document it.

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
