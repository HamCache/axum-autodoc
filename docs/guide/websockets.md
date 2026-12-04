---
title: "Typed WebSockets in axum with OpenAPI docs"
description: "Socket<In, Out> upgrades an axum request to a WebSocket with typed JSON messages in both directions and documents them in OpenAPI."
---

# WebSockets

With the `ws` feature, `Socket<In, Out>` upgrades a request to a WebSocket and types the messages in both directions. `In` is what the client sends and `Out` what the server sends. Messages are JSON text frames.

```toml
axum-autodoc = { version = "0.3", features = ["ws"] }
```

## A typed connection

The handler takes `Socket<In, Out>` and returns `SocketUpgrade`, which `on_upgrade` gives back. The callback receives a `SocketConnection<In, Out>`:

```rust
#[api(
    summary = "Chat",
    description = "Every chat message is answered with its number and the same text; a frame that is not a chat message is skipped."
)]
pub async fn chat(socket: Socket<ChatIn, ChatOut>) -> SocketUpgrade {
    socket.on_upgrade(converse)
}

async fn converse(mut connection: SocketConnection<ChatIn, ChatOut>) {
    let mut number = 0;
    loop {
        let message = match connection.recv().await {
            Some(Ok(message)) => message,
            Some(Err(SocketError::Decode(_))) => continue,
            Some(Err(_)) | None => break,
        };
        number += 1;
        let reply = ChatOut {
            number,
            text: message.text,
        };
        if connection.send(&reply).await.is_err() {
            break;
        }
    }
}
```

`recv` returns `None` when the client closes, and `Some(Err(..))` for a frame that is not the JSON of `In` (`SocketError::Decode`), so one bad frame does not end the connection unless you stop on it. The example skips a `Decode` error and stops on a transport error or a close. Ping and pong frames are handled for you. `send` serializes `Out`. `close` sends a close frame, and `into_inner` hands back axum's `WebSocket` when you need the raw frames.

`Socket` also has `protocols` and `max_message_size`, which pass through to axum.

The largest message a socket accepts is 64 MiB by default, the limit of the WebSocket library axum uses. A client that sends one 64 MiB message makes the server buffer all of it before `recv` returns, and many such clients add up, so set `max_message_size` to what your protocol needs, for example `socket.max_message_size(64 * 1024)`.

## Run the example

[`examples/websocket.rs`](https://github.com/HamCache/axum-autodoc/blob/main/axum-autodoc/examples/websocket.rs) is the complete program: the two message types, the handler above and a router that serves the OpenAPI document. It listens on port 3003:

```bash
cargo run -p axum-autodoc --example websocket --features ws
```

The socket is `ws://127.0.0.1:3003/chat`, the document `http://127.0.0.1:3003/openapi/json` and the docs page `http://127.0.0.1:3003/openapi`. Send `{"text":"hi"}` and the server answers `{"number":1,"text":"hi"}`.

## What gets documented

The route gets a `101 Switching Protocols` response and the extension `x-autodoc-websocket`, with the schema of each direction:

```json
{
  "x-autodoc-websocket": {
    "send": { "$ref": "#/components/schemas/ChatIn" },
    "receive": { "$ref": "#/components/schemas/ChatOut" }
  }
}
```

`send` is what the client sends, `receive` what it gets back. Both types are published under `components.schemas`. A linter flags these message schemas as unused in every version, because only `x-autodoc-websocket` refers to them. A plain `WebSocketUpgrade` is documented as `101` with empty schemas on both sides.

The [TypeScript client](/guide/typescript-client#websockets) opens the socket with a typed `subscribe()`.
