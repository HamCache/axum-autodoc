#![allow(clippy::unwrap_used)]

mod common;

use axum::http::StatusCode;
use axum_autodoc::{ApiRouter, Detail, OpenApi, SecurityScheme};
use common::get;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Address {
    city: String,
}

#[derive(Serialize, JsonSchema)]
struct UserCreated {
    id: u32,
    #[serde(default)]
    nickname: Option<String>,
    address: Address,
}

#[derive(Serialize, JsonSchema)]
struct OrderPaid {
    order: u32,
}

async fn health() -> &'static str {
    "ok"
}

fn api() -> ApiRouter {
    ApiRouter::new()
        .openapi(
            OpenApi::new()
                .title("Shop")
                .security_scheme("bearer", SecurityScheme::bearer_jwt()),
        )
        .get("/health", health)
        .webhook::<UserCreated>(
            "user.created",
            Detail::new()
                .summary("A user signed up")
                .tag("Events")
                .request_example("ann", serde_json::json!({ "id": 1 })),
        )
}

#[tokio::test]
async fn a_webhook_is_not_served() {
    let app = api().try_finish(()).unwrap();

    assert_eq!(get(&app, "/health").await.status, StatusCode::OK);
    for path in ["/", "/user.created"] {
        let reply = common::post_json(&app, path, "{}").await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[cfg(autodoc_disabled)]
#[test]
fn the_disabled_build_takes_a_repeated_webhook() {
    let router = api().webhook::<OrderPaid>("user.created", Detail::new());
    assert!(router.try_finish(()).is_ok());
}

#[cfg(not(autodoc_disabled))]
mod documented {
    use super::*;
    use axum_autodoc::error::FinishError;
    use axum_autodoc::{Method, OpenApiVersion};
    use common::{document, document_written_as};
    use serde_json::{Value, json};

    fn json_of<S: Clone + Send + Sync + 'static>(router: &ApiRouter<S>) -> Value {
        serde_json::to_value(document(router)).unwrap()
    }

    fn names(document: &Value) -> Vec<&str> {
        document["webhooks"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect()
    }

    #[test]
    fn a_webhook_is_a_post_with_the_payload_as_its_body() {
        let document = json_of(&api());

        assert_eq!(
            document["webhooks"]["user.created"],
            json!({
                "post": {
                    "summary": "A user signed up",
                    "tags": ["Events"],
                    "operationId": "userCreated",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/UserCreated" },
                                "examples": { "ann": { "value": { "id": 1 } } },
                            },
                        },
                    },
                    "responses": { "200": { "description": "OK" } },
                },
            })
        );
        let schemas = &document["components"]["schemas"];
        assert_eq!(
            schemas["UserCreated"]["required"],
            json!(["id", "nickname", "address"]),
            "the schema is the one the payload serializes to"
        );
        assert!(schemas["Address"].is_object());
        assert_eq!(document["tags"], json!([{ "name": "Events" }]));
        assert_eq!(document["paths"]["/health"]["get"]["security"], json!([]));
        assert_eq!(document["paths"].as_object().unwrap().len(), 1);
    }

    #[test]
    fn only_3_1_and_3_2_have_the_field() {
        for (version, written) in [("3.2.0", true), ("3.1.0", true), ("3.0.3", false)] {
            let document = serde_json::to_value(document_written_as(&api(), version)).unwrap();
            assert_eq!(document.get("webhooks").is_some(), written, "{version}");
            assert!(document["components"]["schemas"]["UserCreated"].is_object());
        }
        let router = api().openapi(OpenApi::new().spec_version(OpenApiVersion::V3_0));
        assert!(router.document().webhooks.contains_key("user.created"));
    }

    #[test]
    fn a_document_without_webhooks_has_no_field() {
        let document = json_of(&ApiRouter::<()>::new().get("/health", health));
        assert!(document.get("webhooks").is_none());
    }

    #[test]
    fn declared_answers_replace_the_default_one() {
        let document = json_of(
            &ApiRouter::<()>::new()
                .webhook::<UserCreated>(
                    "in the call",
                    Detail::new()
                        .response(204, "Received")
                        .response(410, "Stop"),
                )
                .webhook::<UserCreated>("chained", Detail::new())
                .detail(&Detail::new().response(202, "Queued").deprecated()),
        );

        assert_eq!(
            document["webhooks"]["in the call"]["post"]["responses"],
            json!({ "204": { "description": "Received" }, "410": { "description": "Stop" } })
        );
        let chained = &document["webhooks"]["chained"]["post"];
        assert_eq!(
            chained["responses"],
            json!({ "202": { "description": "Queued" } })
        );
        assert_eq!(chained["deprecated"], true);
        assert!(document["webhooks"]["in the call"]["post"]["deprecated"].is_null());
    }

    #[test]
    fn security_is_only_what_the_webhook_declares() {
        let router = ApiRouter::<()>::new()
            .openapi(OpenApi::new().security_scheme("bearer", SecurityScheme::bearer_jwt()))
            .guard(Detail::new().security("bearer").response(401, "No token"))
            .get("/orders", health)
            .webhook::<OrderPaid>("open", Detail::new())
            .webhook::<OrderPaid>("signed", Detail::new().security("bearer"));

        let document = json_of(&router);

        assert!(document["webhooks"]["open"]["post"]["security"].is_null());
        assert!(document["webhooks"]["open"]["post"]["responses"]["401"].is_null());
        assert_eq!(
            document["webhooks"]["signed"]["post"]["security"],
            json!([{ "bearer": [] }])
        );
        assert_eq!(
            document["paths"]["/orders"]["get"]["security"],
            json!([{ "bearer": [] }])
        );
    }

    #[test]
    fn composition_keeps_the_name_and_adds_tags_only() {
        let orders = || {
            ApiRouter::<()>::new()
                .get("/", health)
                .webhook::<OrderPaid>("order.paid", Detail::new())
        };
        let guard = || Detail::new().response(401, "No token");
        let flat = ApiRouter::<()>::new().group("/orders", |group| {
            group
                .tag("Orders")
                .guard(guard())
                .get("/", health)
                .webhook::<OrderPaid>("order.paid", Detail::new())
        });
        let nested = ApiRouter::<()>::new()
            .tag("Orders")
            .guard(guard())
            .nest("/orders", orders());
        let twice = ApiRouter::<()>::new()
            .tag("Orders")
            .guard(guard())
            .merge(ApiRouter::new().nest("/orders", orders()));

        let expected = json_of(&flat);

        assert_eq!(names(&expected), ["order.paid"]);
        let webhook = &expected["webhooks"]["order.paid"]["post"];
        assert_eq!(webhook["tags"], json!(["Orders"]));
        assert_eq!(
            webhook["responses"],
            json!({ "200": { "description": "OK" } })
        );
        assert_eq!(json_of(&nested), expected);
        assert_eq!(json_of(&twice), expected);
    }

    #[test]
    fn a_detail_after_a_group_nest_or_merge_reaches_the_routes_only() {
        let events = || {
            ApiRouter::<()>::new()
                .get("/health", health)
                .webhook::<OrderPaid>("order.paid", Detail::new())
        };
        let detail = Detail::new().summary("Changed");
        for router in [
            ApiRouter::new().merge(events()).detail(&detail),
            ApiRouter::new().nest("/v1", events()).detail(&detail),
            ApiRouter::new()
                .group("/v1", |group| group.merge(events()))
                .detail(&detail),
        ] {
            let document = router.document();
            let (_, _, route) = document.operations().next().unwrap();
            assert_eq!(route.summary.as_deref(), Some("Changed"));
            let webhook = &document.webhooks["order.paid"][&Method::Post];
            assert_eq!(webhook.summary.as_deref(), Some("Order paid"));
        }
    }

    #[test]
    fn schemas_that_collide_across_routers_are_renamed_in_webhooks_too() {
        mod other {
            #[derive(serde::Serialize, schemars::JsonSchema)]
            pub struct OrderPaid {
                pub total: f64,
            }
        }
        let router = ApiRouter::<()>::new()
            .webhook::<OrderPaid>("first", Detail::new())
            .merge(ApiRouter::new().webhook::<other::OrderPaid>("second", Detail::new()));

        let document = json_of(&router);

        let schema = |name: &str| {
            document["webhooks"][name]["post"]["requestBody"]["content"]["application/json"]
                ["schema"]["$ref"]
                .clone()
        };
        assert_eq!(schema("first"), "#/components/schemas/OrderPaid");
        assert_eq!(schema("second"), "#/components/schemas/OrderPaid2");
        assert!(document["components"]["schemas"]["OrderPaid2"]["properties"]["total"].is_object());
    }

    #[test]
    fn tags_and_hide_leave_a_webhook_out_and_route_filters_do_not() {
        let router = |openapi: OpenApi| {
            ApiRouter::<()>::new()
                .openapi(openapi)
                .webhook::<UserCreated>("internal", Detail::new().tag("Internal"))
                .webhook::<OrderPaid>("hidden", Detail::new().hide())
                .tag("Public")
                .webhook::<Address>("public", Detail::new())
        };

        let document = json_of(&router(OpenApi::new().exclude_tags(["Internal"])));
        assert_eq!(names(&document), ["public"]);
        let schemas = document["components"]["schemas"].as_object().unwrap();
        assert_eq!(schemas.keys().collect::<Vec<_>>(), ["Address"]);

        let document = json_of(&router(
            OpenApi::new()
                .exclude_methods(["POST"])
                .exclude_paths(["*"]),
        ));
        assert_eq!(names(&document), ["internal", "public"]);
    }

    #[test]
    fn operation_ids_are_unique_and_a_route_keeps_its_own() {
        #[allow(non_snake_case)]
        async fn userCreated() -> &'static str {
            "a route"
        }
        let router = ApiRouter::<()>::new()
            .webhook::<UserCreated>("user.created", Detail::new())
            .webhook::<UserCreated>("userCreated", Detail::new())
            .webhook::<UserCreated>("named", Detail::new().operation_id("onNamed"))
            .webhook::<UserCreated>("order.paid", Detail::new().operation_id("userCreated"))
            .get("/created", userCreated);

        let document = json_of(&router);

        let id = |name: &str| document["webhooks"][name]["post"]["operationId"].clone();
        assert_eq!(
            document["paths"]["/created"]["get"]["operationId"],
            "userCreated"
        );
        assert_eq!(id("user.created"), "userCreated2");
        assert_eq!(id("userCreated"), "userCreated3");
        assert_eq!(id("named"), "onNamed");
        assert_eq!(id("order.paid"), "orderPaid");
        let summary = |name: &str| document["webhooks"][name]["post"]["summary"].clone();
        assert_eq!(summary("user.created"), "User created");
        assert_eq!(summary("userCreated"), "User created");
        assert_eq!(summary("named"), "Named");
    }

    #[test]
    fn an_id_given_to_a_webhook_is_not_taken_by_an_earlier_one() {
        let document = ApiRouter::<()>::new()
            .webhook::<OrderPaid>("order.paid", Detail::new())
            .webhook::<OrderPaid>("named", Detail::new().operation_id("orderPaid"))
            .document();

        let id = |name: &str| document.webhooks[name][&Method::Post].operation_id.clone();
        assert_eq!(id("order.paid").as_deref(), Some("orderPaid2"));
        assert_eq!(id("named").as_deref(), Some("orderPaid"));
    }

    #[tokio::test]
    async fn a_repeated_name_is_an_error_and_the_first_one_is_documented() {
        let flat = || {
            ApiRouter::<()>::new()
                .get("/health", health)
                .webhook::<UserCreated>("event", Detail::new())
                .webhook::<OrderPaid>("event", Detail::new())
        };
        let merged = ApiRouter::<()>::new()
            .webhook::<UserCreated>("event", Detail::new())
            .nest(
                "/v1",
                ApiRouter::new().webhook::<OrderPaid>("event", Detail::new()),
            );

        for router in [flat(), merged] {
            let error = router.try_finish(()).unwrap_err();
            assert!(
                matches!(&error, FinishError::WebhookConflict { name } if name == "event"),
                "{error}"
            );
            assert_eq!(
                error.to_string(),
                "webhook event is declared more than once"
            );
        }
        let app = flat().finish(());
        let served = get(&app, "/openapi/json").await.json();
        assert_eq!(
            served["webhooks"]["event"]["post"]["requestBody"]["content"]["application/json"]["schema"]
                ["$ref"],
            "#/components/schemas/UserCreated"
        );
        assert_eq!(get(&app, "/health").await.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn a_webhook_does_not_claim_a_path() {
        let app = ApiRouter::<()>::new()
            .openapi(OpenApi::new().path("/"))
            .webhook::<OrderPaid>("/openapi", Detail::new())
            .try_finish(())
            .unwrap();
        assert_eq!(get(&app, "/").await.status, StatusCode::OK);
    }

    #[cfg(feature = "ts")]
    #[test]
    fn the_client_exports_the_payload_type_and_no_call() {
        let client = axum_autodoc::typescript_client(&document(&api()));

        assert!(client.contains("export type UserCreated = {"), "{client}");
        assert!(client.contains("export type Address = {"), "{client}");
        assert!(!client.contains("user.created"), "{client}");
        assert!(!client.contains("userCreated"), "{client}");
        assert!(!client.contains("A user signed up"), "{client}");
    }

    #[cfg(feature = "test-client")]
    #[tokio::test]
    async fn the_test_client_ignores_webhooks() {
        use axum::routing::post;
        let client = ApiRouter::<()>::new()
            .webhook::<OrderPaid>("order.paid", Detail::new())
            .map_router(|router| {
                router
                    .route("/", post(|| async { StatusCode::IM_A_TEAPOT }))
                    .route("/order.paid", post(|| async { StatusCode::IM_A_TEAPOT }))
            })
            .test_client(());

        for path in ["/", "/order.paid"] {
            assert_eq!(
                client.post(path).send().await.status(),
                StatusCode::IM_A_TEAPOT
            );
        }
    }
}
