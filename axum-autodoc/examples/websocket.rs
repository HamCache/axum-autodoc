// Run: `cargo run -p axum-autodoc --example websocket --features ws`, then open http://127.0.0.1:3003/openapi
use axum_autodoc::error::SocketError;
use axum_autodoc::{ApiRouter, OpenApi, Socket, SocketConnection, SocketUpgrade, api};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
struct ChatIn {
    text: String,
}

#[derive(Serialize, JsonSchema)]
struct ChatOut {
    number: u32,
    text: String,
}

#[api(
    summary = "Chat",
    description = "Every chat message is answered with its number and the same text; a frame that is not a chat message is skipped."
)]
async fn chat(socket: Socket<ChatIn, ChatOut>) -> SocketUpgrade {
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

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Chat API").version("1.0.0"))
        .get("/chat", chat)
        .try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003").await?;
    println!("docs page: http://127.0.0.1:3003/openapi");
    println!("document: http://127.0.0.1:3003/openapi/json");
    println!("GET /chat: ws://127.0.0.1:3003/chat");
    axum::serve(listener, app).await?;
    Ok(())
}
