mod common;

use axum::http::StatusCode;
use axum_autodoc::error::UnknownOpenApiVersion;
use axum_autodoc::{ApiRouter, OpenApi, OpenApiVersion};
use common::get;

async fn ping() -> &'static str {
    "pong"
}

fn app(openapi: OpenApi) -> axum::Router {
    ApiRouter::new()
        .openapi(openapi.title("Versions"))
        .get("/ping", ping)
        .finish(())
}

#[tokio::test]
async fn a_chosen_version_keeps_the_routes_working() {
    let app = app(OpenApi::new().spec_version(OpenApiVersion::V3_1));

    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[test]
fn reads_a_version_from_text_and_refuses_one_it_does_not_write() {
    assert_eq!("3.0.3".parse(), Ok(OpenApiVersion::V3_0));
    assert_eq!("3.1".parse(), Ok(OpenApiVersion::V3_1));
    assert_eq!("3.2.0".parse(), Ok(OpenApiVersion::default()));
    assert_eq!(
        "banana".parse::<OpenApiVersion>(),
        Err(UnknownOpenApiVersion("banana".to_string()))
    );
}

#[tokio::test]
#[allow(deprecated)]
async fn the_deprecated_version_text_keeps_the_routes_working() {
    let app = app(OpenApi::new().openapi_version("3.1.0"));

    assert_eq!(get(&app, "/ping").await.body, "pong");
}

#[cfg(autodoc_disabled)]
#[tokio::test]
async fn a_chosen_version_serves_no_document_when_disabled() {
    let app = app(OpenApi::new().spec_version(OpenApiVersion::V3_1));

    assert_eq!(
        get(&app, "/openapi/json").await.status,
        StatusCode::NOT_FOUND
    );
}

#[cfg(not(autodoc_disabled))]
mod document {
    use super::*;
    use common::spec;

    #[tokio::test]
    async fn defaults_to_openapi_3_2_0() {
        let s = spec(&app(OpenApi::new())).await;

        assert_eq!(s["openapi"], "3.2.0");
    }

    #[tokio::test]
    async fn writes_the_version_it_is_given() {
        let s = spec(&app(OpenApi::new().spec_version(OpenApiVersion::V3_1))).await;

        assert_eq!(s["openapi"], "3.1.0");
    }

    #[tokio::test]
    #[allow(deprecated)]
    async fn writes_the_same_document_as_the_deprecated_version_text() {
        for (version, text) in [
            (OpenApiVersion::V3_0, "3.0.3"),
            (OpenApiVersion::V3_1, "3.1.0"),
            (OpenApiVersion::V3_2, "3.2.0"),
        ] {
            let chosen = get(&app(OpenApi::new().spec_version(version)), "/openapi/json").await;
            let named = get(&app(OpenApi::new().openapi_version(text)), "/openapi/json").await;

            assert_eq!(chosen.json()["openapi"], text);
            assert_eq!(chosen.body, named.body);
        }
    }

    #[tokio::test]
    #[allow(deprecated)]
    async fn the_deprecated_version_text_is_written_as_given() {
        let s = spec(&app(OpenApi::new().openapi_version("3.1.1"))).await;

        assert_eq!(s["openapi"], "3.1.1");
    }

    #[tokio::test]
    async fn serves_ok_with_the_default_version() {
        let reply = get(&app(OpenApi::new()), "/openapi/json").await;

        assert_eq!(reply.status, StatusCode::OK);
    }
}

#[cfg(all(feature = "sse", not(autodoc_disabled)))]
mod event_streams {
    use super::*;
    use axum::response::Sse;
    use axum::response::sse::Event;
    use axum_autodoc::EventStream;
    use common::spec;
    use futures_util::stream;
    use schemars::JsonSchema;
    use serde::Serialize;
    use serde_json::{Value, json};
    use std::convert::Infallible;

    #[derive(Serialize, JsonSchema)]
    struct Tick {
        n: u32,
    }

    async fn ticks() -> EventStream<Tick> {
        EventStream::new(stream::iter([Tick { n: 1 }]))
    }

    async fn raw() -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
        Sse::new(stream::iter([Ok(Event::default().data("hello"))]))
    }

    async fn media(openapi: OpenApi, path: &str) -> (Value, Value) {
        let s = spec(
            &ApiRouter::new()
                .openapi(openapi)
                .get("/ticks", ticks)
                .get("/raw", raw)
                .finish(()),
        )
        .await;
        let media =
            s["paths"][path]["get"]["responses"]["200"]["content"]["text/event-stream"].clone();
        (s, media)
    }

    fn event(data: &Value) -> Value {
        json!({
            "type": "object",
            "required": ["data"],
            "properties": {
                "data": data,
                "event": {"type": "string"},
                "id": {"type": "string"},
                "retry": {"type": "integer", "minimum": 0}
            }
        })
    }

    #[tokio::test]
    async fn describes_each_event_with_item_schema_under_3_2() {
        let (s, media) = media(OpenApi::new(), "/ticks").await;

        assert_eq!(
            media,
            json!({
                "itemSchema": event(&json!({
                    "type": "string",
                    "contentMediaType": "application/json",
                    "contentSchema": {"$ref": "#/components/schemas/Tick"}
                }))
            })
        );
        assert_eq!(
            s["components"]["schemas"]["Tick"]["properties"]["n"]["type"],
            "integer"
        );
    }

    #[tokio::test]
    async fn describes_a_raw_sse_as_plain_events_under_3_2() {
        let (_, media) = media(OpenApi::new(), "/raw").await;

        assert_eq!(
            media,
            json!({"itemSchema": event(&json!({"type": "string"}))})
        );
    }

    #[tokio::test]
    async fn keeps_the_extension_under_3_1() {
        let (s, media) = media(OpenApi::new().spec_version(OpenApiVersion::V3_1), "/ticks").await;

        assert_eq!(
            media,
            json!({
                "schema": {"type": "string"},
                "x-autodoc-item-schema": {"$ref": "#/components/schemas/Tick"}
            })
        );
        assert_eq!(
            s["components"]["schemas"]["Tick"]["properties"]["n"]["type"],
            "integer"
        );
    }

    #[tokio::test]
    async fn keeps_the_extension_under_3_0() {
        let (_, media) = media(OpenApi::new().spec_version(OpenApiVersion::V3_0), "/ticks").await;

        assert_eq!(
            media["x-autodoc-item-schema"],
            json!({"$ref": "#/components/schemas/Tick"})
        );
        assert!(media.get("itemSchema").is_none());
    }

    #[test]
    fn serializes_the_form_of_a_version_set_after_the_document_is_built() {
        let mut document = common::document(&ApiRouter::<()>::new().get("/ticks", ticks));
        let tick = json!({"$ref": "#/components/schemas/Tick"});

        document.openapi = "3.1.0".to_string();
        let older = serde_json::to_value(&document).unwrap_or_default();
        document.openapi = "3.2.0".to_string();
        let current = serde_json::to_value(&document).unwrap_or_default();

        let media = |s: &Value| {
            s["paths"]["/ticks"]["get"]["responses"]["200"]["content"]["text/event-stream"].clone()
        };
        assert_eq!(
            media(&older),
            json!({"schema": {"type": "string"}, "x-autodoc-item-schema": tick})
        );
        assert_eq!(
            media(&current)["itemSchema"]["properties"]["data"]["contentSchema"],
            tick
        );
    }

    #[tokio::test]
    async fn keeps_a_raw_sse_a_string_under_3_1() {
        let (_, media) = media(OpenApi::new().spec_version(OpenApiVersion::V3_1), "/raw").await;

        assert_eq!(media, json!({"schema": {"type": "string"}}));
    }
}
