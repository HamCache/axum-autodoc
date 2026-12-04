// Run: `cargo run -p axum-autodoc --example event_stream --features sse`, then open http://127.0.0.1:3002/openapi
use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum_autodoc::{ApiRouter, EventStream, OpenApi, api};
use futures_util::stream;
use schemars::JsonSchema;
use serde::Serialize;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::broadcast::{self, Sender};

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UserEvent {
    Created { id: u32, name: String },
    Deleted { id: u32 },
}

#[derive(Clone, Debug)]
pub struct AppState {
    events: Sender<UserEvent>,
}

#[api(
    summary = "Follow user changes",
    description = "One event for every user created or deleted while the stream is open."
)]
pub async fn user_events(State(state): State<AppState>) -> EventStream<UserEvent> {
    let receiver = state.events.subscribe();
    let events = stream::unfold(receiver, |mut receiver| async move {
        match receiver.recv().await {
            Ok(event) => Some((event, receiver)),
            Err(RecvError::Lagged(_) | RecvError::Closed) => None,
        }
    });
    EventStream::new(events).keep_alive(KeepAlive::default())
}

#[api(
    summary = "Follow user changes with axum's own Sse",
    description = "The same events, from a raw stream of axum's Event."
)]
pub async fn raw_user_events(
    State(state): State<AppState>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, axum::Error>>> {
    let receiver = state.events.subscribe();
    let events = stream::unfold(receiver, |mut receiver| async move {
        match receiver.recv().await {
            Ok(event) => Some((Event::default().json_data(event), receiver)),
            Err(RecvError::Lagged(_) | RecvError::Closed) => None,
        }
    });
    Sse::new(events).keep_alive(KeepAlive::default())
}

async fn publish_forever(events: Sender<UserEvent>) {
    let mut id = 0;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        id += 1;
        let event = if id % 2 == 0 {
            UserEvent::Deleted { id: id - 1 }
        } else {
            UserEvent::Created {
                id,
                name: format!("user-{id}"),
            }
        };
        let _ = events.send(event);
    }
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    let (events, _) = broadcast::channel(64);
    tokio::spawn(publish_forever(events.clone()));

    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Event stream API").version("1.0.0"))
        .get("/events", user_events)
        .get("/raw-events", raw_user_events)
        .try_finish(AppState { events })?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3002").await?;
    println!("docs page: http://127.0.0.1:3002/openapi");
    println!("document: http://127.0.0.1:3002/openapi/json");
    println!("GET /events: http://127.0.0.1:3002/events");
    println!("GET /raw-events: http://127.0.0.1:3002/raw-events");
    axum::serve(listener, app).await?;
    Ok(())
}
