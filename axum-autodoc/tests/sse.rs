#![cfg(feature = "sse")]

mod common;

use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum_autodoc::{ApiRouter, EventStream, OpenApi};
use common::get;
use futures_util::stream;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::time::Duration;

#[derive(Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
struct Tick {
    n: u32,
    label: String,
}

struct Unserializable(u32);

impl Serialize for Unserializable {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if matches!(self.0, 2 | 4) {
            Err(serde::ser::Error::custom("even"))
        } else {
            serializer.serialize_u32(self.0)
        }
    }
}

impl JsonSchema for Unserializable {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Unserializable".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        u32::json_schema(generator)
    }
}

async fn ticks() -> EventStream<Tick> {
    EventStream::new(stream::iter((1..=3).map(|n| Tick {
        n,
        label: format!("tick {n}"),
    })))
}

async fn kept_alive() -> EventStream<Tick> {
    EventStream::new(stream::pending()).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_millis(20))
            .text("beat"),
    )
}

async fn flaky() -> EventStream<Unserializable> {
    EventStream::new(stream::iter((1..=4).map(Unserializable)))
}

async fn raw() -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    Sse::new(stream::iter([Ok(Event::default().data("hello"))]))
}

fn app() -> axum::Router {
    ApiRouter::new()
        .openapi(OpenApi::new().title("Test").version("1.0.0"))
        .get("/ticks", ticks)
        .get("/kept", kept_alive)
        .get("/flaky", flaky)
        .get("/raw", raw)
        .finish(())
}

#[tokio::test]
async fn sends_one_json_event_per_item() {
    let reply = get(&app(), "/ticks").await;

    let items: Vec<Tick> = reply
        .body
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|json| serde_json::from_str(json.trim()).unwrap())
        .collect();
    assert_eq!(
        items,
        vec![
            Tick {
                n: 1,
                label: "tick 1".into()
            },
            Tick {
                n: 2,
                label: "tick 2".into()
            },
            Tick {
                n: 3,
                label: "tick 3".into()
            },
        ]
    );
    assert_eq!(reply.body.matches("\n\n").count(), 3);
}

#[tokio::test]
async fn sets_event_stream_headers() {
    let reply = get(&app(), "/ticks").await;

    assert_eq!(reply.headers["content-type"], "text/event-stream");
    assert_eq!(reply.headers["cache-control"], "no-cache");
}

#[tokio::test]
async fn skips_an_item_that_fails_to_serialize() {
    let reply = get(&app(), "/flaky").await;

    let data: Vec<&str> = reply
        .body
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(str::trim)
        .collect();
    assert_eq!(data, vec!["1", "3"]);
}

#[tokio::test]
async fn keep_alive_comment_arrives_on_an_idle_stream() {
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    let response = app()
        .oneshot(Request::get("/kept").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let mut body = response.into_body();
    let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    assert_eq!(&frame.into_data().unwrap()[..], b": beat\n\n");
}

#[cfg(not(autodoc_disabled))]
mod document {
    use super::*;
    use common::spec;

    #[tokio::test]
    async fn documents_the_item_schema_of_an_event_stream() {
        let doc = spec(&app()).await;

        let media =
            &doc["paths"]["/ticks"]["get"]["responses"]["200"]["content"]["text/event-stream"];
        assert!(media.get("schema").is_none());
        let data = &media["itemSchema"]["properties"]["data"];
        assert_eq!(data["contentMediaType"], "application/json");
        assert_eq!(data["contentSchema"]["$ref"], "#/components/schemas/Tick");
        assert_eq!(
            doc["components"]["schemas"]["Tick"]["properties"]["n"]["type"],
            "integer"
        );
    }

    #[tokio::test]
    async fn documents_a_raw_sse_without_an_item_schema() {
        let doc = spec(&app()).await;

        let media =
            &doc["paths"]["/raw"]["get"]["responses"]["200"]["content"]["text/event-stream"];
        assert_eq!(
            media["itemSchema"]["properties"]["data"],
            serde_json::json!({"type": "string"})
        );
        assert!(media.get("x-autodoc-item-schema").is_none());
    }

    #[derive(Serialize, JsonSchema)]
    struct UserEvent {
        name: String,
    }

    async fn user_events() -> EventStream<UserEvent> {
        EventStream::new(stream::empty())
    }

    #[allow(clippy::unwrap_used)]
    fn published_at(version: &str) -> serde_json::Value {
        let mut document = ApiRouter::<()>::new()
            .openapi(
                OpenApi::new()
                    .title("Test")
                    .version("1.0.0")
                    .spec_version(version.parse().unwrap()),
            )
            .get("/users/events", user_events)
            .document();
        document.openapi = version.to_string();
        common::pin_text(&serde_json::to_string(&document).unwrap());
        serde_json::to_value(document).unwrap()["paths"]["/users/events"]["get"]["responses"]["200"]
            ["content"]["text/event-stream"]
            .clone()
    }

    #[test]
    fn stream_item_schema_stays_in_its_extension_below_3_2() {
        let user_event = serde_json::json!({"$ref": "#/components/schemas/UserEvent"});

        for version in ["3.1.1", "3.0.3"] {
            let media = published_at(version);
            assert_eq!(
                media["schema"],
                serde_json::json!({"type": "string"}),
                "{version}"
            );
            assert_eq!(media["x-autodoc-item-schema"], user_event, "{version}");
            assert!(media.get("itemSchema").is_none(), "{version}");
            assert!(!media.to_string().contains("contentSchema"), "{version}");
        }

        let media = published_at("3.2.0");
        assert!(media.get("x-autodoc-item-schema").is_none());
        assert_eq!(
            media["itemSchema"]["properties"]["data"]["contentSchema"],
            user_event
        );
    }
}
