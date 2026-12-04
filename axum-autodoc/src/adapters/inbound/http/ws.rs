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

/// The response a [`Socket`] handler returns: it switches the connection to WebSocket. Made by
/// [`Socket::on_upgrade`].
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

/// Why a [`SocketConnection`] could not receive or send a message.
///
/// ```
/// use axum_autodoc::error::SocketError;
/// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
///
/// async fn echo(socket: Socket<u32, u32>) -> SocketUpgrade {
///     socket.on_upgrade(|mut connection| async move {
///         while let Some(received) = connection.recv().await {
///             match received {
///                 Ok(number) => {
///                     if connection.send(&number).await.is_err() {
///                         break;
///                     }
///                 }
///                 Err(SocketError::Decode(_)) => continue,
///                 Err(_) => break,
///             }
///         }
///     })
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/echo", echo).finish(());
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SocketError {
    /// The WebSocket connection failed.
    #[error("websocket transport failed: {0}")]
    Transport(#[from] axum::Error),
    /// A received frame is not JSON of the expected type.
    #[error("frame is not the expected JSON: {0}")]
    Decode(serde_json::Error),
    /// A message could not be serialized to JSON.
    #[error("message cannot be serialized to JSON: {0}")]
    Encode(serde_json::Error),
}

/// A WebSocket extractor whose messages are typed: the client sends `In` and receives `Out`,
/// each as one JSON frame.
///
/// Documented as a 101 response plus axum's plain-text 400, 405 and 426, with both message
/// schemas under `x-autodoc-websocket`, which the TypeScript client reads.
///
/// ```
/// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
///
/// async fn echo(socket: Socket<String, String>) -> SocketUpgrade {
///     socket.on_upgrade(|mut connection| async move {
///         while let Some(Ok(text)) = connection.recv().await {
///             if connection.send(&text).await.is_err() {
///                 break;
///             }
///         }
///     })
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/echo", echo).finish(());
/// ```
#[derive(Debug)]
pub struct Socket<In, Out> {
    upgrade: WebSocketUpgrade,
    marker: PhantomData<fn() -> (In, Out)>,
}

impl<In, Out> Socket<In, Out> {
    /// Sets the subprotocols the server accepts, as axum's `WebSocketUpgrade::protocols`.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    ///
    /// async fn chat(socket: Socket<String, String>) -> SocketUpgrade {
    ///     socket
    ///         .protocols(["chat.v2", "chat.v1"])
    ///         .on_upgrade(|_connection| async {})
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/chat", chat).finish(());
    /// ```
    #[must_use]
    pub fn protocols<I>(mut self, protocols: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Cow<'static, str>>,
    {
        self.upgrade = self.upgrade.protocols(protocols);
        self
    }

    /// Sets the largest message accepted, in bytes, as axum's `WebSocketUpgrade::max_message_size`.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    ///
    /// async fn chat(socket: Socket<String, String>) -> SocketUpgrade {
    ///     socket
    ///         .max_message_size(64 * 1024)
    ///         .on_upgrade(|_connection| async {})
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/chat", chat).finish(());
    /// ```
    #[must_use]
    pub fn max_message_size(mut self, max: usize) -> Self {
        self.upgrade = self.upgrade.max_message_size(max);
        self
    }

    /// Finishes the handshake and runs `callback` with the typed connection once the connection
    /// is upgraded.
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

/// An upgraded WebSocket connection that receives `In` and sends `Out` as JSON frames.
#[derive(Debug)]
pub struct SocketConnection<In, Out> {
    socket: WebSocket,
    marker: PhantomData<fn() -> (In, Out)>,
}

impl<In, Out> SocketConnection<In, Out> {
    /// Returns axum's untyped `WebSocket`.
    ///
    /// ```
    /// use axum::extract::ws::Message;
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    ///
    /// async fn raw(socket: Socket<String, String>) -> SocketUpgrade {
    ///     socket.on_upgrade(|connection| async move {
    ///         let mut socket = connection.into_inner();
    ///         let _ = socket.send(Message::text("not JSON")).await;
    ///     })
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/raw", raw).finish(());
    /// ```
    #[must_use]
    pub fn into_inner(self) -> WebSocket {
        self.socket
    }

    /// Sends a close frame.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    ///
    /// async fn once(socket: Socket<String, String>) -> SocketUpgrade {
    ///     socket.on_upgrade(|mut connection| async move {
    ///         if let Some(Ok(text)) = connection.recv().await {
    ///             let _ = connection.send(&text).await;
    ///         }
    ///         let _ = connection.close().await;
    ///     })
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/once", once).finish(());
    /// ```
    pub async fn close(mut self) -> Result<(), SocketError> {
        Ok(self.socket.send(Message::Close(None)).await?)
    }
}

impl<In: DeserializeOwned, Out> SocketConnection<In, Out> {
    /// Waits for the next message: a text or binary frame decoded as `In`. Ping and pong frames are
    /// skipped; `None` once the connection is closed.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    /// use serde::Deserialize;
    /// use schemars::JsonSchema;
    ///
    /// #[derive(Deserialize, JsonSchema)]
    /// struct Command {
    ///     name: String,
    /// }
    ///
    /// async fn commands(socket: Socket<Command, String>) -> SocketUpgrade {
    ///     socket.on_upgrade(|mut connection| async move {
    ///         while let Some(Ok(command)) = connection.recv().await {
    ///             let _ = connection.send(&command.name).await;
    ///         }
    ///     })
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/commands", commands).finish(());
    /// ```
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
    /// Sends `message` as one JSON text frame.
    ///
    /// ```
    /// use axum_autodoc::{ApiRouter, Socket, SocketUpgrade};
    /// use schemars::JsonSchema;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize, JsonSchema)]
    /// struct Tick {
    ///     count: u32,
    /// }
    ///
    /// async fn ticks(socket: Socket<String, Tick>) -> SocketUpgrade {
    ///     socket.on_upgrade(|mut connection| async move {
    ///         for count in 0..3 {
    ///             if connection.send(&Tick { count }).await.is_err() {
    ///                 break;
    ///             }
    ///         }
    ///     })
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/ticks", ticks).finish(());
    /// ```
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
