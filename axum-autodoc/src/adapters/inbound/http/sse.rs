use axum::response::sse::{Event, KeepAlive};
use axum::response::{IntoResponse, Response, Sse};
use futures_util::future::ready;
use futures_util::stream::{BoxStream, Stream, StreamExt};
use serde::Serialize;
use std::convert::Infallible;
use std::fmt;

/// A server-sent event stream whose items are `T`: each item is sent as one event whose data is
/// the item as JSON.
///
/// Documented as a 200 `text/event-stream` response whose item schema is `T`'s. An item that
/// cannot be serialized is skipped.
///
/// ```
/// use axum_autodoc::{ApiRouter, EventStream};
/// use futures_util::stream;
///
/// async fn ticks() -> EventStream<u32> {
///     EventStream::new(stream::iter([1, 2, 3]))
/// }
///
/// let app: axum::Router = ApiRouter::new().get("/ticks", ticks).finish(());
/// ```
pub struct EventStream<T> {
    items: BoxStream<'static, T>,
    keep_alive: Option<KeepAlive>,
}

impl<T> EventStream<T> {
    /// An event stream that sends each item of `stream`.
    pub fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = T> + Send + 'static,
    {
        Self {
            items: stream.boxed(),
            keep_alive: None,
        }
    }

    /// Sends keep-alive comments as axum's `KeepAlive` says, to hold idle connections open.
    ///
    /// ```
    /// use axum::response::sse::KeepAlive;
    /// use axum_autodoc::{ApiRouter, EventStream};
    /// use futures_util::stream;
    /// use std::time::Duration;
    ///
    /// async fn ticks() -> EventStream<u32> {
    ///     let keep_alive = KeepAlive::new().interval(Duration::from_secs(15)).text("ping");
    ///     EventStream::new(stream::iter([1, 2, 3])).keep_alive(keep_alive)
    /// }
    ///
    /// let app: axum::Router = ApiRouter::new().get("/ticks", ticks).finish(());
    /// ```
    #[must_use]
    pub fn keep_alive(mut self, keep_alive: KeepAlive) -> Self {
        self.keep_alive = Some(keep_alive);
        self
    }
}

impl<T> fmt::Debug for EventStream<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventStream")
            .field("keep_alive", &self.keep_alive.is_some())
            .finish_non_exhaustive()
    }
}

impl<T: Serialize + 'static> IntoResponse for EventStream<T> {
    fn into_response(self) -> Response {
        let events = self.items.filter_map(|item| {
            ready(
                Event::default()
                    .json_data(item)
                    .ok()
                    .map(Ok::<Event, Infallible>),
            )
        });
        let sse = Sse::new(events);
        match self.keep_alive {
            Some(keep_alive) => sse.keep_alive(keep_alive).into_response(),
            None => sse.into_response(),
        }
    }
}

#[cfg(not(autodoc_disabled))]
mod docs {
    use super::EventStream;
    use crate::adapters::inbound::http::context::DocContext;
    use crate::adapters::inbound::http::output::{DocOutput, header};
    use crate::domain::{Json, MediaType, Response};
    use axum::response::Sse;
    use schemars::JsonSchema;
    use std::collections::BTreeMap;

    const EVENT_STREAM: &str = "text/event-stream";

    fn text_schema() -> Json {
        Json::object([("type", Json::string("string"))])
    }

    impl<T: JsonSchema> DocOutput for EventStream<T> {
        fn describe(cx: &mut DocContext<'_>) {
            let item = cx.output_schema::<T>();
            describe_stream(cx, Some(item));
        }
    }

    impl<S> DocOutput for Sse<S> {
        fn describe(cx: &mut DocContext<'_>) {
            describe_stream(cx, None);
        }
    }

    fn describe_stream(cx: &mut DocContext<'_>, item: Option<Json>) {
        let mut media = MediaType::new(text_schema());
        if let Some(item) = item {
            media = media.with_item_schema(item);
        }
        let mut headers = BTreeMap::new();
        header(&mut headers, "Cache-Control", true);
        let response = Response {
            summary: None,
            description: "OK".to_string(),
            headers,
            content: BTreeMap::from([(EVENT_STREAM.to_string(), media)]),
        };
        cx.operation().add_response(200, response);
    }
}

#[cfg(autodoc_disabled)]
mod docs {
    use super::EventStream;
    use crate::adapters::inbound::http::DocOutput;
    use axum::response::Sse;

    impl<T> DocOutput for EventStream<T> {}

    impl<S> DocOutput for Sse<S> {}
}
