---
layout: home
title: "axum-autodoc: OpenAPI docs and a typed TypeScript client for axum"
titleTemplate: false
description: "axum-autodoc is a Rust crate that turns plain axum handlers into an OpenAPI 3.2 document, a Scalar or Swagger UI page and a typed TypeScript client, with no per-handler annotations."

hero:
  name: axum-autodoc
  text: OpenAPI, inferred.
  tagline: Write plain axum handlers. Get an OpenAPI 3.2 document, validation, auth and a typed TypeScript client, straight from their signatures.
  image:
    src: /logo.svg
    alt: axum-autodoc logo
    width: 256
    height: 256
  actions:
    - theme: brand
      text: Get started
      link: /guide/getting-started
    - theme: alt
      text: Why axum-autodoc?
      link: /guide/why
---

<div class="ad-home">

<section aria-labelledby="spec">

<SectionHead id="spec" title="Your handler is the spec">
The path parameter, the success body and every error your type can return are read from the function itself. Change the code and the docs follow.
</SectionHead>

<Split left="src/main.rs" right="GET /users/{id} in /openapi/json">
<template #left>

```rust
#[api(summary = "Find a user")]
async fn find_user(
    Path(id): Path<u32>,
) -> Result<Json<User>, FindUserError> {
    match id {
        0 => Err(FindUserError::NotFound(id)),
        id => Ok(Json(User {
            id,
            name: "Ann".to_string(),
            nickname: None,
        })),
    }
}

impl DocError for FindUserError {
    fn responses() -> Vec<(u16, &'static str)> {
        vec![(404, "user not found")]
    }

    fn describe(cx: &mut DocContext<'_>) {
        cx.error_responses::<ErrorResponse>(
            &Self::responses(),
        );
    }
}
```

</template>
<template #right>

```yaml {2,3}
operationId: find_user
summary: Find a user
tags: [Users]
parameters:
  - name: id
    in: path
    required: true
    schema:
      type: integer
      format: uint32
      minimum: 0
responses:
  "200":
    description: OK
    content:
      application/json:
        schema:
          $ref: "#/components/schemas/User"
  "400":
    description: Bad Request
    content:
      text/plain:
        schema: { type: string }
  "404":
    description: user not found
    content:
      application/json:
        schema:
          $ref: "#/components/schemas/ErrorResponse"
security: []
```

</template>
<template #note>
Only the two marked lines were written by hand, in <code>#[api]</code> and the group's tag. Everything else was inferred.
</template>
</Split>

</section>

<section aria-labelledby="routes">

<SectionHead id="routes" title="Three routes, zero setup">
Finish the router and these are served next to your API, on the same paths as <code>@elysiajs/openapi</code>. <code>.openapi(..)</code> is only for changing the title, version or paths. They are public in release builds too: see <a href="/guide/production">Production</a>. New here? <a href="/guide/examples">Examples</a> lists every runnable program and <a href="/guide/troubleshooting">Troubleshooting</a> covers the errors you may meet first.
</SectionHead>

<RouteChips />

</section>

<section aria-labelledby="validation">

<SectionHead id="validation" title="One struct. Parsed, checked, documented.">
schemars reads <code>#[garde(..)]</code> directly, so the rules you validate with are the rules your clients see.
</SectionHead>

<Split left="Request type" right="components.schemas.NewUser and a 400">
<template #left>

```rust
#[derive(Deserialize, Validate, JsonSchema)]
struct NewUser {
    #[garde(length(min = 1, max = 50))]
    name: String,
    #[garde(email)]
    email: String,
}

#[api(summary = "Create a user")]
async fn create_user(
    Auth(_claims): Auth<Claims>,
    Body(body): Body<NewUser>,
) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
        nickname: Some(body.email),
    })
}
```

</template>
<template #right>

```yaml
type: object
required: [name, email]
properties:
  name:
    type: string
    minLength: 1
    maxLength: 50
  email:
    type: string
    format: email
```

```json
{
  "error": "validation",
  "issues": [
    {
      "path": "email",
      "message": "not a valid email: value is missing `@`"
    }
  ]
}
```

</template>
</Split>

</section>

<section aria-labelledby="client">

<SectionHead id="client" title="A client that knows every status">
Each call returns a union built from the statuses that route can really return. Narrow on <code>status</code> and TypeScript knows the rest.
</SectionHead>

<Split left="Router" right="web/api.ts in use">
<template #left>

```rust
fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let state = AppState {
        jwt: JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
            validation.set_audience(&["user-api"]);
            validation.set_issuer(&["https://auth.example.com"]);
        }),
        api_key: ExpectedApiKey(
            std::env::var("API_KEY").map_err(|_| "set API_KEY to the key clients must send")?,
        ),
    };

    Ok(ApiRouter::new()
        .openapi(openapi())
        .group("/users", |users| {
            users
                .tag("Users")
                .get("/", list_users)
                .post("/", create_user)
                .get("/{id}", find_user)
        })
        .try_finish(state)?)
}
```

</template>
<template #right>

<!-- client: readme -->
```ts
import { createClient } from "./api";

const api = createClient("http://localhost:3000", {
  headers: () => ({
    authorization: `Bearer ${token}`,
  }),
});

const user = await api.users({ id: 1 }).get();

if (user.status === 200) user.data.name;
else if (user.status === 404) user.error.value.message;
```

</template>
</Split>

The router's `state` holds the JWT keys and the expected API key; `AppState` is defined in [`examples/readme.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/readme.rs#L53-L68) and `ExpectedApiKey` in [`examples/readme.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/readme.rs#L163).

</section>

<section aria-labelledby="more">

<SectionHead id="more" title="Also in the box" />

<AlsoInTheBox />

</section>

<section aria-labelledby="compare">

<SectionHead id="compare" title="Less to write, more in the document">
If a handler uses an extractor or return type that cannot be documented, it does not compile, so the docs never drift from the code.
</SectionHead>

<Compare />

</section>

<CallToAction />

</div>
