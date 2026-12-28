---
title: "Document axum webhooks in OpenAPI"
description: "ApiRouter::webhook documents the requests your API sends to its users' servers, with their payload, signature and expected answers, and exports the payload types to TypeScript."
---

# Webhooks

A webhook is a request your API sends: something happens, and your service posts it to an address its user gave you. The user has to write the server that receives it, so they need the payload, the headers and the answer you expect. `ApiRouter::webhook` puts those in the document, next to your routes. It needs axum-autodoc 0.4 and no feature.

It documents the request and does nothing else. It adds no route, and it does not send. [Send it](#send-it) shows the sending side with the same type.

## Declare one

The steps below make one program, with these crates and imports:

```toml
axum = "0.8"
axum-autodoc = "0.4"
schemars = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

```rust
use axum::Json;
use axum::http::StatusCode;
use axum_autodoc::openapi::ParameterLocation;
use axum_autodoc::{ApiRouter, Detail, OpenApi, OpenApiVersion, SecurityScheme, api};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
```

**1. Write each payload as a type** that derives `Serialize` and `JsonSchema`. Its doc comments become the descriptions:

```rust
/// Sent once for each order, after the payment is confirmed.
#[derive(Serialize, JsonSchema)]
struct OrderPaid {
    /// The same for every delivery of one event, so a receiver can skip a repeat.
    event_id: String,
    order_id: u32,
    /// The amount in the smallest unit of the currency.
    amount: u64,
}

#[derive(Serialize, JsonSchema)]
struct OrderShipped {
    event_id: String,
    order_id: u32,
    tracking_number: Option<String>,
}
```

**2. Say what every webhook of yours has in common.** This is a [`Detail`](/guide/route-details), the type you give to `.detail(..)` on a route:

```rust
fn signed(summary: &str) -> Detail {
    Detail::new()
        .summary(summary)
        .description(
            "The `x-shop-event` header has the name of the event and `x-shop-timestamp` the time it was sent, in Unix seconds. Answer with a 2xx status within 10 seconds. Any other answer is sent again for 24 hours.",
        )
        .security("signature")
        .response(204, "Received")
        .response(410, "Stop sending to this address")
}
```

**3. Add each one to the router** with the payload type, a name and the detail. `Detail::new()` is enough when you have nothing to say. The program has one route too, to show the two side by side:

```rust
#[derive(Deserialize, JsonSchema)]
struct NewOrder {
    /// What the customer bought.
    item: String,
}

#[api(summary = "Place an order")]
#[api(response(400, "The item is empty"))]
async fn create_order(Json(order): Json<NewOrder>) -> Result<StatusCode, StatusCode> {
    if order.item.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}
```

```rust
fn app(version: OpenApiVersion) -> ApiRouter {
    ApiRouter::new()
        .openapi(
            OpenApi::new()
                .title("Shop")
                .spec_version(version)
                .server("http://localhost:3000")
                .license("MIT")
                .tag("Orders", "Orders and what happens to them")
                .security_scheme("bearer", SecurityScheme::bearer_jwt())
                .security_scheme(
                    "signature",
                    SecurityScheme::ApiKey {
                        name: "x-shop-signature".to_string(),
                        location: ParameterLocation::Header,
                    },
                )
                .security_scheme_description(
                    "signature",
                    "The hex HMAC-SHA256 of `{x-shop-timestamp}.{x-shop-event}.{raw body}`, made with your webhook secret. Refuse a request that is more than five minutes old.",
                ),
        )
        .tag("Orders")
        .post("/orders", create_order)
        .detail(&Detail::new().security("bearer"))
        .webhook::<OrderPaid>("order.paid", signed("An order was paid"))
        .webhook::<OrderShipped>("order.shipped", signed("An order left the warehouse"))
}
```

**4. Serve it** as any other app:

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let version = std::env::var("OPENAPI_VERSION").unwrap_or_else(|_| "3.2".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let app = app(version.parse()?).try_finish(())?;
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    eprintln!("docs at http://localhost:{port}/openapi");
    axum::serve(listener, app).await?;
    Ok(())
}
```

The document then has this, and the same for `order.shipped`:

```json
"webhooks": {
  "order.paid": {
    "post": {
      "summary": "An order was paid",
      "description": "The `x-shop-event` header has the name of the event and `x-shop-timestamp` the time it was sent, in Unix seconds. Answer with a 2xx status within 10 seconds. Any other answer is sent again for 24 hours.",
      "tags": ["Orders"],
      "operationId": "orderPaid",
      "requestBody": {
        "required": true,
        "content": {
          "application/json": { "schema": { "$ref": "#/components/schemas/OrderPaid" } }
        }
      },
      "responses": {
        "204": { "description": "Received" },
        "410": { "description": "Stop sending to this address" }
      },
      "security": [{ "signature": [] }]
    }
  }
}
```

That is [`examples/webhooks.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/webhooks.rs). To run it, clone the repository, then open `http://localhost:3000/openapi`:

```bash
cargo run -p axum-autodoc --example webhooks
```

Scalar lists the two webhooks under the tag Orders, beside the route, with a webhook icon. Swagger UI lists them under a heading of their own, Webhooks, below the routes.

## What each part becomes

| You write | The document says |
| --------- | ----------------- |
| the name | the key under `webhooks`, as you wrote it. It is not a path |
| the payload type | a required JSON body of a `POST`, with the schema `T` serializes to |
| `.summary(..)`, `.description(..)`, `.tag(..)`, `.deprecated()` | the same fields. Without a summary, the name in words: `order.paid` is "Order paid" |
| `.response(status, ..)`, `.response_with::<T>(..)` | the answers you expect from the receiver. Without any, a `200` |
| `.request_example(name, value)` | an example payload |
| `.operation_id(..)` | the operation ID. Without one, the name in camel case: `orderPaid`. A number is added when a route has that ID already |
| `.security(scheme)` | how the receiver can tell the request is from you |
| `.hide()` | nothing: the webhook is left out |

A `.detail(..)` right after `.webhook(..)` adds to it, as it does after a route.

### Signatures and other headers

Describe a signature header as a [security scheme](/guide/auth#security-schemes), as `signature` above does: an API key in a header, whose description says how the value is made. Put it on each webhook with `.security("signature")`. There is no field for other headers, so name them in the description, as `signed` does with `x-shop-event`.

A webhook gets only the security you put on it. The empty requirement that marks a public route is not written on a webhook, and neither is the security of a `guard`.

## Names and routers

- **Each name is used once.** `try_finish` returns `FinishError::WebhookConflict { name }` when two webhooks share one, also when they come from different routers. `finish` prints it, serves the app and documents the first one.
- **A group or `nest` adds no prefix.** `order.paid` keeps its name wherever the router that declares it ends up, so you can declare it next to the routes it belongs to.
- **`tag` applies, `guard` does not.** A `.tag("Orders")` before the webhook, or on the router it is nested or merged into, tags it. A `guard` describes calls to your API, such as a token and its `401`, so it is not put on requests you send. A `.detail(..)` after a `group`, `nest` or `merge` reaches the routes in it and not the webhooks.
- **`exclude_tags` leaves webhooks out** with that tag. `exclude_paths` and `exclude_methods` are about routes and do not.
- **The [test client](/guide/testing) does not check them,** because your app does not answer them.

## Send it

Post a value of the same type, so the document and the request cannot differ. This function goes in the same file, and signs the body as the scheme above describes. It uses four more crates:

```toml
hmac = "0.13"
reqwest = "0.13"
sha2 = "0.11"
serde_json = "1"
```

<!-- unchecked -->
```rust
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

async fn deliver<T: Serialize>(
    client: &reqwest::Client,
    address: &str,
    secret: &[u8],
    event: &str,
    payload: &T,
) -> Result<reqwest::StatusCode, Box<dyn std::error::Error + Send + Sync>> {
    let body = serde_json::to_string(payload)?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret)?;
    mac.update(format!("{timestamp}.{event}.{body}").as_bytes());
    let signature: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    let answer = client
        .post(address)
        .header("content-type", "application/json")
        .header("x-shop-signature", signature)
        .header("x-shop-event", event)
        .header("x-shop-timestamp", timestamp)
        .body(body)
        .send()
        .await
        .map_err(reqwest::Error::without_url)?;
    Ok(answer.status())
}
```

The signature covers the time and the name of the event as well as the body, so a request that someone gets hold of cannot be sent under another name, nor sent again once the receiver counts it as too old. The receiver below allows five minutes.

`without_url` keeps the address out of the error, and so out of your log, because a webhook address often holds a token of the receiver.

Build the client once, with the timeout your description promises and with redirects off, and call `deliver` for each address:

<!-- unchecked -->
```rust
fn webhook_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

async fn order_was_paid(client: &reqwest::Client, address: &str, secret: &[u8]) {
    let paid = OrderPaid {
        event_id: "evt_1".to_string(),
        order_id: 1,
        amount: 4500,
    };
    match deliver(client, address, secret, "order.paid", &paid).await {
        Ok(status) if status.is_success() => {}
        Ok(status) => eprintln!("{} was answered with {status}", paid.event_id),
        Err(error) => eprintln!("{} was not delivered: {error}", paid.event_id),
    }
}
```

What is left is yours to build, because it depends on your service:

- **Where it runs.** Call it from a background task or a queue, not from the handler, so a slow receiver does not slow your API down.
- **Sending again.** `deliver` tries once. If your description promises more, keep the event until a `2xx` comes back or the time is up, and stop on a `410`.
- **Where it may go.** The address comes from a user, so a user can try to make your service call machines inside your network. Accept `https` only, resolve the name, refuse private and local addresses, and connect to the address you checked: with reqwest, do it in a [`dns_resolver`](https://docs.rs/reqwest/0.13/reqwest/struct.ClientBuilder.html#method.dns_resolver) of your own, and refuse a URL whose host is an IP address, which skips the resolver. Keep redirects off, because reqwest follows up to ten by default and a public address can redirect to a private one.

## Receive it in TypeScript

The generated client, which your app serves at `/client.ts` and [`export_ts`](/guide/typescript-client) writes to a file, exports the payload types. It has no function for a webhook, because the receiver is called and does not call. Import the types in the server that receives it. Check the signature before you read the body, and check it on the text as it arrived, because `JSON.stringify` of the parsed value can differ. This function does both in Node.js, Bun or Deno:

<!-- unchecked -->
```ts
import { createHmac, timingSafeEqual } from "node:crypto";
import type { OrderPaid, OrderShipped, Plain } from "./api";

export function receive(headers: Headers, body: string, secret: string): void {
  const event = headers.get("x-shop-event") ?? "";
  const timestamp = headers.get("x-shop-timestamp") ?? "";
  const given = Buffer.from(headers.get("x-shop-signature") ?? "", "hex");
  const expected = createHmac("sha256", secret).update(`${timestamp}.${event}.${body}`).digest();
  const age = Math.abs(Date.now() / 1000 - Number(timestamp));
  if (given.length !== expected.length || !timingSafeEqual(given, expected) || !(age < 300)) {
    throw new Error("this request is not from the shop, or it is too old");
  }
  if (event === "order.paid") {
    const paid: Plain<OrderPaid> = JSON.parse(body);
    console.log(paid.order_id, paid.amount);
  } else if (event === "order.shipped") {
    const shipped: Plain<OrderShipped> = JSON.parse(body);
    console.log(shipped.order_id, shipped.tracking_number);
  }
}
```

A retry can deliver the same event twice, and someone who captured a request can repeat it within the five minutes, so keep the `event_id` of what you have handled and skip a repeat.

`Plain<T>` is the type of the JSON as it arrives. The exported type has a `Date` where the schema says `date-time`, which is what the client gives you after it has read an answer; `JSON.parse` leaves a string there, and `Plain` says so.

## OpenAPI versions

| Version | Webhooks |
| ------- | -------- |
| 3.2 (the default) and 3.1 | written under `webhooks` |
| 3.0 | left out, because 3.0 has no such field. The payload schemas stay under `components`, so the TypeScript types are the same |

In code, `api.document().webhooks` has them for every version. `Document::operations()` lists your routes only.

If you wrote `webhooks` in a [`transform`](/guide/documentation-page#transform-the-document) before 0.4, it still works, and it replaces what `.webhook(..)` wrote when it assigns the whole field. Move each one to a `.webhook::<T>(..)` call and delete the transform.
