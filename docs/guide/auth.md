---
title: "Bearer JWT and API key auth documented in OpenAPI"
description: "Auth<C> verifies a bearer JWT in axum, decodes its claims into your type and adds the security requirement and 401 responses to the OpenAPI document."
---

# Authentication

With the `jwt` feature, `Auth<C>` verifies a bearer JWT, decodes its claims into `C` and documents everything that goes with it.

```toml
axum-autodoc = { version = "0.4", features = ["jwt"] }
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

`JwtKeys::hs256(secret)` builds HMAC keys and `jwt.sign(&claims)` issues a token. `JwtKeys::hmac(secret, algorithm)` picks HS384 or HS512. An empty secret is refused with `InvalidJwtSecret`, and a real one is at least 32 bytes for HS256, 48 for HS384 and 64 for HS512 (RFC 7518 section 3.2); the short secrets in the examples are there to keep them short.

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

## Keys from an identity provider

Auth0, Keycloak, Entra ID, Cognito and other identity providers sign tokens with keys they rotate, and publish the public halves as a JWKS (JSON Web Key Set). `JwtKeys::from_jwks` turns that set into keys that verify and cannot sign. `Auth<C>` works on them as on any other keys. This needs axum-autodoc 0.4.

The steps use these crates:

```toml
axum = "0.8"
axum-autodoc = { version = "0.4", features = ["jwt"] }
reqwest = { version = "0.13", features = ["json"] }
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

and these imports:

<!-- unchecked -->
```rust
use axum::Json;
use axum::extract::FromRef;
use axum_autodoc::error::InvalidJwks;
use axum_autodoc::jsonwebtoken::jwk::JwkSet;
use axum_autodoc::{ApiRouter, Auth, JwtKeys};
use serde::Deserialize;
use std::error::Error;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;
```

**1. Find the address.** Open `https://<your issuer>/.well-known/openid-configuration`. Its `jwks_uri` is the address of the key set, and its `issuer` is the text your tokens carry as `iss`.

**2. Load the set.** The crate sends no request itself, so use the HTTP client your service already has. With reqwest 0.13 and its `json` feature:

<!-- unchecked -->
```rust
async fn load_jwks(
    client: reqwest::Client,
    url: &'static str,
) -> Result<JwkSet, Box<dyn Error + Send + Sync>> {
    let response = client.get(url).send().await?.error_for_status()?;
    Ok(response.json().await?)
}
```

Load it over `https` only, from an address in your own configuration. Whoever controls that answer decides which tokens you accept, so never take the address from a token (its `jku` header) or from a request.

**3. Build the keys, and name who the token is for.** One provider signs tokens for many services with the same keys. Without the audience and issuer, a token meant for another service of the same provider could reach yours:

```rust
fn provider_keys(jwks: &JwkSet) -> Result<JwtKeys, InvalidJwks> {
    let keys = JwtKeys::from_jwks(jwks)?;
    Ok(keys.with_validation(|validation| {
        validation.set_audience(&["user-api"]);
        validation.set_issuer(&["https://auth.example.com"]);
    }))
}
```

On keys from `from_jwks`, an audience or issuer you set is also required: a token without the claim is refused. Some providers leave `aud` out of their access tokens (Amazon Cognito puts your app in `client_id` instead). For those, do not set an audience; add the claim to your `Claims` type and compare it in the handler, or every token is refused.

**4. Put them in state behind a lock,** so they can be replaced while the service runs. `Auth<C>` calls `from_ref` on every request, and a clone of `JwtKeys` is one reference count, so the lock is held for a moment only:

```rust
#[derive(Clone)]
struct SharedKeys(Arc<RwLock<JwtKeys>>);

impl SharedKeys {
    fn new(keys: JwtKeys) -> Self {
        Self(Arc::new(RwLock::new(keys)))
    }

    fn current(&self) -> JwtKeys {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn replace(&self, keys: JwtKeys) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = keys;
    }
}

#[derive(Clone)]
struct AppState {
    jwt: SharedKeys,
}

impl FromRef<AppState> for JwtKeys {
    fn from_ref(state: &AppState) -> Self {
        state.jwt.current()
    }
}
```

The lock is `std::sync::RwLock`.

**5. Load the set again on a timer.** When a load fails or the set has no usable key, keep the keys you have, so an outage at the provider does not sign everybody out. The time limit matters: without it, one connection that hangs would stop every later load:

```rust
async fn keep_fresh<F>(keys: SharedKeys, every: Duration, load: impl Fn() -> F)
where
    F: Future<Output = Result<JwkSet, Box<dyn Error + Send + Sync>>>,
{
    loop {
        tokio::time::sleep(every).await;
        let loaded = match tokio::time::timeout(Duration::from_secs(10), load()).await {
            Ok(Ok(jwks)) => provider_keys(&jwks).map_err(Into::into),
            Ok(Err(error)) => Err(error),
            Err(too_slow) => Err(too_slow.into()),
        };
        match loaded {
            Ok(fresh) => keys.replace(fresh),
            Err(error) => eprintln!("keeping the keys from before: {error}"),
        }
    }
}
```

**6. Start it with the service.** The first load happens before you serve, so a wrong address stops the start instead of answering `401` to everyone. `Claims` holds the claims your handlers read:

<!-- unchecked -->
```rust
#[derive(Deserialize)]
struct Claims {
    sub: String,
}

async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
    Json(claims.sub)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let url = "https://auth.example.com/.well-known/jwks.json";
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(10))
        .build()?;
    let jwt = SharedKeys::new(provider_keys(&load_jwks(client.clone(), url).await?)?);
    tokio::spawn(keep_fresh(jwt.clone(), Duration::from_secs(600), move || {
        load_jwks(client.clone(), url)
    }));

    let app = ApiRouter::new().get("/me", me).finish(AppState { jwt });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

A token signed with a key you have not loaded yet is refused with `401`. Providers publish a new key some time before they sign with it, so choose an interval shorter than that time. A key the provider withdraws is accepted until your next successful load. Ten minutes is a common middle. While loads keep failing you go on with the old keys, so raise an alert when that line appears in your log again and again.

`examples/jwks.rs` runs steps 3 to 5 against a made-up provider that rotates its key:

```bash
JWT_KEYS=axum-autodoc/tests/keys \
cargo run -p axum-autodoc --example jwks --features jwt,test-client
```

### Which key checks a token

The key is chosen by the `kid` in the token's header. The algorithm always comes from the key, never from the token, so a token cannot pick a weaker one.

| The token | The set | Result |
| --------- | ------- | ------ |
| has a `kid` | a usable key has that `kid` | checked with that key |
| has a `kid` | no usable key has it | `401` |
| has no `kid` | one usable key | checked with that key |
| has no `kid` | several usable keys | `401` |
| names another `alg` than the key's | any | `401` |

A key may leave out its `alg`. It then gets the one its type implies: RS256 for RSA, ES256 for the curve P-256, ES384 for P-384 and `EdDSA` for Ed25519. An RSA key for RS384, RS512 or a PS algorithm must say so.

These keys are skipped, and the rest of the set is used:

- a symmetric key (`kty: oct`),
- a key whose `use` is something other than `sig`, or whose `key_ops` does not list `verify` (a key that leaves both out is kept),
- an unknown type or `alg` (also `Ed25519` as an `alg`: only its older name `EdDSA` is supported), or a curve other than P-256, P-384 and Ed25519,
- a key whose `alg` does not fit it, such as `HS256` or `RSA-OAEP` on an RSA key,
- an RSA key shorter than 2048 or longer than 8192 bits, with an even modulus, or with an exponent that is even, 1 or longer than 33 bits,
- an Ed25519 key of small order, such as one whose `x` is all zeros, because anyone can make a signature that passes with it,
- a key that lacks a member, does not decode or is not a point on its curve.

To see what was kept, print the keys, with `println!("{:?}", jwt.current())` in the code above. The output has each `kid` and algorithm and no key material:

```text
JwtKeys { keys: [(Some("2026-01"), RS256)], .. }
```

`from_jwks` returns an `InvalidJwks` (in `axum_autodoc::error`) in two cases:

| Error | Means | What to do |
| ----- | ----- | ---------- |
| `NoUsableKey` | nothing is left after skipping, or several keys are left and none has a `kid` | check the address, and compare the document with the list above |
| `DuplicateKeyId(kid)` | two usable keys share one `kid`, so a token cannot say which it means | report it to the provider, or drop one from `JwkSet::keys` before the call |

`with_validation` applies to every key of the set. A second call starts from the rules of the first. A change to `validation.algorithms` in it is ignored, because each key keeps its own.

## Check who the token is for

A token is accepted only when its signature and algorithm match the key, `exp` is present and not more than 60 seconds past, `nbf` (when present) is not more than 60 seconds ahead, and `aud` and `iss` match any you set with `with_validation`. With keys of your own (`hs256`, `hmac` and the PEM constructors), a token that leaves `aud` or `iss` out passes even when you set one. To refuse it, add `validation.set_required_spec_claims(&["exp", "aud", "iss"]);`. Keys from [an identity provider](#keys-from-an-identity-provider) always require the ones you set, unless you switch the check of `aud` off. The 60 s leeway is one setting for `exp` and `nbf`. An HMAC secret should be at least 32 bytes for HS256, 48 for HS384 and 64 for HS512 (RFC 7518 section 3.2).

A token whose `nbf` is in the future is refused. Before 0.3.5 it was accepted, and a malformed `nbf` claim is refused now too; both answer the usual `401` with `invalid token`. A token signed with another algorithm than the key's and one with no `exp` are refused as well, and so is one whose `aud` or `iss` does not match what you set.

The default `Validation` does not know who the token is for, and it checks `aud` anyway: with no audience set, a token that carries an `aud` claim (the usual token of an identity provider) is refused with `401` and `invalid token`. Set the audience and issuer you expect with `with_validation` and `validation.set_audience(..)`; if you do not want `aud` checked at all, set `validation.validate_aud = false` there instead:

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
| invalid, expired or not yet valid bearer token | `401`   | `401`             |
| `Bearer ` followed by bytes that are not ASCII text | `401` | `401`          |
| a header that is not ASCII text, with no `Bearer ` scheme | `401` | `None`   |

## What gets documented

- a `bearerAuth` security scheme (HTTP bearer, JWT),
- `security: [{ bearerAuth: [] }]` on routes with `Auth<C>`,
- `security: [{}, { bearerAuth: [] }]` on routes with `Option<Auth<C>>` and nothing that requires security (a route that also takes `Auth<C>`, in either order, gets `[{ bearerAuth: [] }]`),
- an explicit `security: []` on every public route once any route needs auth,
- the `401` response, with the [`RequestRejection`](/guide/error-responses#the-400-and-401-body) body.

## How security requirements combine

An operation's `security` is a list of alternatives: any one object in it is enough, and every scheme inside one object is needed. The list is decided once per operation, whatever the order of the handler's arguments:

- **Required schemes go into one object.** A required input (`Auth<C>`, an extractor whose `describe` calls `cx.security_scheme` or `cx.require_security`), a route's `.detail(Detail::new().security(..))` and a group's `.guard(..)` each add their scheme to it. `Auth<C>` beside an API key extractor with the scheme `apiKeyAuth` gives `[{ apiKeyAuth: [], bearerAuth: [] }]`: the request needs both.
- **`Either` sides and `Option` are alternatives.** Each side of an `Either`, and for an `Option<T>` both `T` and nothing, is a separate object, and the required schemes are added to every one of them. `Either<Auth<C>, ApiKey>` alone gives `[{ apiKeyAuth: [] }, { bearerAuth: [] }]`; with `.security("tenant")` on the route it gives `[{ apiKeyAuth: [], tenant: [] }, { bearerAuth: [], tenant: [] }]`.
- **The anonymous `{}` is left only when nothing is required.** An alternative that needs no security holds just the required schemes, so `Option<Auth<C>>` alone gives `[{}, { bearerAuth: [] }]`, and with `.security("apiKeyAuth")` on the route `[{ apiKeyAuth: [] }, { apiKeyAuth: [], bearerAuth: [] }]`.
- **Order.** Objects with fewer schemes come first, then by scheme name, and a duplicate is dropped.

An `Either` input, with `ApiKey` the hand-written extractor of [the last section](#write-the-extractor-yourself):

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

::: info What the `401` says
Every refusal is `401` with `WWW-Authenticate: Bearer` and a [`RequestRejection`](/guide/error-responses#the-400-and-401-body) body whose `error` is `unauthorized`. The one issue's `message` tells a missing token from a bad one: `missing credentials` when there is no usable `Authorization: Bearer ..` header, and `invalid token` for any other failure (bad signature, expired, not yet valid, wrong audience, malformed claims). The verifier's own reason is never sent, so the response does not say why a token was refused. The full body is in [Error format](/guide/error-format).

```json
{ "error": "unauthorized", "issues": [{ "path": "", "message": "invalid token" }] }
```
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

A scheme only describes your API and checks nothing. To check the access tokens an OAuth2 or OpenID Connect provider issues as JWTs, take `Auth<C>` with [the provider's keys](#keys-from-an-identity-provider).

## API keys

`ApiKey<T>` reads a key from a header, a query parameter or a cookie, checks it with your code and gives the handler the caller it belongs to. It needs axum-autodoc 0.4 and no feature. The steps below make one program, with these crates and imports (`sha2` is for [one key per customer](#one-key-per-customer) only):

```toml
axum = "0.8"
axum-autodoc = "0.4"
sha2 = "0.11"
tokio = { version = "1", features = ["full"] }
```

<!-- unchecked -->
```rust
use axum::Json;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum_autodoc::{ApiKey, ApiKeyAuth, ApiKeyLocation, ApiRouter, api, api_key_matches};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
```

**1. Say who a key belongs to.** Implement `ApiKeyAuth` for the type that stands for the caller. This one has a single key, set in the configuration:

```rust
#[derive(Clone)]
struct PartnerKey(String);

struct Partner;

impl ApiKeyAuth for Partner {
    type State = PartnerKey;
    const SCHEME: &'static str = "partnerKey";
    const NAME: &'static str = "x-api-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(key: &str, expected: &PartnerKey) -> axum::response::Result<Option<Self>> {
        Ok(api_key_matches(key, &expected.0).then_some(Self))
    }
}
```

| Item | What to put there |
| ---- | ----------------- |
| `State` | what `verify` needs. It is taken from the router's state with `FromRef`, so it can be a part of the state or, when the state is `Clone`, the state itself |
| `SCHEME` | the name of the scheme in the document. Give each type its own name: when two share one, the document keeps only the first and is wrong for the second |
| `NAME` | the name of the header, parameter or cookie. A header name matches in any letter case; the other two must match exactly |
| `LOCATION` | `ApiKeyLocation::Header`, `Query` or `Cookie`. `Header` is the safest: a query string is often written to access logs, and a browser sends a cookie on its own, so routes that change something need protection against cross-site requests too |
| `verify` | `Ok(Some(caller))` lets the request in, `Ok(None)` answers `401`, and an `Err` is sent as it is |

**2. Put what `verify` reads in the router's state:**

```rust
#[derive(Clone)]
struct AppState {
    partner: PartnerKey,
    customers: CustomerKeys,
}

impl FromRef<AppState> for PartnerKey {
    fn from_ref(state: &AppState) -> Self {
        state.partner.clone()
    }
}
```

**3. Take the key in a handler:**

```rust
#[api(summary = "The report for partners")]
async fn report(ApiKey(_partner): ApiKey<Partner>) -> &'static str {
    "the report"
}
```

**4. Build the state when the service starts.** Read the key from the environment, not from the source code:

<!-- unchecked -->
```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = AppState {
        partner: PartnerKey(std::env::var("PARTNER_KEY")?),
        customers: CustomerKeys(Arc::new(RwLock::new(HashMap::from([(
            Sha256::digest(std::env::var("ANN_KEY")?).into(),
            Customer {
                name: "Ann".to_string(),
            },
        )])))),
    };
    let app = ApiRouter::new()
        .get("/report", report)
        .get("/me", me)
        .get("/prices", prices)
        .finish(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

`customers`, `/me` and `/prices` belong to the next two sections. If you have one key only, leave them out, with the `sha2`, `HashMap`, `Arc` and `RwLock` imports. Start the service with a key for each caller, then call it. For a real key, use a long random text, such as the output of `openssl rand -hex 32`:

```sh
PARTNER_KEY=partner-secret ANN_KEY=ann-secret cargo run
```

```sh
curl -H 'x-api-key: partner-secret' http://localhost:3000/report
curl -H 'x-customer-key: ann-secret' http://localhost:3000/me
```

### One key per customer

When every customer has a key, `verify` looks up who it belongs to, and the handler gets the customer. Store the SHA-256 hash of each key, not the key, and look up the hash of the key you were given. A stolen copy of the table then holds no usable key, and the time a lookup takes says nothing about the key itself. A fast hash is enough because an API key is long and random. It is not enough for a password.

```rust
#[derive(Clone)]
struct Customer {
    name: String,
}

#[derive(Clone)]
struct CustomerKeys(Arc<RwLock<HashMap<[u8; 32], Customer>>>);

impl ApiKeyAuth for Customer {
    type State = CustomerKeys;
    const SCHEME: &'static str = "customerKey";
    const NAME: &'static str = "x-customer-key";
    const LOCATION: ApiKeyLocation = ApiKeyLocation::Header;

    async fn verify(key: &str, keys: &CustomerKeys) -> axum::response::Result<Option<Self>> {
        let hash: [u8; 32] = Sha256::digest(key).into();
        let keys = keys
            .0
            .read()
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok(keys.get(&hash).cloned())
    }
}

impl FromRef<AppState> for CustomerKeys {
    fn from_ref(state: &AppState) -> Self {
        state.customers.clone()
    }
}
```

`CustomerKeys` is a map in memory here, and `main` above puts one customer in it. A route that creates a customer adds the key to the same map, shows the key to the customer once and forgets it:

<!-- unchecked -->
```rust
fn add_customer(keys: &CustomerKeys, key: &str, customer: Customer) -> Result<(), StatusCode> {
    let mut keys = keys
        .0
        .write()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    keys.insert(Sha256::digest(key).into(), customer);
    Ok(())
}
```

With a database, make `State` your connection pool and query by the hash in `verify`, which is `async`. When the store fails, return an error status through `?`, as above, so an outage does not look like a wrong key.

The crate cannot see which errors `verify` returns, so document that status on the route:

```rust
#[api(summary = "Who am I", response(503, "The key store is down"))]
async fn me(ApiKey(customer): ApiKey<Customer>) -> Json<String> {
    Json(customer.name)
}
```

### Optional keys

`Option<ApiKey<T>>` serves callers with and without a key:

```rust
#[api(summary = "The price list", response(503, "The key store is down"))]
async fn prices(customer: Option<ApiKey<Customer>>) -> String {
    match customer {
        Some(ApiKey(customer)) => format!("prices for {}", customer.name),
        None => "public prices".to_string(),
    }
}
```

| Request | `ApiKey<T>` | `Option<ApiKey<T>>` |
| ------- | :---------: | :-----------------: |
| a key `verify` accepts | the caller | `Some(caller)` |
| no key | `401` missing credentials | `None` |
| a wrong or empty key, or one that is not text | `401` invalid API key | `401` invalid API key |
| `verify` returns `Err` | that answer | that answer |

When a request carries the key twice, the first one counts. `verify` is never called with an empty key.

### What a refused caller and the document see

A `401` has the same [`RequestRejection`](/guide/error-responses#the-400-and-401-body) body as `Auth<C>`, and never repeats the key. It has no `WWW-Authenticate: Bearer` header, because a bearer token would not help:

```json
{ "error": "unauthorized", "issues": [{ "path": "", "message": "invalid API key" }] }
```

The scheme is written under `components.securitySchemes`, and each route that takes the key requires it:

```json
{ "partnerKey": { "type": "apiKey", "name": "x-api-key", "in": "header" } }
```

To answer a refused key yourself, take `Result<ApiKey<T>, ApiKeyRejection>` in the handler. `ApiKeyRejection` is in `axum_autodoc::error` and has the variants `Missing`, `Invalid` and `Failed`, the last holding the response `verify` returned. Document the statuses you answer, as [Error responses](/guide/error-responses) says.

The generated TypeScript client sends a header key when you give it one: `createClient(url, { headers: { "x-api-key": key } })`. It has no typed place for a key in the query string, and a cookie is up to the browser (`fetch: { credentials: "include" }`).

`ApiKey<T>` combines with `Auth<C>`, `Option` and `Either` as [above](#how-security-requirements-combine): two required keys in one handler are both needed. In an `Either`, a side that fails lets the other side try, so a `503` from `verify` is replaced by the answer of the last side.

### Comparing keys

When you hold the expected key itself, compare with `api_key_matches(given, expected)`, not `==`. `==` stops at the first wrong byte, and the time it takes can tell an attacker how much of a guess was right. `api_key_matches` takes the same time for every wrong key of the right length. An empty `expected` matches nothing, so a key you forgot to configure lets nobody in.

Do not write the key to a log, and do not derive `Debug` on a type that holds it.

`examples/api_key.rs` has these three routes and calls each with a right, a wrong and no key:

```bash
cargo run -p axum-autodoc --example api_key --features test-client
```

### Write the extractor yourself

When `ApiKeyAuth` does not fit, such as for a key split over two headers or a refusal with another body, write the extractor and declare the scheme in its `DocInput`. This one checks a single header and answers a bare `401`:

```rust
struct ApiKey;

#[derive(Clone)]
struct ExpectedApiKey(String);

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
            .and_then(|value| value.to_str().ok())
            .filter(|given| api_key_matches(given, &expected.0))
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

Routes that take `ApiKey` get `security: [{ apiKeyAuth: [] }]`, and the scheme appears under `components.securitySchemes`. `ParameterLocation` is in `axum_autodoc::openapi`, and `SecurityScheme` at the crate root. The extractor compares the header with the key in the router state (`FromRef`) and answers `401` on a mismatch.
