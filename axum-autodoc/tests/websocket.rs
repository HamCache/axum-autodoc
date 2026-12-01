#![cfg(feature = "ws")]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::response::Response;
use axum_autodoc::{ApiRouter, DocContext, DocOutput, Socket, SocketConnection};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Deserialize, JsonSchema)]
struct Ask {
    text: String,
}

#[derive(Serialize, JsonSchema)]
struct Answer {
    text: String,
}

async fn converse(mut connection: SocketConnection<Ask, Answer>) {
    while let Some(message) = connection.recv().await {
        let text = match message {
            Ok(ask) => format!("echo {}", ask.text),
            Err(_) => "bad frame".to_string(),
        };
        if connection.send(&Answer { text }).await.is_err() {
            break;
        }
    }
}

async fn negotiated(socket: Socket<Ask, Answer>) -> impl IntoResponse + DocOutput {
    socket
        .protocols(["chat.v1"])
        .max_message_size(40)
        .on_upgrade(converse)
}

async fn closes_after_one(mut connection: SocketConnection<Ask, Answer>) {
    let _ = connection.recv().await;
    connection.close().await.unwrap();
}

async fn closing(socket: Socket<Ask, Answer>) -> impl IntoResponse + DocOutput {
    socket.on_upgrade(closes_after_one)
}

async fn sends_raw(connection: SocketConnection<Ask, Answer>) {
    let mut socket = connection.into_inner();
    socket.send(Message::Text("raw".into())).await.unwrap();
}

async fn unwrapping(socket: Socket<Ask, Answer>) -> impl IntoResponse + DocOutput {
    socket.on_upgrade(sends_raw)
}

async fn chat(socket: Socket<Ask, Answer>) -> impl IntoResponse + DocOutput {
    socket.on_upgrade(converse)
}

struct Upgraded(Response);

impl IntoResponse for Upgraded {
    fn into_response(self) -> Response {
        self.0
    }
}

impl DocOutput for Upgraded {
    fn describe(_cx: &mut DocContext<'_>) {}
}

async fn raw(upgrade: WebSocketUpgrade) -> Upgraded {
    Upgraded(upgrade.on_upgrade(|_| async {}))
}

fn app() -> axum::Router {
    ApiRouter::new()
        .get("/chat", chat)
        .get("/raw", raw)
        .get("/negotiated", negotiated)
        .get("/closing", closing)
        .get("/unwrapping", unwrapping)
        .finish(())
}

#[cfg(not(autodoc_disabled))]
mod document {
    use super::{app, common::spec};
    use serde_json::json;

    #[tokio::test]
    async fn documents_the_typed_socket_with_both_message_schemas() {
        let s = spec(&app()).await;
        let op = &s["paths"]["/chat"]["get"];
        assert_eq!(op["responses"]["101"]["description"], "Switching Protocols");
        let socket = &op["x-autodoc-websocket"];
        assert_eq!(socket["send"]["$ref"], "#/components/schemas/Ask");
        assert_eq!(socket["receive"]["$ref"], "#/components/schemas/Answer");
        assert!(s["components"]["schemas"]["Ask"].is_object());
        assert!(s["components"]["schemas"]["Answer"].is_object());
    }

    #[tokio::test]
    async fn documents_a_plain_upgrade_with_empty_schemas() {
        let s = spec(&app()).await;
        let op = &s["paths"]["/raw"]["get"];
        assert_eq!(op["responses"]["101"]["description"], "Switching Protocols");
        assert_eq!(
            op["x-autodoc-websocket"],
            json!({"send": {}, "receive": {}})
        );
    }
}

async fn serve() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = app();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    address
}

async fn connect(address: SocketAddr, path: &str) -> TcpStream {
    connect_with(address, path, "").await.0
}

async fn connect_with(address: SocketAddr, path: &str, headers: &str) -> (TcpStream, String) {
    let mut stream = TcpStream::connect(address).await.unwrap();
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n{headers}\r\n"
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        let read = stream.read(&mut byte).await.unwrap();
        assert_eq!(read, 1, "connection closed during the handshake");
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    assert!(
        head.starts_with("HTTP/1.1 101"),
        "handshake answered {head}"
    );
    (stream, head)
}

async fn write_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) {
    let mask = [0x11u8, 0x22, 0x33, 0x44];
    let mut frame = vec![0x80 | opcode];
    frame.push(0x80 | u8::try_from(payload.len()).unwrap());
    frame.extend_from_slice(&mask);
    frame.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    stream.write_all(&frame).await.unwrap();
}

async fn read_frame(stream: &mut TcpStream) -> (u8, Vec<u8>) {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head).await.unwrap();
    let mut length = usize::from(head[1] & 0x7f);
    if length == 126 {
        let mut extended = [0u8; 2];
        stream.read_exact(&mut extended).await.unwrap();
        length = usize::from(u16::from_be_bytes(extended));
    }
    let mut payload = vec![0u8; length];
    stream.read_exact(&mut payload).await.unwrap();
    (head[0] & 0x0f, payload)
}

async fn answer(stream: &mut TcpStream) -> serde_json::Value {
    let (opcode, payload) = read_frame(stream).await;
    assert_eq!(opcode, 1, "a JSON answer is a text frame");
    serde_json::from_slice(&payload).unwrap()
}

#[tokio::test]
async fn round_trips_typed_json_text_frames() {
    let mut stream = connect(serve().await, "/chat").await;
    write_frame(&mut stream, 1, br#"{"text":"hi"}"#).await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "echo hi"})
    );
    write_frame(&mut stream, 1, br#"{"text":"again"}"#).await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "echo again"})
    );
}

#[tokio::test]
async fn reports_a_malformed_frame_and_keeps_the_connection() {
    let mut stream = connect(serve().await, "/chat").await;
    write_frame(&mut stream, 1, b"not json").await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "bad frame"})
    );
    write_frame(&mut stream, 1, br#"{"text":"still here"}"#).await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "echo still here"})
    );
}

#[tokio::test]
async fn reads_a_binary_frame_holding_json_as_a_message() {
    let mut stream = connect(serve().await, "/chat").await;
    write_frame(&mut stream, 2, br#"{"text":"bytes"}"#).await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "echo bytes"})
    );
}

#[tokio::test]
async fn skips_pings_and_ends_the_stream_on_close() {
    let mut stream = connect(serve().await, "/chat").await;
    write_frame(&mut stream, 9, b"").await;
    write_frame(&mut stream, 1, br#"{"text":"after ping"}"#).await;
    loop {
        let (opcode, payload) = read_frame(&mut stream).await;
        if opcode == 10 {
            continue;
        }
        assert_eq!(opcode, 1);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&payload).unwrap(),
            serde_json::json!({"text": "echo after ping"})
        );
        break;
    }
    write_frame(&mut stream, 8, b"").await;
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest).await.unwrap();
}

#[tokio::test]
async fn negotiates_the_subprotocol_and_still_echoes_a_small_message() {
    let (mut stream, head) = connect_with(
        serve().await,
        "/negotiated",
        "Sec-WebSocket-Protocol: chat.v1\r\n",
    )
    .await;
    assert!(
        head.to_ascii_lowercase()
            .contains("sec-websocket-protocol: chat.v1"),
        "handshake answered {head}"
    );
    write_frame(&mut stream, 1, br#"{"text":"hi"}"#).await;
    assert_eq!(
        answer(&mut stream).await,
        serde_json::json!({"text": "echo hi"})
    );
}

#[tokio::test]
async fn drops_a_message_over_the_maximum_size() {
    let mut stream = connect(serve().await, "/negotiated").await;
    let big = format!(r#"{{"text":"{}"}}"#, "x".repeat(60));
    write_frame(&mut stream, 1, big.as_bytes()).await;
    write_frame(&mut stream, 8, b"").await;
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest).await;
    assert!(!String::from_utf8_lossy(&rest).contains("echo"));
}

#[tokio::test]
async fn close_sends_a_close_frame_the_client_sees() {
    let mut stream = connect(serve().await, "/closing").await;
    write_frame(&mut stream, 1, br#"{"text":"bye"}"#).await;
    let (opcode, _) = read_frame(&mut stream).await;
    assert_eq!(opcode, 8);
}

#[tokio::test]
async fn into_inner_returns_the_raw_socket_that_can_send() {
    let mut stream = connect(serve().await, "/unwrapping").await;
    let (opcode, payload) = read_frame(&mut stream).await;
    assert_eq!((opcode, payload), (1, b"raw".to_vec()));
}
