---
title: "Generate a typed TypeScript client from an axum API"
description: "axum-autodoc serves a typed TypeScript client at /client.ts in the style of Elysia Eden Treaty, with no code generator or build step."
---

# TypeScript client

With the `ts` feature (on by default), axum-autodoc renders a TypeScript client from the same document, in the style of Elysia's Eden Treaty: paths are properties, path parameters are calls and every response is typed. No code generator to install, no build step: it is served by your API.

## Get the client

The client is served at `/client.ts` by default. Move it with `.client_path(Some("/sdk.ts"))` or turn it off with `.client_path(None)`. This sets the default path out loud:

```rust
OpenApi::new()
    .client_path(Some("/client.ts"))
```

`typescript_client(&document)` renders the same client from a document you already hold, for a test or a build script:

```rust
let document = router().document();
let client = axum_autodoc::typescript_client(&document);
```

To keep a copy in your frontend, export it:

```rust
fn openapi() -> OpenApi {
    OpenApi::new()
        .export_ts("web/api.ts")
}
```

`export_ts` writes the file in debug builds only, every time the router is finished. `.export_in_release(true)` lets it run in release builds too, which is how CI exports the client from an optimized build ([Production](/guide/production)); it applies to `export_spec` as well. `finish` prints an export error and keeps serving; `try_finish` returns it as `FinishError::Export`.

::: warning Without the `ts` feature
A build with `default-features = false` has no client: `/client.ts` answers `404`, `typescript_client` does not exist and `export_ts(..)` fails when the router is finished in a debug build or with `.export_in_release(true)`, with "no client renderer is configured" (`try_finish` returns it, `finish` prints it); a release build without `export_in_release` skips the export silently. Turn `ts` back on to get any of them.
:::

## Use it

<!-- client: users -->
```ts
import { createClient } from "./api";

const api = createClient("http://localhost:3000", {
  headers: () => ({ authorization: `Bearer ${token}` }),
});

const users = await api.users.get();
const created = await api.users.post({ name: "Ann", email: "ann@example.com" });
const user = await api.users({ id: "6f1c7a42-3b5d-4e8a-9c21-0d4f5a6b7c8d" }).get();

if (user.status === 200) user.data.name;
else if (user.status === 404) user.error.value.message;
```

Paths become properties and path parameters become calls: `/users/{id}` is `api.users({ id: "6f1c7a42-3b5d-4e8a-9c21-0d4f5a6b7c8d" })`.

## Call shape

A call takes the body first, then an options object, the way Eden Treaty does. A method without a body (GET, HEAD) takes the options alone:

<!-- client: users -->
```ts
await api.users.get({ query: { page: 2 } });
await api.users.post(signup, { headers: { "x-trace": "abc" } });
await api.users.get({ fetch: { signal: controller.signal } });
```

| Option    | Type                                                                                   |
| --------- | -------------------------------------------------------------------------------------- |
| `query`   | typed from the route's query parameters, and required when any of them is; an unknown key or a wrong type does not compile |
| `headers` | the route's documented header parameters, typed                                        |
| `fetch`   | a `RequestInit` merged last into the request, so `signal`, `credentials` and `cache` work per call |

Arrays in the query string are sent as repeated keys, which the validated `Query<T>` reads.

## Configuration

`createClient(baseUrl, config)` takes seven options, six with Eden's names and meanings and `parseDate`:

<!-- client: users -->
```ts
const api = createClient("localhost:3000", {
  headers: [{ "x-app": "web" }, (path) => ({ "x-path": path })],
  fetch: { credentials: "include" },
  fetcher: customFetch,
  onRequest: (path, init) => ({ headers: { "x-hooked": "yes" } }),
  onResponse: (response) => console.log(response.status),
  throwHttpError: true,
});
```

| Option           | Does                                                                                   |
| ---------------- | -------------------------------------------------------------------------------------- |
| `headers`        | an object, a function of the path and the request options, or an array of either       |
| `fetch`          | a default `RequestInit` for every call (this was the fetch function in 0.2; see `fetcher`) |
| `fetcher`        | the function that sends the request, `fetch` by default; replace it to test or to add a transport |
| `onRequest`      | runs before the request with the path and its `RequestInit`; return a `RequestInit` to patch it |
| `onResponse`     | runs with a clone of the response, so the body is still readable afterwards; a value it returns becomes the call's `data`, see below |
| `throwHttpError` | throws an `HttpError` (with `status`, `value` and `response`) for a non-2xx answer instead of returning it as `error` |
| `parseDate`      | `false` keeps date strings as strings, see [Dates](#dates)                             |

An `onResponse` hook that returns a value (not `undefined` or `null`) supplies the call's `data`, as in Eden Treaty: the first such hook wins and later hooks do not run, the body is not parsed or date-revived, and the call returns the value with `error: null` even on a non-ok status and without `throwHttpError`. A hook that returns nothing changes nothing, and a hook that throws propagates.

Headers combine in this order, the last one winning: `config.fetch.headers`, the call's `fetch.headers`, `config.headers` in order, then the call's `headers`. A `content-type` is set from the route's media type unless you set one.

A host without a scheme gets `http://` for `localhost` and `127.0.0.1` and `https://` for anything else, so `createClient("localhost:3000")` works. Cookies are sent with `fetch: { credentials: "include" }`.

## Every status, typed

Each call returns a discriminated union of `{ data, error, status, headers, response }` built from the statuses that route can really return. Narrow on `status`:

<!-- client: users -->
```ts
type Ok<S extends number, T> = {
  data: T;
  error: null;
  status: S;
  headers: Headers;
  response: Response;
};

type Err<S extends number, E> = {
  data: null;
  error: { status: S; value: E };
  status: S;
  headers: Headers;
  response: Response;
};
```

A `404` that the handler cannot return is not in the union, so TypeScript will tell you when a check can never match. `headers` and `response` are the answer's own, so a rate-limit header or a `Location` is one read away.

`Data<F>` and `ErrorOf<F>` name the success and error types of a call without writing the union:

<!-- client: users -->
```ts
import type { Data, ErrorOf } from "./api";

type User = Data<typeof api.users.get>;
type UserError = ErrorOf<typeof api.users.get>;
```

## Dates

A string schema with `format: date-time` or `date` is typed `Date`, and the client turns it into one along the paths the schema marks, never by guessing from a string's look. Error values are revived too. Request bodies accept `Date | string` and send `toISOString()`.

<!-- client: users -->
```ts
const user = await api.users({ id: "6f1c7a42-3b5d-4e8a-9c21-0d4f5a6b7c8d" }).get();
if (user.status === 200) user.data.created_at.getFullYear();
```

A union revives only the dates of the variant the value matches, told apart by its consts and required keys; look-alike untagged variants revive only the top-level fields dated alike in every variant, and `oneOf` beside `allOf` revives both. A variant written as a `$ref` with a tag property (schemars' internally tagged newtype) is matched by its own tag, and a `$ref` with sibling fields revives the dates of the target and of the siblings. A union of a date-time string and a plain string stays a string, because the client cannot tell which one the value is; a date beside a number still revives, and a literal variant (a `const` or `enum`) keeps its values as strings even when one parses as a date. The messages of a [WebSocket](#websockets) route revive their dates the same way.

`createClient(url, { parseDate: false })` keeps the strings, and the types read `string` instead. Enable the schemars feature for the date crate you use ([Compatibility](/guide/compatibility#schemars-type-features)).

## Bodies

Bodies are sent in the route's media type:

| Rust          | Sent as                                    |
| ------------- | ------------------------------------------ |
| `Json<T>`, `Body<T>` | JSON                                |
| `Form<T>`     | `application/x-www-form-urlencoded`        |
| `String`      | plain text                                 |
| `Bytes`       | a `Blob`, `ArrayBuffer` or string          |
| `Upload<T>`   | `FormData`, see [Uploads](#uploads)        |

## Uploads

An `Upload<T>` route takes the struct as its body, with each `File` as a `Blob`. The client builds the `FormData` and leaves the `content-type` header to `fetch`, which adds the boundary:

<!-- client: users -->
```ts
const avatar = await api.users({ id }).avatar.post({
  image: new Blob(["png bytes"], { type: "image/png" }),
  caption: "me",
});

if (avatar.status === 201) avatar.data.bytes;
```

A `Vec<File>` is an array of `Blob`, and each item is appended under the same name.

## Event streams

A route that returns `EventStream<T>` has an `AsyncIterable<T>` as its `data`. Read it with `for await`; every event is parsed from its JSON:

<!-- client: users -->
```ts
const feed = await api.users.events.get();

if (feed.status === 200) {
  for await (const event of feed.data) {
    if (event.type === "created") console.log(event.user.name);
  }
}
```

Leave the loop with `break` to close the connection. A plain axum `Sse` route yields the `data:` text of each event as a string.

## WebSockets

A route with a `Socket<In, Out>` gets a `subscribe()` call instead of a method. It opens a `WebSocket` on the same host, with `ws:` or `wss:` in place of the scheme, and returns a typed handle:

<!-- client: users -->
```ts
const chat = api.chat.subscribe();

chat
  .on("open", () => chat.send({ text: "hello" }))
  .on("message", (reply) => console.log(reply.number, reply.text))
  .on("close", () => console.log("closed"));

chat.close();
```

`send` takes `In` and the `message` listener gets `Out`, both parsed and serialized as JSON, with `Date` fields revived (strings under `parseDate: false`). A message sent before the socket is open waits and goes out on open. Query parameters go in `subscribe({ query: { room: "a" } })`. The `open`, `close` and `error` listeners get the browser's own `Event` and `CloseEvent`.

## The details

- Summaries, descriptions and `deprecated` become JSDoc.
- Documented header parameters are typed in `options.headers`.
- A path segment that is also an HTTP method name, or is named `subscribe`, gets a `$` prefix: `/items/get` becomes `api.items.$get.get()`.
- CONNECT and TRACE operations are left out of the client, because the Fetch standard forbids those methods. The document still lists them.
- A schema published with [`model`](/guide/composition#models) is exported as a type, even when no route uses it. So is the payload of a [webhook](/guide/webhooks#receive-it-in-typescript), which has no call.
- Cookie parameters are listed in the JSDoc only, since the browser manages cookies and the client cannot send them; send them with `fetch: { credentials: "include" }`.
- A route whose status is only known at run time has a `default` response, which the client types as `Ok<number, T> | Err<number, T>`, so `status` is any number and you narrow on the statuses listed beside it.
- The output passes `tsc --strict` with `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess` and `noUnusedLocals`, whatever the API, because it exports its runtime helpers. It only needs the standard `fetch`, `Headers` and `URLSearchParams`, and CI runs it under Bun.
