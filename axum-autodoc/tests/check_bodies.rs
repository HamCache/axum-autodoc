#![cfg(feature = "check-bodies")]
#![allow(clippy::expect_used)]

use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum_autodoc::{ApiRouter, Documented, TestClient};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

#[derive(Serialize, JsonSchema)]
struct User {
    id: u32,
    name: String,
    nick: Option<String>,
}

async fn ann(Path(id): Path<u32>) -> Json<User> {
    Json(User {
        id,
        name: "Ann".to_string(),
        nick: None,
    })
}

async fn wrong(Path(_id): Path<u32>) -> Documented<Response, Json<User>> {
    Documented::new(Json(json!({ "nope": "wrong" })).into_response())
}

fn client() -> TestClient {
    ApiRouter::new()
        .get("/users/{id}", ann)
        .get("/wrong/{id}", wrong)
        .test_client(())
}

#[tokio::test]
async fn a_body_that_matches_its_schema_passes() {
    let client = client().check_bodies();

    for id in ["1", "2"] {
        let response = client.get(&format!("/users/{id}")).send().await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn a_client_that_does_not_ask_for_it_checks_no_body() {
    let response = client().get("/wrong/1").send().await;

    assert_eq!(response.text(), r#"{"nope":"wrong"}"#);
}

#[tokio::test]
async fn an_unchecked_client_checks_no_body_in_either_order() {
    for client in [
        client().check_bodies().unchecked(),
        client().unchecked().check_bodies(),
    ] {
        let response = client.get("/wrong/1").send().await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[cfg(autodoc_disabled)]
#[tokio::test]
async fn the_disabled_build_has_no_schema_to_check_against() {
    let response = client().check_bodies().get("/wrong/1").send().await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[cfg(not(autodoc_disabled))]
mod documented {
    use super::*;
    use axum::http::Method;
    use axum::http::header::CONTENT_TYPE;
    use axum_autodoc::openapi::Json as Schema;
    use axum_autodoc::{Detail, DocContext, DocOutput, OpenApi, OpenApiVersion};
    use serde_json::Value;
    use std::future::{Ready, ready};
    use std::marker::PhantomData;

    async fn failure(client: &TestClient, method: Method, path: &str) -> String {
        let request = client.request(method, path);
        let panic = tokio::spawn(async move { request.send().await.status() })
            .await
            .expect_err("the body does not match, so send panics")
            .into_panic();
        *panic.downcast::<String>().expect("a formatted message")
    }

    #[tokio::test]
    async fn a_body_that_does_not_match_names_the_route_the_places_and_the_body() {
        let client = client().check_bodies();

        let message = failure(&client, Method::GET, "/wrong/7?full=1").await;

        assert_eq!(
            message,
            "response body of GET /wrong/7 does not match the schema documented for status 200, \
             application/json:\n  \
             at the root: \"id\" is a required property\n  \
             at the root: \"name\" is a required property\n  \
             at the root: \"nick\" is a required property\n\
             body: {\"nope\":\"wrong\"}"
        );
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Tree {
        name: String,
        children: Vec<Tree>,
    }

    async fn tree() -> Documented<Response, Json<Tree>> {
        let leaf = json!({ "name": 3, "children": [] });
        let body = json!({ "name": "a", "children": [{ "name": "b", "children": [leaf] }] });
        Documented::new(Json(body).into_response())
    }

    #[tokio::test]
    async fn a_type_that_refers_to_itself_is_checked_at_every_depth() {
        let client = ApiRouter::new()
            .get("/tree", tree)
            .test_client(())
            .check_bodies();

        let message = failure(&client, Method::GET, "/tree").await;

        assert!(
            message.contains("at /children/0/children/0/name: 3 is not of type \"string\""),
            "{message}"
        );
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Team {
        lead: User,
    }

    async fn teams() -> Documented<Response, Json<Vec<Team>>> {
        let lead = json!({ "id": "one", "name": "Ann", "nick": null });
        Documented::new(Json(json!([{ "lead": lead }])).into_response())
    }

    #[tokio::test]
    async fn a_type_inside_another_type_is_checked() {
        let client = ApiRouter::new()
            .get("/teams", teams)
            .test_client(())
            .check_bodies();

        let message = failure(&client, Method::GET, "/teams").await;

        assert!(
            message.contains("at /0/lead/id: \"one\" is not of type \"integer\""),
            "{message}"
        );
    }

    struct Answer<B>(Response, PhantomData<B>);

    trait Documents {
        fn describe(cx: &mut DocContext<'_>);
    }

    impl<B> IntoResponse for Answer<B> {
        fn into_response(self) -> Response {
            self.0
        }
    }

    impl<B: Documents> DocOutput for Answer<B> {
        fn describe(cx: &mut DocContext<'_>) {
            B::describe(cx);
        }
    }

    struct TextAndProblem;

    impl Documents for TextAndProblem {
        fn describe(cx: &mut DocContext<'_>) {
            cx.content_response::<String>(200, "text/plain");
            cx.content_response::<User>(400, "application/problem+json");
            cx.content_response::<u32>(0, "application/json");
        }
    }

    fn answering(status: StatusCode, media: &'static str, body: &'static str) -> TestClient {
        ApiRouter::new()
            .get("/answer", move || async move {
                Answer(
                    (status, [(CONTENT_TYPE, media)], body).into_response(),
                    PhantomData::<TextAndProblem>,
                )
            })
            .test_client(())
            .check_bodies()
    }

    #[tokio::test]
    async fn a_json_type_with_a_suffix_and_parameters_is_checked() {
        let client = answering(
            StatusCode::BAD_REQUEST,
            "Application/Problem+JSON; charset=utf-8",
            "{}",
        );

        let message = failure(&client, Method::GET, "/answer").await;

        assert!(
            message.contains("status 400, application/problem+json"),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_status_without_an_entry_uses_the_default_response() {
        let good = answering(StatusCode::CONFLICT, "application/json", "7");
        assert_eq!(good.get("/answer").send().await.text(), "7");

        let bad = answering(StatusCode::CONFLICT, "application/json", "\"x\"");
        let message = failure(&bad, Method::GET, "/answer").await;
        assert!(
            message.contains("documented for the default response, application/json"),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_media_type_the_status_does_not_document_is_not_checked() {
        for (status, media, body) in [
            (StatusCode::OK, "application/json", "\"x\""),
            (StatusCode::OK, "text/plain", "x"),
            (StatusCode::BAD_REQUEST, "application/json", "\"x\""),
        ] {
            let response = answering(status, media, body).get("/answer").send().await;
            assert_eq!(response.status(), status, "{media}");
        }
    }

    #[tokio::test]
    async fn a_body_that_is_not_json_fails() {
        for (body, shown) in [("{oops", "{oops"), ("", "(empty)")] {
            let client = answering(StatusCode::CONFLICT, "application/json", body);

            let message = failure(&client, Method::GET, "/answer").await;

            assert!(message.contains("is not JSON: "), "{message}");
            assert!(message.ends_with(&format!("body: {shown}")), "{message}");
        }
    }

    #[tokio::test]
    async fn an_empty_body_that_http_asks_for_is_not_checked() {
        let not_modified = answering(StatusCode::NOT_MODIFIED, "application/json", "");
        let response = not_modified.get("/answer").send().await;
        assert_eq!(response.status(), StatusCode::NOT_MODIFIED);

        let response = client().check_bodies().head("/wrong/1").send().await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn the_schema_is_the_same_under_every_openapi_version() {
        for version in [
            OpenApiVersion::V3_0,
            OpenApiVersion::V3_1,
            OpenApiVersion::V3_2,
        ] {
            let client = ApiRouter::new()
                .openapi(OpenApi::new().spec_version(version))
                .get("/users/{id}", ann)
                .get("/wrong/{id}", wrong)
                .test_client(())
                .check_bodies();

            let response = client.get("/users/1").send().await;
            assert_eq!(response.json::<Value>()["nick"], json!(null));
            let message = failure(&client, Method::GET, "/wrong/1").await;
            assert!(
                message.contains("\"id\" is a required property"),
                "{message}"
            );
        }
    }

    #[tokio::test]
    async fn a_route_of_a_nested_router_is_checked() {
        let client = ApiRouter::new()
            .nest("/v1", ApiRouter::new().get("/wrong/{id}", wrong))
            .test_client(())
            .check_bodies();

        let message = failure(&client, Method::GET, "/v1/wrong/1").await;

        assert!(message.contains("body of GET /v1/wrong/1 "), "{message}");
    }

    #[tokio::test]
    async fn a_hidden_route_is_not_checked() {
        let client = ApiRouter::new()
            .get("/wrong/{id}", wrong)
            .detail(&Detail::new().hide())
            .test_client(())
            .check_bodies();

        let response = client.get("/wrong/1").send().await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    struct Raw<const EXTERNAL: bool>;

    impl<const EXTERNAL: bool> Documents for Raw<EXTERNAL> {
        fn describe(cx: &mut DocContext<'_>) {
            let schema = if EXTERNAL {
                Schema::object([("$ref", Schema::string("https://example.com/user.json"))])
            } else {
                Schema::object([("pattern", Schema::string("("))])
            };
            cx.raw_response(200, "application/json", schema);
        }
    }

    async fn raw<const EXTERNAL: bool>() -> Answer<Raw<EXTERNAL>> {
        Answer(Json("x").into_response(), PhantomData)
    }

    #[tokio::test]
    async fn a_schema_that_cannot_be_read_fails_only_the_route_that_has_it() {
        let client = ApiRouter::new()
            .get("/external", raw::<true>)
            .get("/pattern", raw::<false>)
            .get("/users/{id}", ann)
            .test_client(())
            .check_bodies();

        assert_eq!(client.get("/users/1").send().await.status(), StatusCode::OK);
        for path in ["/external", "/pattern"] {
            let message = failure(&client, Method::GET, path).await;
            assert!(
                message.starts_with(&format!(
                    "cannot check the response body of GET {path}: the schema documented for \
                     status 200, application/json cannot be read: "
                )),
                "{message}"
            );
        }
    }

    #[derive(JsonSchema)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code)]
    struct Closed {
        id: u32,
    }

    async fn extra<T: JsonSchema>() -> Documented<Response, Json<T>> {
        let body = json!({ "id": 1, "name": "Ann", "nick": null, "extra": true });
        Documented::new(Json(body).into_response())
    }

    #[tokio::test]
    async fn a_field_the_schema_does_not_name_fails_only_when_the_type_denies_it() {
        let client = ApiRouter::new()
            .get("/open", extra::<User>)
            .get("/closed", extra::<Closed>)
            .test_client(())
            .check_bodies();

        assert_eq!(client.get("/open").send().await.status(), StatusCode::OK);
        let message = failure(&client, Method::GET, "/closed").await;
        assert!(
            message.contains("Additional properties are not allowed"),
            "{message}"
        );
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Contact {
        #[schemars(email)]
        email: String,
        #[schemars(length(min = 3))]
        code: String,
    }

    #[tokio::test]
    async fn a_length_is_checked_and_a_format_is_not() {
        async fn contact(Path(code): Path<String>) -> Documented<Response, Json<Contact>> {
            Documented::new(Json(json!({ "email": "nobody", "code": code })).into_response())
        }
        let client = ApiRouter::new()
            .get("/contact/{code}", contact)
            .test_client(())
            .check_bodies();

        let response = client.get("/contact/abc").send().await;
        assert_eq!(response.status(), StatusCode::OK);
        let message = failure(&client, Method::GET, "/contact/ab").await;
        assert!(message.contains("at /code: "), "{message}");
        assert!(!message.contains("at /email: "), "{message}");
    }

    async fn many() -> Documented<Response, Json<Vec<u32>>> {
        Documented::new(Json(vec!["wrong"; 500]).into_response())
    }

    #[tokio::test]
    async fn a_long_list_of_failures_and_a_long_body_are_cut() {
        let client = ApiRouter::new()
            .get("/many", many)
            .test_client(())
            .check_bodies();

        let message = failure(&client, Method::GET, "/many").await;

        assert!(message.contains("at /9: "), "{message}");
        assert!(!message.contains("at /10: "), "{message}");
        assert!(message.contains("\n  and 490 more\n"), "{message}");
        assert!(message.ends_with("... (4001 bytes)"), "{message}");
        assert!(message.len() < 2_000, "{}", message.len());
    }
    #[tokio::test]
    async fn a_long_body_is_cut_between_two_letters() {
        async fn thai() -> Documented<Response, Json<u32>> {
            Documented::new(Json("ก".repeat(400)).into_response())
        }
        let client = ApiRouter::new()
            .get("/thai", thai)
            .test_client(())
            .check_bodies();

        let message = failure(&client, Method::GET, "/thai").await;

        assert!(message.ends_with("ก... (1202 bytes)"), "{message}");
    }
    fn sends<T: JsonSchema>(body: Value) -> Ready<Documented<Response, Json<T>>> {
        ready(Documented::new(Json(body).into_response()))
    }

    async fn sent_as<T: JsonSchema + Send + 'static>(body: Value) -> String {
        let client = ApiRouter::new()
            .get("/x", move || sends::<T>(body.clone()))
            .test_client(())
            .check_bodies();
        failure(&client, Method::GET, "/x").await
    }

    #[derive(JsonSchema)]
    #[schemars(rename = "Page of <{T}>/ก~")]
    #[allow(dead_code)]
    struct Page<T> {
        items: Vec<T>,
    }

    #[tokio::test]
    async fn a_component_name_that_a_reference_encodes_is_found() {
        let client = ApiRouter::new()
            .get("/x", || {
                sends::<Page<User>>(json!({ "items": [{ "id": 1, "name": "Ann", "nick": null }] }))
            })
            .test_client(())
            .check_bodies();
        assert_eq!(client.get("/x").send().await.status(), StatusCode::OK);

        let message = sent_as::<Page<User>>(json!({ "items": [1] })).await;
        assert!(
            message.contains("at /items/0: 1 is not of type"),
            "{message}"
        );
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Brief {
        id: u32,
    }

    async fn brief_or_full(
        Path(id): Path<String>,
    ) -> Documented<Response, Result<Json<Brief>, Json<User>>> {
        let id = id.parse::<u32>().map_or_else(|_| json!(id), |id| json!(id));
        Documented::new(Json(json!({ "id": id, "name": "Ann", "nick": null })).into_response())
    }

    #[tokio::test]
    async fn a_body_that_fits_two_documented_types_passes() {
        let client = ApiRouter::new()
            .get("/either/{id}", brief_or_full)
            .test_client(())
            .check_bodies();

        assert_eq!(
            client.get("/either/1").send().await.status(),
            StatusCode::OK
        );
        let message = failure(&client, Method::GET, "/either/one").await;
        assert!(message.contains("\n  at "), "{message}");
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Address {
        zip: String,
    }

    #[derive(JsonSchema)]
    #[serde(tag = "kind", rename_all = "lowercase")]
    #[allow(dead_code)]
    enum Reach {
        Home { address: Option<Address> },
        Phone { number: u32, country: String },
    }

    #[tokio::test]
    async fn a_failure_inside_an_option_or_an_enum_names_the_inner_place() {
        let home = json!({ "kind": "home", "address": { "zip": 10110 } });

        let message = sent_as::<Reach>(home).await;

        assert!(
            message.contains("\n  at /address/zip: 10110 is not of type \"string\"\nbody"),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_long_wrong_value_keeps_its_reason() {
        let message =
            sent_as::<Contact>(json!({ "email": ["x".repeat(400)], "code": "abc" })).await;

        assert!(
            message.contains("at /email: value is not of type \"string\"\n"),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_compressed_body_is_not_checked() {
        async fn zipped(Path(encoding): Path<String>) -> Documented<Response, Json<User>> {
            let headers = [
                ("content-type", "application/json".to_string()),
                ("content-encoding", encoding),
            ];
            Documented::new((headers, "\u{1f}").into_response())
        }
        let client = ApiRouter::new()
            .get("/zipped/{encoding}", zipped)
            .test_client(())
            .check_bodies();

        assert_eq!(
            client.get("/zipped/gzip").send().await.status(),
            StatusCode::OK
        );
        let message = failure(&client, Method::GET, "/zipped/identity").await;
        assert!(message.contains("is not JSON"), "{message}");
    }
    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Sparse {
        #[serde(skip_serializing_if = "Option::is_none")]
        nick: Option<String>,
    }

    #[tokio::test]
    async fn an_option_may_be_left_out_only_when_serde_leaves_it_out() {
        let client = ApiRouter::new()
            .get("/sparse", || sends::<Sparse>(json!({})))
            .test_client(())
            .check_bodies();
        assert_eq!(client.get("/sparse").send().await.status(), StatusCode::OK);

        let message = sent_as::<User>(json!({ "id": 1, "name": "Ann" })).await;
        assert!(
            message.contains("\"nick\" is a required property"),
            "{message}"
        );
    }
    #[derive(JsonSchema)]
    #[serde(tag = "kind", rename_all = "lowercase")]
    #[allow(dead_code)]
    enum Kind {
        A,
        B { size: u32 },
    }

    #[derive(JsonSchema)]
    #[schemars(inline)]
    #[allow(dead_code)]
    struct Event {
        id: u32,
        #[serde(flatten)]
        kind: Kind,
    }

    #[tokio::test]
    async fn the_fields_beside_a_flattened_enum_are_checked() {
        let message = sent_as::<Event>(json!({ "kind": "a" })).await;
        assert!(
            message.contains("\"id\" is a required property"),
            "{message}"
        );
    }

    struct Versioned(&'static str, Value);

    impl IntoResponse for Versioned {
        fn into_response(self) -> Response {
            ([(CONTENT_TYPE, self.0)], self.1.to_string()).into_response()
        }
    }

    impl DocOutput for Versioned {
        fn describe(cx: &mut DocContext<'_>) {
            cx.content_response::<Brief>(200, "application/json; v=1");
            cx.content_response::<Address>(200, "application/json; v=2");
        }
    }

    #[tokio::test]
    async fn a_media_type_parameter_chooses_between_two_schemas() {
        async fn versioned(Path((version, body)): Path<(u8, u8)>) -> Versioned {
            let media = match version {
                1 => "application/json;v=1",
                2 => "application/json; V=2",
                _ => "application/json",
            };
            let body = match body {
                1 => json!({ "id": 1 }),
                2 => json!({ "zip": "10110" }),
                _ => json!({}),
            };
            Versioned(media, body)
        }
        let client = ApiRouter::new()
            .get("/v/{version}/{body}", versioned)
            .test_client(())
            .check_bodies();

        for path in ["/v/1/1", "/v/2/2", "/v/0/1", "/v/0/2"] {
            let status = client.get(path).send().await.status();
            assert_eq!(status, StatusCode::OK, "{path}");
        }
        for path in ["/v/1/2", "/v/2/1", "/v/0/0"] {
            failure(&client, Method::GET, path).await;
        }
    }
}
