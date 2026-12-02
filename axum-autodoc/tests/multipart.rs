#![cfg(feature = "multipart")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body as HttpBody;
use axum::extract::{DefaultBodyLimit, Multipart};
use axum::http::{Request, StatusCode};
use axum_autodoc::{ApiRouter, File, Upload};
use common::send;
#[cfg(not(autodoc_disabled))]
use common::spec;
use garde::Validate;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, Validate, JsonSchema)]
struct Profile {
    #[garde(length(min = 3))]
    name: String,
    #[garde(range(min = 1, max = 120))]
    age: u8,
    #[garde(skip)]
    admin: bool,
    #[garde(skip)]
    avatar: File,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Gallery {
    #[garde(skip)]
    photos: Vec<File>,
    #[garde(skip)]
    tags: Vec<String>,
    #[garde(skip)]
    cover: Option<File>,
    #[garde(skip)]
    note: Option<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Labels {
    #[garde(skip)]
    tags: Option<Vec<String>>,
}

async fn avatar(Upload(form): Upload<Profile>) -> Json<Value> {
    Json(json!({
        "name": form.name,
        "age": form.age,
        "admin": form.admin,
        "file_name": form.avatar.file_name,
        "content_type": form.avatar.content_type,
        "len": form.avatar.bytes.len(),
        "text": String::from_utf8_lossy(&form.avatar.bytes),
    }))
}

async fn gallery(Upload(form): Upload<Gallery>) -> Json<Value> {
    Json(json!({
        "photos": form.photos.iter().map(|p| p.file_name.clone()).collect::<Vec<_>>(),
        "tags": form.tags,
        "cover": form.cover.map(|c| c.file_name),
        "note": form.note,
    }))
}

async fn labels(Upload(form): Upload<Labels>) -> Json<Value> {
    Json(json!({"tags": form.tags}))
}

async fn raw(mut multipart: Multipart) -> Json<Vec<String>> {
    let mut names = Vec::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        names.push(field.name().unwrap_or_default().to_string());
    }
    Json(names)
}

fn app() -> axum::Router {
    ApiRouter::new()
        .post("/avatar", avatar)
        .post("/gallery", gallery)
        .post("/labels", labels)
        .post("/raw", raw)
        .map_router(|router| router.layer(DefaultBodyLimit::max(4096)))
        .finish(())
}

const BOUNDARY: &str = "X-BOUNDARY";

enum P<'a> {
    Text(&'a str, &'a str),
    File(&'a str, &'a str, &'a str, &'a str),
}

fn body(parts: &[P<'_>]) -> String {
    let mut chunks: Vec<String> = parts
        .iter()
        .map(|part| match part {
            P::Text(name, value) => format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            ),
            P::File(name, file, ctype, data) => format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{file}\"\r\nContent-Type: {ctype}\r\n\r\n{data}\r\n"
            ),
        })
        .collect();
    chunks.push(format!("--{BOUNDARY}--\r\n"));
    chunks.concat()
}

async fn post(uri: &str, parts: &[P<'_>]) -> common::Reply {
    let request = Request::post(uri)
        .header(
            "content-type",
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(HttpBody::from(body(parts)))
        .unwrap();
    send(&app(), request).await
}

#[tokio::test]
async fn reads_a_file_and_coerces_text_fields() {
    let reply = post(
        "/avatar",
        &[
            P::Text("name", "alice"),
            P::Text("age", "30"),
            P::Text("admin", "true"),
            P::File("avatar", "me.png", "image/png", "pixels"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        json!({
            "name": "alice", "age": 30, "admin": true,
            "file_name": "me.png", "content_type": "image/png",
            "len": 6, "text": "pixels"
        })
    );
}

#[tokio::test]
async fn repeated_names_become_sequences_and_absent_options_are_none() {
    let reply = post(
        "/gallery",
        &[
            P::File("photos", "a.png", "image/png", "A"),
            P::File("photos", "b.png", "image/png", "B"),
            P::Text("tags", "x"),
            P::Text("tags", "y"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        json!({"photos": ["a.png", "b.png"], "tags": ["x", "y"], "cover": null, "note": null})
    );
}

#[tokio::test]
async fn a_single_value_still_fills_a_vec_and_an_optional_file_is_read() {
    let reply = post(
        "/gallery",
        &[
            P::File("photos", "only.png", "image/png", "A"),
            P::Text("tags", "solo"),
            P::File("cover", "c.png", "image/png", "C"),
            P::Text("note", "hi"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        json!({"photos": ["only.png"], "tags": ["solo"], "cover": "c.png", "note": "hi"})
    );
}

#[tokio::test]
async fn an_unselected_optional_file_input_is_none() {
    let reply = post(
        "/gallery",
        &[
            P::File("photos", "a.png", "image/png", "A"),
            P::Text("tags", "x"),
            P::File("cover", "", "application/octet-stream", ""),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json()["cover"], Value::Null);
}

#[tokio::test]
async fn a_checkbox_value_of_on_is_true() {
    let reply = post(
        "/avatar",
        &[
            P::Text("name", "alice"),
            P::Text("age", "30"),
            P::Text("admin", "on"),
            P::File("avatar", "me.png", "image/png", "p"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json()["admin"], true);
}

#[tokio::test]
async fn a_missing_required_field_is_a_400() {
    let reply = post("/avatar", &[P::Text("name", "alice"), P::Text("age", "30")]).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.json()["error"], "malformed");
}

#[tokio::test]
async fn a_text_that_is_not_a_number_is_a_400() {
    let reply = post(
        "/avatar",
        &[
            P::Text("name", "alice"),
            P::Text("age", "old"),
            P::Text("admin", "false"),
            P::File("avatar", "me.png", "image/png", "p"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_garde_failure_reports_the_field() {
    let reply = post(
        "/avatar",
        &[
            P::Text("name", "al"),
            P::Text("age", "30"),
            P::Text("admin", "false"),
            P::File("avatar", "me.png", "image/png", "p"),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let json = reply.json();
    assert_eq!(json["error"], "validation");
    assert_eq!(json["issues"][0]["path"], "name");
}

#[tokio::test]
async fn a_json_body_is_a_415() {
    let request = Request::post("/avatar")
        .header("content-type", "application/json")
        .body(HttpBody::from("{}"))
        .unwrap();

    let reply = send(&app(), request).await;

    assert_eq!(reply.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(reply.json()["error"], "unsupported_media_type");
}

#[tokio::test]
async fn a_body_over_the_limit_is_a_413() {
    let big = "x".repeat(10_000);
    let reply = post(
        "/avatar",
        &[
            P::Text("name", "alice"),
            P::Text("age", "30"),
            P::Text("admin", "false"),
            P::File("avatar", "big.bin", "application/octet-stream", &big),
        ],
    )
    .await;

    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(reply.json()["error"], "payload_too_large");
}

#[tokio::test]
async fn the_plain_multipart_extractor_still_works() {
    let reply = post("/raw", &[P::Text("a", "1"), P::Text("b", "2")]).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!(["a", "b"]));
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn upload_documents_a_multipart_body_with_binary_files() {
    let doc = spec(&app()).await;
    let op = &doc["paths"]["/avatar"]["post"];
    let content = &op["requestBody"]["content"]["multipart/form-data"]["schema"];

    let schema = if let Some(reference) = content["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap();
        &doc["components"]["schemas"][name]
    } else {
        content
    };
    assert_eq!(
        schema["properties"]["avatar"],
        json!({"type": "string", "format": "binary", "contentMediaType": "application/octet-stream"})
    );
    assert_eq!(schema["properties"]["age"]["type"], "integer");
    for status in ["400", "413", "415"] {
        assert!(op["responses"][status].is_object(), "{status}");
    }
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn a_vec_of_files_is_an_array_of_binary_strings() {
    let doc = spec(&app()).await;
    let content = &doc["paths"]["/gallery"]["post"]["requestBody"]["content"]["multipart/form-data"]
        ["schema"];

    let schema = if let Some(reference) = content["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap();
        &doc["components"]["schemas"][name]
    } else {
        content
    };
    assert_eq!(schema["properties"]["photos"]["type"], "array");
    assert_eq!(
        schema["properties"]["photos"]["items"],
        json!({"type": "string", "format": "binary", "contentMediaType": "application/octet-stream"})
    );
}

#[cfg(not(autodoc_disabled))]
#[tokio::test]
async fn plain_multipart_documents_an_object_body() {
    let doc = spec(&app()).await;
    let content = &doc["paths"]["/raw"]["post"]["requestBody"]["content"];

    assert_eq!(
        content["multipart/form-data"]["schema"],
        json!({"type": "object"})
    );
}

#[tokio::test]
async fn an_optional_list_takes_two_values() {
    let reply = post("/labels", &[P::Text("tags", "a"), P::Text("tags", "b")]).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({"tags": ["a", "b"]}));
}

#[tokio::test]
async fn an_optional_list_takes_one_value() {
    let reply = post("/labels", &[P::Text("tags", "a")]).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({"tags": ["a"]}));
}

#[tokio::test]
async fn an_absent_optional_list_is_none() {
    let reply = post("/labels", &[]).await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({"tags": null}));
}
