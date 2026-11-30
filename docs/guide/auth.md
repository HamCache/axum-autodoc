# Authentication

With the `jwt` feature, `Auth<C>` verifies a bearer JWT, decodes its claims into `C` and documents everything that goes with it.

```toml
axum-autodoc = { version = "0.1", features = ["jwt"] }
```

## Keys in state

`Auth<C>` finds the keys through `FromRef`, so they live in your state like any other dependency:

```rust
#[derive(Clone)]
struct AppState {
    jwt: JwtKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.clone()
    }
}
```

`JwtKeys::hs256(secret)` builds HMAC keys and `jwt.sign(&claims)` issues a token.

## Check who the token is for

The default `Validation` checks the signature and `exp`, but not who the token is for. Set the audience and issuer you expect:

```rust
let state = AppState {
    jwt: JwtKeys::hs256(b"change-me")?.with_validation(|validation| {
        validation.set_audience(&["user-api"]);
        validation.set_issuer(&["https://auth.example.com"]);
    }),
};
```

## Required and optional

```rust
#[api(summary = "Create a user")]
async fn create_user(Auth(_claims): Auth<Claims>, Body(body): Body<NewUser>) -> Created<User> {
    Created(User {
        id: 1,
        name: body.name,
        nickname: Some(body.email),
    })
}

#[api(summary = "Who am I", description = "Works with or without a token")]
async fn me(auth: Option<Auth<Claims>>) -> Json<Option<String>> {
    Json(auth.map(|Auth(claims)| claims.sub))
}
```

| Request                                      | `Auth<C>` | `Option<Auth<C>>` |
| -------------------------------------------- | :-------: | :---------------: |
| valid bearer token                           | claims    | `Some(claims)`    |
| no `Authorization` header                    | `401`     | `None`            |
| a scheme other than `Bearer`                 | `401`     | `None`            |
| invalid or expired bearer token              | `401`     | `401`             |

## What gets documented

- a `bearerAuth` security scheme (HTTP bearer, JWT),
- `security: [{ bearerAuth: [] }]` on routes with `Auth<C>`,
- `security: [{}, { bearerAuth: [] }]` on routes with `Option<Auth<C>>`,
- an explicit `security: []` on every public route once any route needs auth,
- the `401` response.

::: info Nothing leaks
Missing and invalid tokens get `401` with `WWW-Authenticate: Bearer` and the same body whatever the reason, so the response never says why a token was refused.
:::
