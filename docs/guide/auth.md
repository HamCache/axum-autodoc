---
title: "Bearer JWT and API key auth documented in OpenAPI"
description: "Auth<C> verifies a bearer JWT in axum, decodes its claims into your type and adds the security requirement and 401 responses to the OpenAPI document."
---

# Authentication

With the `jwt` feature, `Auth<C>` verifies a bearer JWT, decodes its claims into `C` and documents everything that goes with it.

```toml
axum-autodoc = { version = "0.3", features = ["jwt"] }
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

`JwtKeys::hs256(secret)` builds HMAC keys and `jwt.sign(&claims)` issues a token. `JwtKeys::hmac(secret, algorithm)` picks HS384 or HS512.

## Asymmetric keys

With RSA, ECDSA or Ed25519 keys, a service that only checks tokens never holds the private key. The issuer builds keys from both PEM files and a verifier from the public one:

```rust
fn issuer_keys(private_pem: &[u8], public_pem: &[u8]) -> Result<JwtKeys, InvalidJwtSecret> {
    JwtKeys::rsa_pem(private_pem, public_pem, Algorithm::RS256)
}

fn verifier_keys(public_pem: &[u8]) -> Result<JwtKeys, InvalidJwtSecret> {
    JwtKeys::rsa_verifier_pem(public_pem, Algorithm::RS256)
}
```

| Family  | Issuer and verifier                       | Verifier only            |
| ------- | ----------------------------------------- | ------------------------ |
| RSA     | `rsa_pem(private, public, algorithm)`     | `rsa_verifier_pem(public, algorithm)` |
| ECDSA   | `ec_pem(private, public, algorithm)`      | `ec_verifier_pem(public, algorithm)`  |
| Ed25519 | `ed_pem(private, public)`                 | `ed_verifier_pem(public)`             |

The `Algorithm` comes from `axum_autodoc::jsonwebtoken`, and an algorithm of another family than the key is refused with `InvalidJwtSecret`. `with_validation` works on every kind. Calling `sign` on a verifier-only value returns `SignTokenError`, and `Auth<C>` works the same whatever the keys are. The complete program is `examples/jwt_keys.rs`.

Run it from the repository root with the test keys the repository ships:

```bash
JWT_PRIVATE_KEY=axum-autodoc/tests/keys/rsa-test-private.pem \
JWT_PUBLIC_KEY=axum-autodoc/tests/keys/rsa-test-public.pem \
cargo run -p axum-autodoc --example jwt_keys --features jwt,test-client
```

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
- `security: [{}, { bearerAuth: [] }]` on routes with `Option<Auth<C>>` and nothing that requires security (a route that also takes `Auth<C>`, in either order, gets `[{ bearerAuth: [] }]`),
- an explicit `security: []` on every public route once any route needs auth,
- the `401` response.

## How security requirements combine

An operation's `security` is a list of alternatives: any one object in it is enough, and every scheme inside one object is needed. The list is decided once per operation, whatever the order of the handler's arguments:

- **Required schemes go into one object.** A required input (`Auth<C>`, an extractor whose `describe` calls `cx.security_scheme` or `cx.require_security`), a route's `.detail(Detail::new().security(..))` and a group's `.guard(..)` each add their scheme to it. `Auth<C>` beside the `ApiKey` extractor below gives `[{ apiKeyAuth: [], bearerAuth: [] }]`: the request needs both.
- **`Either` sides and `Option` are alternatives.** Each side of an `Either`, and for an `Option<T>` both `T` and nothing, is a separate object, and the required schemes are added to every one of them. `Either<Auth<C>, ApiKey>` alone gives `[{ apiKeyAuth: [] }, { bearerAuth: [] }]`; with `.security("tenant")` on the route it gives `[{ apiKeyAuth: [], tenant: [] }, { bearerAuth: [], tenant: [] }]`.
- **The anonymous `{}` is left only when nothing is required.** An alternative that needs no security holds just the required schemes, so `Option<Auth<C>>` alone gives `[{}, { bearerAuth: [] }]`, and with `.security("apiKeyAuth")` on the route `[{ apiKeyAuth: [] }, { apiKeyAuth: [], bearerAuth: [] }]`.
- **Order.** Objects with fewer schemes come first, then by scheme name, and a duplicate is dropped.

An `Either` input, with `ApiKey` the extractor of [API keys](#api-keys):

```rust
async fn either_auth(_auth: Either<Auth<Claims>, ApiKey>) -> &'static str {
    "ok"
}
```

An optional `Auth<C>` on a route that also requires the `apiKeyAuth` scheme:

```rust
async fn me_keyed(auth: Option<Auth<Claims>>) -> Json<Option<String>> {
    Json(auth.map(|Auth(claims)| claims.sub))
}

.get("/me/keyed", me_keyed)
.detail(&Detail::new().security("apiKeyAuth"))
```

A public route keeps `security: []`.

::: info Nothing leaks
Missing and invalid tokens get `401` with `WWW-Authenticate: Bearer` and the same body whatever the reason, so the response never says why a token was refused.
:::

## Security schemes

`Auth<C>` and an extractor's `DocInput` declare their own schemes. For a scheme no extractor adds, such as the one your API gateway enforces, declare it on `OpenApi` with `security_scheme(name, scheme)` and require it on a route or a group with `Detail::security(name)`:

| `SecurityScheme`                       | Writes                                                          |
| -------------------------------------- | --------------------------------------------------------------- |
| `Http { scheme, bearer_format }`       | `type: http`                                                    |
| `ApiKey { name, location }`            | `type: apiKey` in a header, query parameter or cookie           |
| `OAuth2 { flows, description, deprecated, oauth2_metadata_url }` | `type: oauth2` with its flows (`deprecated` and `oauth2MetadataUrl` under 3.2 only) |
| `OpenIdConnect { url, description }`   | `type: openIdConnect`                                           |
| `MutualTls { description }`            | `type: mutualTLS`; under `3.0.3`, which has no such type, the scheme and every requirement naming it are left out |

`OAuthFlows` and `OAuthFlow` are in `axum_autodoc::openapi`, and they exist in the disabled build too. A flow with `device_authorization_url` is written under 3.2 only. A scheme whose only flow is `deviceAuthorization` is therefore written with `flows: {}` under 3.0 and 3.1, and a reader of those versions sees no way to get a token: add another flow to the scheme or publish 3.2.

This scheme uses the authorization-code flow:

```rust
fn oauth() -> OpenApi {
    use axum_autodoc::openapi::{OAuthFlow, OAuthFlows};

    let flow = OAuthFlow {
        authorization_url: Some("https://auth.example.com/authorize".to_string()),
        token_url: Some("https://auth.example.com/token".to_string()),
        scopes: [("users:write".to_string(), "Create and edit users".to_string())].into(),
        ..OAuthFlow::default()
    };
    OpenApi::new().security_scheme(
        "oauth",
        SecurityScheme::OAuth2 {
            flows: OAuthFlows {
                authorization_code: Some(flow),
                ..OAuthFlows::default()
            },
            description: None,
            deprecated: false,
            oauth2_metadata_url: None,
        },
    )
}
```

`OpenApi::security_scheme_description(name, text)` sets the description of a scheme you registered, `Http` and `ApiKey` ones included (a description inside the variant wins). A route requires the scheme with its scopes through `Detail::new().security_scopes("oauth", ["users:write"])`.

Nothing here validates an OAuth2 or OpenID Connect token: the schemes describe your API, and `Auth<C>` stays a bearer JWT extractor.

## API keys

`Auth<C>` documents a bearer scheme. For a key in a header, a query parameter or a cookie, write the extractor and declare the scheme in its `DocInput`:

```rust
struct ApiKey;

#[derive(Clone)]
struct ExpectedApiKey(String);

fn same_bytes(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        difference |= usize::from(a ^ b);
    }
    difference == 0
}

impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync,
    ExpectedApiKey: FromRef<S>,
{
    type Rejection = StatusCode;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let expected = ExpectedApiKey::from_ref(state);
        let key = parts
            .headers
            .get("x-api-key")
            .filter(|value| same_bytes(value.as_bytes(), expected.0.as_bytes()))
            .map(|_| Self)
            .ok_or(StatusCode::UNAUTHORIZED);
        ready(key)
    }
}

impl DocInput for ApiKey {
    fn describe(cx: &mut DocContext<'_>) {
        cx.security_scheme(
            "apiKeyAuth",
            SecurityScheme::ApiKey {
                name: "x-api-key".to_string(),
                location: ParameterLocation::Header,
            },
        );
        cx.response(401, "missing or wrong API key");
    }
}
```

Routes that take `ApiKey` get `security: [{ apiKeyAuth: [] }]`, and the scheme appears under `components.securitySchemes`. `ParameterLocation` is in `axum_autodoc::openapi`, and `SecurityScheme` at the crate root. The extractor compares the header with the key in the router state (`FromRef`) in constant time and answers `401` on a mismatch; a real service would look the key up in its own store the same way.
