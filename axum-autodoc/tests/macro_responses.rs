#![cfg(not(autodoc_disabled))]
#![allow(clippy::expect_used)]

mod common;

use axum_autodoc::{ApiRouter, DocContext, DocOutput, Documented};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize, JsonSchema)]
struct Limit {
    retry_after: u32,
}

fn document_of(router: &ApiRouter<()>) -> Value {
    serde_json::to_value(router.document()).expect("document serializes")
}

struct SlowDown;

impl DocOutput for SlowDown {
    fn describe(cx: &mut DocContext<'_>) {
        cx.json_response::<Limit>(429, "slow down");
    }
}

async fn wrapped() -> Documented<&'static str, SlowDown> {
    Documented::new("hello")
}

#[test]
fn documented_wrapper_documents_without_macros() {
    let router = ApiRouter::<()>::new().get("/wrapped", wrapped);

    let document = document_of(&router);

    assert_eq!(
        document["paths"]["/wrapped"]["get"]["responses"]["429"],
        json!({
            "description": "slow down",
            "content": {
                "application/json": {"schema": {"$ref": "#/components/schemas/Limit"}}
            }
        })
    );
}

#[cfg(feature = "macros")]
mod with_macros {
    use super::*;
    use axum::response::IntoResponse;
    use axum::Json;
    use axum_autodoc::{api, DocError};
    use common::get;

    #[derive(Serialize, JsonSchema)]
    struct User {
        name: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct ErrorBody {
        message: String,
    }

    #[api(response(200, "ok", body = Json<User>))]
    async fn found() -> impl IntoResponse {
        Json(User {
            name: "ann".to_string(),
        })
    }

    #[tokio::test]
    async fn impl_into_response_documented_from_api_responses() {
        let router = ApiRouter::<()>::new().get("/found", found);

        let document = document_of(&router);
        let reply = get(&router.finish(()), "/found").await;

        assert_eq!(
            document["paths"]["/found"]["get"]["responses"]["200"],
            json!({
                "description": "ok",
                "content": {
                    "application/json": {"schema": {"$ref": "#/components/schemas/User"}}
                }
            })
        );
        assert_eq!(reply.json(), json!({"name": "ann"}));
    }

    #[derive(Debug, DocError)]
    #[doc_error(body = ErrorBody)]
    #[allow(dead_code)]
    enum LookupError {
        /// not found
        #[doc_error(status = 404)]
        Missing,
        /// already exists
        #[doc_error(status = 409)]
        Exists,
    }

    impl IntoResponse for LookupError {
        fn into_response(self) -> axum::response::Response {
            axum::http::StatusCode::NOT_FOUND.into_response()
        }
    }

    async fn lookup() -> Result<Json<User>, LookupError> {
        Err(LookupError::Missing)
    }

    #[test]
    fn doc_error_derive_documents_each_status_with_the_shared_body() {
        let router = ApiRouter::<()>::new().get("/lookup", lookup);

        let document = document_of(&router);
        let responses = &document["paths"]["/lookup"]["get"]["responses"];

        assert_eq!(
            responses["404"],
            json!({
                "description": "not found",
                "content": {
                    "application/json": {"schema": {"$ref": "#/components/schemas/ErrorBody"}}
                }
            })
        );
        assert_eq!(responses["409"]["description"], "already exists");
        assert_eq!(
            responses["409"]["content"]["application/json"]["schema"],
            json!({"$ref": "#/components/schemas/ErrorBody"})
        );
        assert!(responses["200"]["content"]["application/json"].is_object());
    }

    #[api(response(429, "slow down", body = Json<Limit>))]
    async fn limited() -> Json<User> {
        Json(User {
            name: "ann".to_string(),
        })
    }

    #[test]
    fn api_response_with_body_documents_the_schema() {
        let router = ApiRouter::<()>::new().get("/limited", limited);

        let document = document_of(&router);

        assert_eq!(
            document["paths"]["/limited"]["get"]["responses"]["429"],
            json!({
                "description": "slow down",
                "content": {
                    "application/json": {"schema": {"$ref": "#/components/schemas/Limit"}}
                }
            })
        );
        assert_eq!(
            document["components"]["schemas"]["Limit"]["properties"]["retry_after"]["type"],
            "integer"
        );
    }

    #[api(response(200, "ok", header("x-rate-limit", u32)))]
    async fn counted() -> Json<User> {
        Json(User {
            name: "ann".to_string(),
        })
    }

    #[test]
    fn declared_response_header_documented() {
        let router = ApiRouter::<()>::new().get("/counted", counted);

        let document = document_of(&router);

        assert_eq!(
            document["paths"]["/counted"]["get"]["responses"]["200"]["headers"]["x-rate-limit"]
                ["schema"]["type"],
            "integer"
        );
    }

    #[api(
        example("{\"name\": \"small\"}"),
        response(200, "ok", example("ann", "{\"name\": \"ann\"}"))
    )]
    async fn sample(Json(user): Json<User2>) -> Json<User> {
        Json(User { name: user.name })
    }

    #[derive(serde::Deserialize, JsonSchema)]
    struct User2 {
        name: String,
    }

    #[test]
    fn api_examples_reach_the_document() {
        let router = ApiRouter::<()>::new().post("/sample", sample);

        let document = document_of(&router);
        let operation = &document["paths"]["/sample"]["post"];

        assert_eq!(
            operation["requestBody"]["content"]["application/json"]["examples"]["default"],
            json!({"value": {"name": "small"}})
        );
        assert_eq!(
            operation["responses"]["200"]["content"]["application/json"]["examples"]["ann"],
            json!({"value": {"name": "ann"}})
        );
    }
}
