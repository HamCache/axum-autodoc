#![cfg(feature = "test-client")]

mod common;

use axum::Json;
use axum::extract::{Path, Query};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, Status};
use common::PinDocument;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug, schemars::JsonSchema)]
struct Item {
    name: String,
    qty: u32,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct Search {
    q: String,
    limit: u32,
}

async fn echo(Json(item): Json<Item>) -> Json<Item> {
    Json(Item {
        name: item.name.to_uppercase(),
        qty: item.qty + 1,
    })
}

async fn by_id(Path(id): Path<u32>) -> Json<u32> {
    Json(id)
}

async fn search(Query(search): Query<Search>) -> Json<String> {
    Json(format!("{}:{}", search.q, search.limit))
}

async fn agent(headers: HeaderMap) -> Json<String> {
    let value = headers
        .get("x-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("none");
    Json(value.to_string())
}

async fn missing() -> Status<404, Json<String>> {
    Status(Json("gone".to_string()))
}

async fn teapot() -> (StatusCode, Json<&'static str>) {
    (StatusCode::IM_A_TEAPOT, Json("short and stout"))
}

async fn sneaky() -> Response {
    (StatusCode::OK, "plain").into_response()
}

async fn form(axum::Form(search): axum::Form<Search>) -> Json<String> {
    Json(format!("{}/{}", search.q, search.limit))
}

fn router() -> ApiRouter {
    ApiRouter::new()
        .post("/echo", echo)
        .get("/items/{id}", by_id)
        .get("/search", search)
        .get("/agent", agent)
        .get("/missing", missing)
        .get("/teapot", teapot)
        .get("/sneaky", sneaky)
        .post("/form", form)
}

#[tokio::test]
async fn round_trips_json() {
    let client = router().pinned().test_client(());
    let response = client
        .post("/echo")
        .json(&Item {
            name: "ann".into(),
            qty: 1,
        })
        .send()
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.json::<Item>(),
        Item {
            name: "ANN".into(),
            qty: 2
        }
    );
    assert_eq!(response.header("content-type"), Some("application/json"));
    assert!(response.text().contains("ANN"));
    assert_eq!(response.bytes().len(), response.text().len());
}

#[tokio::test]
async fn fills_path_params() {
    let client = router().pinned().test_client(());
    let response = client.get("/items/42").send().await;
    assert_eq!(response.json::<u32>(), 42);
}

#[tokio::test]
async fn encodes_query_values() {
    let client = router().pinned().test_client(());
    let response = client
        .get("/search")
        .query(&Search {
            q: "a b&c".into(),
            limit: 5,
        })
        .send()
        .await;
    assert_eq!(response.json::<String>(), "a b&c:5");
}

#[tokio::test]
async fn encodes_forms() {
    let client = router().pinned().test_client(());
    let response = client
        .post("/form")
        .form(&Search {
            q: "x y".into(),
            limit: 3,
        })
        .send()
        .await;
    assert_eq!(response.json::<String>(), "x y/3");
}

#[tokio::test]
async fn sends_headers() {
    let client = router().pinned().test_client(());
    let response = client.get("/agent").header("x-agent", "probe").send().await;
    assert_eq!(response.json::<String>(), "probe");
    assert_eq!(response.headers().len(), response.headers().iter().count());
}

#[tokio::test]
async fn accepts_documented_error_statuses() {
    let client = router().pinned().test_client(());
    let response = client.get("/missing").send().await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn skips_routes_missing_from_the_document() {
    let client = ApiRouter::new()
        .map_router(|router| {
            router.route(
                "/raw",
                axum::routing::get(|| async { StatusCode::IM_A_TEAPOT }),
            )
        })
        .pinned()
        .test_client(());
    assert_eq!(
        client.get("/raw").send().await.status(),
        StatusCode::IM_A_TEAPOT
    );
    assert_eq!(
        client.get("/nowhere").send().await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn text_and_bytes_bodies_reach_the_handler() {
    async fn len(body: String) -> Json<usize> {
        Json(body.len())
    }
    let client = ApiRouter::new().post("/len", len).pinned().test_client(());
    assert_eq!(
        client
            .post("/len")
            .text("hello")
            .send()
            .await
            .json::<usize>(),
        5
    );
    assert_eq!(
        client
            .post("/len")
            .bytes(vec![b'a'; 3])
            .send()
            .await
            .json::<usize>(),
        3
    );
}

#[tokio::test]
async fn clones_are_independent_and_mix_methods() {
    async fn ok() -> Json<&'static str> {
        Json("ok")
    }
    let client = ApiRouter::new()
        .put("/r", ok)
        .patch("/r", ok)
        .delete("/r", ok)
        .pinned()
        .test_client(());
    let copy = client.clone();
    assert_eq!(copy.put("/r").send().await.json::<String>(), "ok");
    assert_eq!(copy.patch("/r").send().await.json::<String>(), "ok");
    assert_eq!(client.delete("/r").send().await.json::<String>(), "ok");
    assert_eq!(
        client.options("/r").send().await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        client.head("/r").send().await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
}

#[cfg(not(autodoc_disabled))]
mod checked {
    use super::*;

    async fn created() -> Status<201, Json<String>> {
        Status(Json("made".into()))
    }

    async fn teapot_layer(mut response: Response) -> Response {
        *response.status_mut() = StatusCode::IM_A_TEAPOT;
        response
    }

    #[tokio::test]
    #[should_panic(expected = "undocumented response status 418 for GET /made")]
    async fn panics_on_an_undocumented_status() {
        let client = ApiRouter::new()
            .get("/made", created)
            .map_router(|router| router.layer(axum::middleware::map_response(teapot_layer)))
            .pinned()
            .test_client(());
        client.get("/made").send().await;
    }

    #[tokio::test]
    async fn the_documented_status_passes() {
        let client = ApiRouter::new()
            .get("/made", created)
            .pinned()
            .test_client(());
        assert_eq!(
            client.get("/made").send().await.status(),
            StatusCode::CREATED
        );
    }

    #[tokio::test]
    async fn checks_templated_paths() {
        async fn by_id_201(Path(id): Path<u32>) -> Status<201, Json<u32>> {
            Status(Json(id))
        }
        let client = ApiRouter::new()
            .get("/n/{id}", by_id_201)
            .pinned()
            .test_client(());
        assert_eq!(
            client.get("/n/7").send().await.status(),
            StatusCode::CREATED
        );
    }

    #[tokio::test]
    async fn unchecked_turns_the_check_off() {
        let client = ApiRouter::new()
            .get("/made", created)
            .map_router(|router| router.layer(axum::middleware::map_response(teapot_layer)))
            .pinned()
            .test_client(())
            .unchecked();
        assert_eq!(
            client.get("/made").send().await.status(),
            StatusCode::IM_A_TEAPOT
        );
    }

    async fn param_created(Path(_id): Path<String>) -> Status<201, Json<String>> {
        Status(Json("p".into()))
    }

    async fn special() -> (StatusCode, Json<&'static str>) {
        (StatusCode::IM_A_TEAPOT, Json("s"))
    }

    fn overlapping() -> axum_autodoc::TestClient {
        ApiRouter::new()
            .get("/a/{id}", param_created)
            .get("/a/special", special)
            .map_router(|router| router.layer(axum::middleware::map_response(teapot_layer)))
            .pinned()
            .test_client(())
    }

    #[tokio::test]
    async fn the_literal_route_wins_over_the_param_route() {
        let response = overlapping().get("/a/special").send().await;
        assert_eq!(response.status(), StatusCode::IM_A_TEAPOT);
    }

    #[tokio::test]
    #[should_panic(expected = "undocumented response status 418 for GET /a/other")]
    async fn a_different_literal_does_not_match_the_literal_route() {
        overlapping().get("/a/other").send().await;
    }

    #[tokio::test]
    #[should_panic(expected = "undocumented response status 418 for GET /files/a/b")]
    async fn wildcard_routes_are_checked_for_deep_paths() {
        async fn rest(Path(rest): Path<String>) -> Status<201, Json<String>> {
            Status(Json(rest))
        }
        ApiRouter::new()
            .get("/files/{*rest}", rest)
            .map_router(|router| router.layer(axum::middleware::map_response(teapot_layer)))
            .pinned()
            .test_client(())
            .get("/files/a/b")
            .send()
            .await;
    }

    #[tokio::test]
    async fn query_joins_an_existing_query_string() {
        async fn echo_query(uri: axum::http::Uri) -> Json<String> {
            Json(uri.query().unwrap_or_default().to_string())
        }
        let client = ApiRouter::new()
            .get("/q", echo_query)
            .pinned()
            .test_client(());
        let response = client
            .get("/q?a=1")
            .query(&Search {
                q: "x".into(),
                limit: 2,
            })
            .send()
            .await;
        assert_eq!(response.json::<String>(), "a=1&limit=2&q=x");
    }

    #[tokio::test]
    async fn a_default_response_accepts_any_status() {
        let client = router().pinned().test_client(());
        assert_eq!(
            client.get("/teapot").send().await.status(),
            StatusCode::IM_A_TEAPOT
        );
    }

    #[tokio::test]
    async fn an_operation_documenting_nothing_is_not_checked() {
        let client = router().pinned().test_client(());
        assert_eq!(client.get("/sneaky").send().await.text(), "plain");
    }

    #[tokio::test]
    async fn wildcard_routes_match_deep_paths() {
        async fn rest(Path(rest): Path<String>) -> Status<201, Json<String>> {
            Status(Json(rest))
        }
        let client = ApiRouter::new()
            .get("/files/{*rest}", rest)
            .pinned()
            .test_client(());
        assert_eq!(
            client.get("/files/a/b/c").send().await.json::<String>(),
            "a/b/c"
        );
    }
}

#[cfg(feature = "jwt")]
mod jwt {
    use super::*;
    use axum::extract::FromRef;
    use axum_autodoc::{Auth, JwtKeys};

    #[derive(Serialize, Deserialize)]
    struct Claims {
        sub: String,
        exp: u64,
    }

    #[derive(Clone)]
    struct AppState {
        jwt: JwtKeys,
    }

    impl FromRef<AppState> for JwtKeys {
        fn from_ref(state: &AppState) -> Self {
            state.jwt.clone()
        }
    }

    async fn me(Auth(claims): Auth<Claims>) -> Json<String> {
        Json(claims.sub)
    }

    #[tokio::test]
    async fn sends_bearer_tokens() {
        let keys = JwtKeys::hs256(b"test-secret").unwrap_or_else(|_| unreachable!());
        let token = keys
            .sign(&Claims {
                sub: "ann".into(),
                exp: 4_102_444_800,
            })
            .unwrap_or_else(|_| unreachable!());
        let client = ApiRouter::new()
            .get("/me", me)
            .pinned()
            .test_client(AppState { jwt: keys });
        let ok = client.get("/me").bearer(&token).send().await;
        assert_eq!(ok.json::<String>(), "ann");
        let denied = client.get("/me").send().await;
        assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn a_path_no_route_matches_is_not_checked_against_a_shorter_template() {
    async fn by_id_201(Path(id): Path<u32>) -> Status<201, Json<u32>> {
        Status(Json(id))
    }
    let client = ApiRouter::new()
        .get("/n/{id}", by_id_201)
        .pinned()
        .test_client(());
    assert_eq!(
        client.get("/n/7/extra").send().await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        client.get("/n/7/").send().await.status(),
        StatusCode::NOT_FOUND
    );
}
