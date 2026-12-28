---
title: "The 400 and 401 error body of axum-autodoc extractors"
description: "The JSON body that Body, Query, Params, Headers, Cookies, Upload and Auth answer a failed request with: its kinds, statuses and issues, and how to document it for your own extractor."
---

# Error format

The extractors that check a request answer a failure with one JSON body, the same for all of them. It has an `error` field, the kind, that tells a program what went wrong, and a list of `issues` that tell a person where. The body is published in the document as `RequestRejection`, so a client sees its shape.

## Who answers with it

| Extractor                                   | Fails with                                         |
| ------------------------------------------- | -------------------------------------------------- |
| `Body<T>`                                   | `400` `malformed` or `validation`, `413`, `415`    |
| `Upload<T>`                                 | the same as `Body<T>`                              |
| `Query<T>`, `Params<T>`, `Headers<T>`, `Cookies<T>` | `400` `malformed` or `validation`          |
| `Auth<C>`, `ApiKey<T>`                      | `401` `unauthorized`                               |

axum's own extractors (`Json`, `Form`, `Path`, `Query`, `String`, `Bytes`) answer with axum's plain-text `400`, `413`, `415` or `422`, which the document records as `text/plain` responses. [Error responses](/guide/error-responses) covers your own errors.

## The body

```json
{
  "error": "validation",
  "issues": [{ "path": "email", "message": "not a valid email: value is missing `@`" }]
}
```

| Field              | Type             | Meaning                                                              |
| ------------------ | ---------------- | -------------------------------------------------------------------- |
| `error`            | string           | the kind, one of the values below; decides the status                |
| `issues`           | array            | the failures found, one entry each                                   |
| `issues[].path`    | string           | where the failure is, such as `address.city` or `addresses[0].city`; empty when the whole request failed |
| `issues[].message` | string           | what failed, in words                                                |

A client can switch on `error` and show the `issues`; a `message` is text for a person, not for a program. `RejectionKind`, `RequestRejection` and `RequestIssue` are `#[non_exhaustive]` in Rust, so a `match` on a kind needs a `_ =>` arm.

## The kinds

| `error`                  | Status | When                                                              |
| ------------------------ | :----: | ----------------------------------------------------------------- |
| `validation`             | `400`  | the value parsed, and a garde or validator rule failed; one issue for each rule that did |
| `malformed`              | `400`  | a part of the request could not be read: bad JSON, a missing field, a non-number in a number, a header that is not text |
| `unsupported_media_type` | `415`  | the body's `Content-Type` is not the one the extractor reads        |
| `payload_too_large`      | `413`  | the body is over the size limit                                     |
| `unauthorized`           | `401`  | `Auth` found no usable token or the token did not check out, or `ApiKey` found no key or a wrong one        |

`validation` is the only kind with more than one issue.

## Examples

A failed rule, `400`:

```json
{ "error": "validation", "issues": [{ "path": "email", "message": "not a valid email: value is missing `@`" }] }
```

A request part that cannot be read, `400`. The message is the parser's text; this one is the crate's own doc test:

```json
{ "error": "malformed", "issues": [{ "path": "", "message": "expected a number" }] }
```

A body sent without `Content-Type: application/json`, `415`:

```json
{ "error": "unsupported_media_type", "issues": [{ "path": "", "message": "unsupported media type, expected application/json" }] }
```

An `Auth<C>` route with no bearer token, `401`, with the header `WWW-Authenticate: Bearer`:

```json
{ "error": "unauthorized", "issues": [{ "path": "", "message": "missing credentials" }] }
```

The same route with a token that fails, `401` with the same header:

```json
{ "error": "unauthorized", "issues": [{ "path": "", "message": "invalid token" }] }
```

## What a 401 says, and what it does not

A missing token and an invalid one are told apart: `missing credentials` and `invalid token`. Every invalid token gets the **same** body, whatever was wrong with it (a bad signature, an expired `exp`, a wrong audience or issuer, a missing claim, a token whose `nbf` is in the future), so a response never tells a caller why a token was refused. The reason stays on the server ([Authentication](/guide/auth)).

## Document it for your own extractor

An extractor of your own that answers a failure with this body documents it in its `describe`, with `RequestRejection::document(cx, status)`. The rejection it returns is any `IntoResponse`; axum-autodoc's own error types (`MalformedRequest`, `PayloadTooLarge`, `UnsupportedMediaType`, `ValidationError`, and the enums `BodyRejection` and `InputRejection` of `axum_autodoc::error`) all answer in this format, so a rejection built from them matches the document:

<!-- unchecked -->
```rust
impl DocInput for Page {
    fn describe(cx: &mut DocContext<'_>) {
        RequestRejection::document(cx, 400);
    }
}
```

`Page` is the extractor of the `RequestRejection::document` doc test on docs.rs, which answers a `MalformedRequest` as a `Response`. `BodyRejection` is the rejection of `Body<T>` and `Upload<T>`, and `InputRejection` of `Query<T>`, `Params<T>`, `Headers<T>` and `Cookies<T>`: each variant answers as its kind. For an extractor of yours, set `type Rejection = BodyRejection` and a `?` converts a `MalformedRequest`, a `PayloadTooLarge`, an `UnsupportedMediaType` or a `ValidationError` into it.

Your own `DocInput` for such an extractor is the place to say which statuses it can answer. [Custom extractors](/guide/custom-extractors) shows the others.

## In the document

The shape is one schema, `RequestRejection`, with the kinds as an enum, and each documented `400`, `413`, `415` and `401` of these extractors refers to it, so the body is the same schema on every route.
