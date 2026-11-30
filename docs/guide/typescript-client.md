# TypeScript client

With the `ts` feature (on by default), axum-autodoc renders a TypeScript client from the same document, in the style of Elysia's Eden Treaty: paths are properties, path parameters are calls and every response is typed. No code generator to install, no build step: it is served by your API.

## Get the client

The client is always served at `/client.ts`. Move it with `.client_path(Some("/sdk.ts"))` or turn it off with `.client_path(None)`.

To keep a copy in your frontend, export it:

```rust
fn openapi() -> OpenApi {
    OpenApi::new()
        .export_ts("web/api.ts")
}
```

`export_ts` writes the file in debug builds only, every time the router is finished. `finish` prints an export error and keeps serving; `try_finish` returns it.

## Use it

```ts
import { createClient } from "./api";

const api = createClient("http://localhost:3000", {
  headers: () => ({ authorization: `Bearer ${token}` }),
});

const users = await api.users.get();
const created = await api.users.post({ name: "Ann", email: "ann@example.com" });
const user = await api.users({ id: 1 }).get();

if (user.status === 200) user.data.name;
else if (user.status === 404) user.error.value.message;
```

Paths become properties and path parameters become calls: `/users/{id}` is `api.users({ id: 1 })`. Query parameters and typed headers go in the last argument.

## Every status, typed

Each call returns a discriminated union of `{ data, error, status }` built from the statuses that route can really return. Narrow on `status`:

```ts
type Ok<S extends number, T> = { data: T; error: null; status: S; response: Response };

type Err<S extends number, E> = {
  data: null;
  error: { status: S; value: E };
  status: S;
  response: Response;
};
```

A `404` that the handler cannot return is not in the union, so TypeScript will tell you when a check can never match.

## Bodies

Bodies are sent in the route's media type:

| Rust          | Sent as                                    |
| ------------- | ------------------------------------------ |
| `Json<T>`, `Body<T>` | JSON                                |
| `Form<T>`     | `application/x-www-form-urlencoded`        |
| `String`      | plain text                                 |
| `Bytes`       | a `Blob`, `ArrayBuffer` or string          |

## The details

- Summaries, descriptions and `deprecated` become JSDoc.
- Documented header parameters are typed in `options.headers`.
- A path segment that is also an HTTP method name gets a `$` prefix: `/items/get` becomes `api.items.$get.get()`.
- Arrays in the query string are sent as repeated keys, which the validated `Query<T>` reads.
- The output passes `tsc --strict` with `exactOptionalPropertyTypes` and `noUncheckedIndexedAccess`. It only needs the standard `fetch`, `Headers` and `URLSearchParams`, and CI runs it under Bun.
