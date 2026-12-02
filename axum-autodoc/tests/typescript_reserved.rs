#![cfg(all(feature = "ts", not(autodoc_disabled)))]

mod common;

use axum::Json;
use axum_autodoc::ApiRouter;
use common::get;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Feed {
    id: u32,
}

async fn show_feed() -> Json<Feed> {
    Json(Feed { id: 1 })
}

#[tokio::test]
async fn subscribe_segment_is_renamed() {
    let app = ApiRouter::new()
        .get("/feeds/subscribe", show_feed)
        .get("/feeds/plain", show_feed)
        .finish(());
    let reply = get(&app, "/client.ts").await;
    assert!(reply.body.contains("$subscribe: {"), "{}", reply.body);
    assert!(!reply.body.contains("  subscribe: {"), "{}", reply.body);
    assert!(reply.body.contains("plain: {"), "{}", reply.body);
    assert!(!reply.body.contains("$plain"), "{}", reply.body);
}
