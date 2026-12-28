---
title: "axum-autodoc examples: run commands, ports and what each one shows"
description: "An index of the twenty runnable axum-autodoc examples: the command, the features and the port of each, and the part of the guide it shows working."
---

# Examples

Every example is a program in [`axum-autodoc/examples`](https://github.com/HamCache/axum-autodoc/tree/main/axum-autodoc/examples) that the guide's snippets are checked against, so what the pages show is code that builds. Run them from the repository root; the docs page of a served example is at `/openapi` on its port (`/api/openapi` for `mounted`).

```sh
git clone https://github.com/HamCache/axum-autodoc
cd axum-autodoc
cargo run -p axum-autodoc --example hello
```

## The index

| Example        | Run                                                                              | Port  | Shows                                                                |
| -------------- | -------------------------------------------------------------------------------- | ----- | -------------------------------------------------------------------- |
| `hello`        | `cargo run -p axum-autodoc --example hello`                                      | 3000  | two plain handlers and no annotation: the smallest program |
| `readme`       | `API_KEY=dev cargo run -p axum-autodoc --example readme --features garde,jwt`    | 3001  | validated bodies, `Auth`, an API key extractor, groups and guards, `#[api]`, custom docs page, `map_docs`, exports |
| `event_stream` | `cargo run -p axum-autodoc --example event_stream --features sse`                | 3002  | `EventStream<T>` and axum's own `Sse`, documented from one stream of events |
| `websocket`    | `cargo run -p axum-autodoc --example websocket --features ws`                    | 3003  | a typed chat socket with `Socket<In, Out>`                           |
| `upload`       | `cargo run -p axum-autodoc --example upload --features multipart`                | 3004  | a multipart upload with `Upload<T>` and `File`, validated            |
| `typed_paths`  | `cargo run -p axum-autodoc --example typed_paths --features extra`               | 3005  | axum-extra `TypedPath` routes with their fields as path parameters   |
| `responses`    | `cargo run -p axum-autodoc --example responses --features extra`                 | 3006  | every response form: tuples of parts, bodies, headers, your own `DocOutput` |
| `errors`       | `cargo run -p axum-autodoc --example errors`                                     | 3007  | every error type in a `Result`, axum's rejections and your own `DocError` |
| `inputs`       | `cargo run -p axum-autodoc --example inputs --features extra,multipart`          | 3008  | axum's and axum-extra's extractors, raw bodies, `Either` and your own rejection |
| `mounted`      | `cargo run -p axum-autodoc --example mounted`                                    | 3009  | an API nested under `/api` in a plain axum router; its docs page is at `/api/openapi` |
| `users`        | `cargo run -p axum-autodoc --example users --all-features`                       | 3000  | a whole service in a hexagonal layout: domain, use cases, an in-memory repository, JWT, an upload, a stream, a socket, cookies and headers |
| `webhooks`     | `cargo run -p axum-autodoc --example webhooks`                                   | 3000  | two webhooks with a signature and the answers they expect, next to a route; `PORT` and `OPENAPI_VERSION` set the port and the version |
| `multiple_documents` | `STAFF_PASSWORD=dev cargo run -p axum-autodoc --example multiple_documents --features extra` | 3011  | a public document and an internal one behind a login, each with its own page and client |
| `api_key`      | `cargo run -p axum-autodoc --example api_key --features test-client`                | none  | API keys in a header: one key from the configuration, one key per customer and an optional key, each called with a right, a wrong and no key |
| `jwks`         | `JWT_KEYS=axum-autodoc/tests/keys cargo run -p axum-autodoc --example jwks --features jwt,test-client` | none  | a service that takes its keys from an identity provider's JWKS and follows a key rotation without a restart; it prints the keys before and after and exits |
| `jwt_keys`     | `JWT_PRIVATE_KEY=axum-autodoc/tests/keys/rsa-test-private.pem JWT_PUBLIC_KEY=axum-autodoc/tests/keys/rsa-test-public.pem cargo run -p axum-autodoc --example jwt_keys --features jwt,test-client` | none | an RSA issuer and a verifier-only service: it signs a token, verifies it through the test client and exits |
| `check_bodies` | `cargo run -p axum-autodoc --example check_bodies --features check-bodies`           | none  | the test client finding a JSON body that does not match its schema: it prints the message and exits |
| `validator`    | `cargo run -p axum-autodoc --example validator --features validator,test-client`    | none  | request types that derive `Validate` from the `validator` crate: it prints the `400` answer to a body that breaks four rules |
| `api_surface`  | `cargo run -p axum-autodoc --example api_surface --all-features`                 | none  | every public builder and macro and the extractors except `ApiKey` and those of `with_validator`, checked in the enabled and the disabled build, then it exits |
| `upgrading`    | `cargo run -p axum-autodoc --example upgrading`                                  | none  | the code to write in place of each item 0.4 removes, checked, then it exits |

`readme`, `event_stream`, `websocket`, `upload`, `typed_paths`, `responses`, `errors`, `inputs` and `mounted` build their router in a function, `fn app() -> Result<Router, Box<dyn Error>>`, that calls `try_finish(..)?`, and `main` binds the port above to it. Every served example but one binds `127.0.0.1`, so only your own machine reaches it; `users` binds `0.0.0.0`, which is every network interface of the machine.

## Which one to open

- **Your first program.** `hello`, then the [quick start](/guide/getting-started) with `readme`.
- **A real service.** `users`, with its [architecture](/guide/architecture): the handlers live in `adapters/http`, the use cases in `application` and the types in `domain`. It reads four environment variables: `PORT` (the port, default 3000), `JWT_SECRET` (the HMAC secret, default `change-me`: change it), `OPENAPI_VERSION` (the OpenAPI version of the document, default 3.2.0) and `EXPORT_TS` (where the TypeScript client is written, default `web/api.ts`).
- **A single topic.** The example that covers each topic: [uploads](/guide/uploads) (`upload`), [event streams](/guide/event-streams) (`event_stream`), [WebSockets](/guide/websockets) (`websocket`), [webhooks](/guide/webhooks) (`webhooks`), [validation with `validator`](/guide/validation#with-the-validator-crate) (`validator`), [authentication](/guide/auth) (`jwt_keys`, `jwks` for an identity provider, `api_key` for API keys), [checking response bodies](/guide/testing#check-the-bodies-too) (`check_bodies`), [route details](/guide/route-details) and [composing routers](/guide/composition) (`readme` and `typed_paths`), [error responses](/guide/error-responses) (`errors`), [serving under a prefix](/guide/documentation-page#under-a-prefix) (`mounted`), [upgrading from 0.3](/guide/upgrading-from-0-3) (`upgrading`) and [your own extractors](/guide/custom-extractors) (`responses` and `inputs`).
- **A type you are unsure about.** `api_surface`, `responses`, `errors` and `inputs` list what the crate documents; the [coverage tables](/guide/inference#axum-and-axum-extra-coverage) say what each becomes.

## What a run looks like

For a served example, the program starts, binds its port and prints the address. Open the docs page, then the document at `/openapi/json` and the client at `/client.ts` (for `mounted`, `/api/openapi/json` and `/api/client.ts`):

```sh
cargo run -p axum-autodoc --example hello
curl http://127.0.0.1:3000/openapi/json
curl http://127.0.0.1:3000/client.ts
```

`readme` needs `API_KEY`, the key its API key extractor expects in the `x-api-key` header, and stops with a message when it is not set. `users` writes its client to `web/api.ts` when it starts, in a debug build, since the exports run in debug builds only ([Production](/guide/production#export-in-ci)).

## Tests that use them

`cargo test -p axum-autodoc --all-features` also builds every example and checks each served example's document against the fixtures in `axum-autodoc/tests/fixtures`, key order included, so an example's document cannot change without a test saying so. [Testing](/guide/testing) shows the in-memory test client your own tests can use.
