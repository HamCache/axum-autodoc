---
title: "Document axum webhooks in OpenAPI"
description: "ApiRouter::webhook documents the requests your API sends to its users' servers, with their payload, signature and expected answers, and exports the payload types to TypeScript."
---

# Webhooks

A webhook is a request your API sends: something happens, and your service posts it to an address its user gave you. The user has to write the server that receives it, so they need the payload, the headers and the answer you expect. `ApiRouter::webhook` puts those in the document, next to your routes. It needs axum-autodoc 0.4 and no feature.

It documents the request and does nothing else. It adds no route, and it does not send. [Send it](#send-it) shows the sending side with the same type.

## Declare one

**1. Write the payload as a type** that derives `Serialize` and `JsonSchema`. Its doc comments become the descriptions:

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
```

**2. Say what every webhook of yours has in common.** This is a [`Detail`](/guide/route-details), the type you give to `.detail(..)` on a route:

```rust
fn signed(summary: &str) -> Detail {
    Detail::new()
        .summary(summary)
        .description(
            "Answer with a 2xx status within 10 seconds. Any other answer is sent again for 24 hours.",
        )
        .security("signature")
        .response(204, "Received")
        .response(410, "Stop sending to this address")
}
```

**3. Add it to the router** with the payload type, a name and the detail. `Detail::new()` is enough when you have nothing to say:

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
                    "The hex HMAC-SHA256 of the raw body, made with your webhook secret",
                ),
        )
        .tag("Orders")
        .post("/orders", create_order)
        .detail(&Detail::new().security("bearer"))
        .webhook::<OrderPaid>("order.paid", signed("An order was paid"))
        .webhook::<OrderShipped>("order.shipped", signed("An order left the warehouse"))
}
```

The document then has:

```json
"webhooks": {
  "order.paid": {
    "post": {
      "summary": "An order was paid",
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

That is [`examples/webhooks.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/webhooks.rs). Run it and open `http://localhost:3000/openapi`:

```bash
cargo run -p axum-autodoc --example webhooks
```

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

Describe a signature header as a [security scheme](/guide/auth#security-schemes), as `signature` above does: an API key in a header, whose description says how the value is made. Put it on each webhook with `.security("signature")`. There is no field for other headers, so name them in the description.

A webhook gets only the security you put on it. The empty requirement that marks a public route is not written on a webhook, and neither is the security of a `guard`.

## Names and routers

- **Each name is used once.** `try_finish` returns `FinishError::WebhookConflict { name }` when two webhooks share one, also when they come from different routers. `finish` prints it, serves the app and documents the first one.
- **A group or `nest` adds no prefix.** `order.paid` keeps its name wherever the router that declares it ends up, so you can declare it next to the routes it belongs to.
- **`tag` applies, `guard` does not.** A `.tag("Orders")` before the webhook, or on the router it is nested or merged into, tags it. A `guard` describes calls to your API, such as a token and its `401`, so it is not put on requests you send. A `.detail(..)` after a `group`, `nest` or `merge` reaches the routes in it and not the webhooks.
- **`exclude_tags` leaves webhooks out** with that tag. `exclude_paths` and `exclude_methods` are about routes and do not.
- **The [test client](/guide/testing) does not check them,** because your app does not answer them.

## Send it

Post a value of the same type, so the document and the request cannot differ. This function signs the body as the scheme above describes. It uses three more crates:

```toml
hmac = "0.13"
reqwest = "0.13"
sha2 = "0.11"
serde_json = "1"
```

<!-- unchecked -->
```rust
use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use sha2::Sha256;

async fn deliver<T: Serialize>(
    client: &reqwest::Client,
    address: &str,
    secret: &[u8],
    event: &str,
    payload: &T,
) -> Result<reqwest::StatusCode, Box<dyn std::error::Error + Send + Sync>> {
    let body = serde_json::to_vec(payload)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret)?;
    mac.update(&body);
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
        .body(body)
        .send()
        .await?;
    Ok(answer.status())
}
```

Call it from a background task or a queue, not from the handler, so a slow receiver does not slow your API down. Build the client once with a timeout, as your description promises: `reqwest::Client::builder().timeout(Duration::from_secs(10)).build()?`. The address comes from a user, so refuse private and local addresses before you post to it, or a user can make your service call machines inside your network.

## Receive it in TypeScript

The generated client exports the payload types. It has no function for a webhook, because the receiver is called and does not call. Import the type in the server that receives it:

<!-- unchecked -->
```ts
import type { OrderPaid, Plain } from "./api";

const event: Plain<OrderPaid> = JSON.parse(body);
console.log(event.order_id, event.amount);
```

`Plain<T>` is the type of the JSON as it arrives. The exported type has a `Date` where the schema says `date-time`, which is what the client gives you after it has read an answer; `JSON.parse` leaves a string there, and `Plain` says so.

## OpenAPI versions

| Version | Webhooks |
| ------- | -------- |
| 3.2 (the default) and 3.1 | written under `webhooks` |
| 3.0 | left out, because 3.0 has no such field. The payload schemas stay under `components`, so the TypeScript types are the same |

In code, `api.document().webhooks` has them for every version. `Document::operations()` lists your routes only.

If you wrote `webhooks` in a [`transform`](/guide/documentation-page#transform-the-document) before 0.4, it still works, and it replaces what `.webhook(..)` wrote when it assigns the whole field. Move each one to a `.webhook::<T>(..)` call and delete the transform.
