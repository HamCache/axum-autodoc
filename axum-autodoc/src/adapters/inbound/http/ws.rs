use super::{DocContext, DocInput, DocOutput};
use axum::extract::FromRequestParts;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::borrow::Cow;
use std::future::Future;
use std::marker::PhantomData;

#[cfg(not(autodoc_disabled))]
use crate::domain::Json;
#[cfg(not(autodoc_disabled))]
use schemars::JsonSchema;

#[derive(Debug)]
pub struct SocketUpgrade(Response);

impl IntoResponse for SocketUpgrade {
    fn into_response(self) -> Response {
        self.0
    }
}

impl DocOutput for SocketUpgrade {
    fn describe(_cx: &mut DocContext<'_>) {}
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SocketError {
    #[error("websocket transport failed: {0}")]
    Transport(#[from] axum::Error),
    #[error("frame is not the expected JSON: {0}")]
    Decode(serde_json::Error),
    #[error("message cannot be serialized to JSON: {0}")]
    Encode(serde_json::Error),
}

#[derive(Debug)]
pub struct Socket<In, Out> {
    upgrade: WebSocketUpgrade,
    marker: PhantomData<fn() -> (In, Out)>,
}

impl<In, Out> Socket<In, Out> {
    #[must_use]
    pub fn protocols<I>(mut self, protocols: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Cow<'static, str>>,
    {
        self.upgrade = self.upgrade.protocols(protocols);
        self
    }

    #[must_use]
    pub fn max_message_size(mut self, max: usize) -> Self {
        self.upgrade = self.upgrade.max_message_size(max);
        self
    }

    pub fn on_upgrade<C, Fut>(self, callback: C) -> SocketUpgrade
    where
        C: FnOnce(SocketConnection<In, Out>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
        In: 'static,
        Out: 'static,
    {
        SocketUpgrade(self.upgrade.on_upgrade(move |socket| {
            callback(SocketConnection {
                socket,
                marker: PhantomData,
            })
        }))
    }
}

impl<In, Out, S: Send + Sync> FromRequestParts<S> for Socket<In, Out> {
    type Rejection = <WebSocketUpgrade as FromRequestParts<S>>::Rejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let upgrade = WebSocketUpgrade::from_request_parts(parts, state).await?;
        Ok(Self {
            upgrade,
            marker: PhantomData,
        })
    }
}

#[derive(Debug)]
pub struct SocketConnection<In, Out> {
    socket: WebSocket,
    marker: PhantomData<fn() -> (In, Out)>,
}

impl<In, Out> SocketConnection<In, Out> {
    #[must_use]
    pub fn into_inner(self) -> WebSocket {
        self.socket
    }

    pub async fn close(mut self) -> Result<(), SocketError> {
        Ok(self.socket.send(Message::Close(None)).await?)
    }
}

impl<In: DeserializeOwned, Out> SocketConnection<In, Out> {
    pub async fn recv(&mut self) -> Option<Result<In, SocketError>> {
        loop {
            let message = match self.socket.recv().await? {
                Ok(message) => message,
                Err(error) => return Some(Err(SocketError::Transport(error))),
            };
            let decoded = match message {
                Message::Text(text) => serde_json::from_str(text.as_str()),
                Message::Binary(bytes) => serde_json::from_slice(&bytes),
                Message::Close(_) => return None,
                Message::Ping(_) | Message::Pong(_) => continue,
            };
            return Some(decoded.map_err(SocketError::Decode));
        }
    }
}

impl<In, Out: Serialize> SocketConnection<In, Out> {
    pub async fn send(&mut self, message: &Out) -> Result<(), SocketError> {
        let text = serde_json::to_string(message).map_err(SocketError::Encode)?;
        Ok(self.socket.send(Message::text(text)).await?)
    }
}

#[cfg(not(autodoc_disabled))]
fn describe_upgrade(cx: &mut DocContext<'_>, send: Json, receive: Json) {
    cx.response(101, "Switching Protocols");
    for status in [400, 405, 426] {
        cx.raw_response(
            status,
            "text/plain",
            Json::object([("type", Json::string("string"))]),
        );
    }
    cx.operation().set_extension(
        "x-autodoc-websocket",
        Json::object([("send", send), ("receive", receive)]),
    );
}

#[cfg(not(autodoc_disabled))]
impl<In: JsonSchema, Out: JsonSchema> DocInput for Socket<In, Out> {
    fn describe(cx: &mut DocContext<'_>) {
        let send = cx.input_schema::<In>();
        let receive = cx.output_schema::<Out>();
        describe_upgrade(cx, send, receive);
    }
}

#[cfg(not(autodoc_disabled))]
impl DocInput for WebSocketUpgrade {
    fn describe(cx: &mut DocContext<'_>) {
        let empty = || Json::object::<String>([]);
        describe_upgrade(cx, empty(), empty());
    }
}

#[cfg(autodoc_disabled)]
impl<In, Out> DocInput for Socket<In, Out> {}

#[cfg(autodoc_disabled)]
impl DocInput for WebSocketUpgrade {}
