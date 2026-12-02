#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used, clippy::unused_async)]

mod common;

use axum::Json;
use axum::extract::Path;
use axum_autodoc::{ApiRouter, Detail};
use proptest::prelude::*;
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

mod first {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct User {
        pub name: String,
    }

    pub async fn show() -> axum::Json<User> {
        axum::Json(User {
            name: String::new(),
        })
    }
}

mod wrapped_first {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Inner {
        pub name: String,
    }

    #[derive(Serialize, JsonSchema)]
    pub struct Wrapper {
        pub inner: Inner,
    }

    pub async fn show() -> axum::Json<Wrapper> {
        axum::Json(Wrapper {
            inner: Inner {
                name: String::new(),
            },
        })
    }
}

mod wrapped_second {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Inner {
        pub id: u32,
    }

    #[derive(Serialize, JsonSchema)]
    pub struct Wrapper {
        pub inner: Inner,
    }

    pub async fn show() -> axum::Json<Wrapper> {
        axum::Json(Wrapper {
            inner: Inner { id: 0 },
        })
    }
}

mod second {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct User {
        pub id: u32,
    }

    pub async fn show() -> axum::Json<User> {
        axum::Json(User { id: 0 })
    }
}

#[derive(Serialize, JsonSchema)]
struct Note {
    text: String,
}

#[derive(Deserialize, JsonSchema)]
struct Draft {
    text: String,
}

#[derive(Serialize, JsonSchema)]
struct Event {
    kind: String,
}

async fn read_note() -> Json<Note> {
    Json(Note {
        text: String::new(),
    })
}

async fn list_notes() -> Json<Vec<Note>> {
    Json(Vec::new())
}

async fn find_note(Path(id): Path<u32>) -> Json<Note> {
    let _ = id;
    read_note().await
}

async fn note_in_org() -> Json<Note> {
    read_note().await
}

async fn echo_draft(Json(draft): Json<Draft>) -> Json<Note> {
    Json(Note { text: draft.text })
}

async fn ping() -> &'static str {
    "pong"
}

fn document(router: &ApiRouter) -> Value {
    serde_json::to_value(common::document(router)).unwrap()
}

fn unpinned(router: &ApiRouter) -> Value {
    serde_json::to_value(router.document()).unwrap()
}

fn notes() -> ApiRouter {
    ApiRouter::new()
        .get("/{id}", find_note)
        .get("/", list_notes)
}

#[test]
fn nested_router_documents_its_routes_under_the_prefix() {
    let router = ApiRouter::new().nest("/v1", notes());

    let paths = document(&router)["paths"].clone();

    let operation = &paths["/v1/{id}"]["get"];
    assert_eq!(operation["parameters"][0]["name"], "id");
    assert_eq!(operation["parameters"][0]["schema"]["type"], "integer");
    assert!(paths["/v1"].get("get").is_some());
}

#[test]
fn merged_routers_document_like_one_router() {
    let merged = ApiRouter::new()
        .get("/one", read_note)
        .merge(ApiRouter::new().post("/two", echo_draft));
    let grouped = ApiRouter::new()
        .get("/one", read_note)
        .post("/two", echo_draft);

    assert_eq!(document(&merged), document(&grouped));
}

#[test]
fn renames_a_colliding_schema_name_and_rewrites_that_routers_refs() {
    let router = ApiRouter::new()
        .get("/a", first::show)
        .merge(ApiRouter::new().get("/b", second::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["User", "User2"]);
    assert!(schemas["User"]["properties"].get("name").is_some());
    assert!(schemas["User2"]["properties"].get("id").is_some());
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/a"), json!("#/components/schemas/User"));
    assert_eq!(reference("/b"), json!("#/components/schemas/User2"));
}

#[test]
fn renames_a_parent_schema_whose_child_was_renamed() {
    let router = ApiRouter::new()
        .get("/a", wrapped_first::show)
        .merge(ApiRouter::new().get("/b", wrapped_second::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(
        schemas.keys().collect::<Vec<_>>(),
        vec!["Inner", "Inner2", "Wrapper", "Wrapper2"]
    );
    assert_eq!(
        schemas["Wrapper"]["properties"]["inner"]["$ref"],
        "#/components/schemas/Inner"
    );
    assert_eq!(
        schemas["Wrapper2"]["properties"]["inner"]["$ref"],
        "#/components/schemas/Inner2"
    );
}

mod sha_long {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha256 {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha256> {
        axum::Json(Sha256 { hex: String::new() })
    }
}

mod sha_short {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha> {
        axum::Json(Sha { hex: String::new() })
    }
}

#[test]
fn a_distinct_type_keeps_its_own_name_when_merged() {
    let router = ApiRouter::new()
        .get("/long", sha_long::show)
        .merge(ApiRouter::new().get("/short", sha_short::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["Sha", "Sha256"]);
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/long"), json!("#/components/schemas/Sha256"));
    assert_eq!(reference("/short"), json!("#/components/schemas/Sha"));
}

mod flagged {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct User {
        pub active: bool,
    }

    pub async fn show() -> axum::Json<User> {
        axum::Json(User { active: false })
    }
}

#[test]
fn a_name_another_type_of_the_same_router_already_holds_is_skipped_when_renaming() {
    let router = ApiRouter::new().get("/a", flagged::show).merge(
        ApiRouter::new()
            .get("/b", first::show)
            .get("/c", second::show),
    );

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(
        schemas.keys().collect::<Vec<_>>(),
        vec!["User", "User2", "User3"]
    );
    assert!(schemas["User"]["properties"].get("active").is_some());
    assert!(schemas["User2"]["properties"].get("id").is_some());
    assert!(schemas["User3"]["properties"].get("name").is_some());
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/a"), json!("#/components/schemas/User"));
    assert_eq!(reference("/b"), json!("#/components/schemas/User3"));
    assert_eq!(reference("/c"), json!("#/components/schemas/User2"));
}

mod numbered_name {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct User2 {
        pub name: String,
    }

    pub async fn show() -> axum::Json<User2> {
        axum::Json(User2 {
            name: String::new(),
        })
    }
}

#[test]
fn a_type_named_with_digits_is_not_folded_into_an_identical_base_named_type() {
    let router = ApiRouter::new()
        .get("/a", first::show)
        .merge(ApiRouter::new().get("/b", numbered_name::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["User", "User2"]);
}

mod minted_from_bits {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha2 {
        pub bits: u32,
    }

    pub async fn show() -> axum::Json<Sha2> {
        axum::Json(Sha2 { bits: 0 })
    }
}

mod minted_from_hex {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha2 {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha2> {
        axum::Json(Sha2 { hex: String::new() })
    }
}

#[test]
fn a_type_is_not_folded_into_a_name_minted_from_another_type() {
    let router = ApiRouter::new()
        .get("/a", minted_from_bits::show)
        .merge(ApiRouter::new().get("/b", minted_from_hex::show))
        .merge(ApiRouter::new().get("/c", sha_short::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(
        schemas.keys().collect::<Vec<_>>(),
        vec!["Sha", "Sha2", "Sha22"]
    );
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/c"), json!("#/components/schemas/Sha"));
}

mod sha_bits {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha {
        pub bits: u32,
    }

    pub async fn show() -> axum::Json<Sha> {
        axum::Json(Sha { bits: 0 })
    }
}

#[test]
fn a_router_holding_both_sha_and_sha256_keeps_its_own_sha256_beside_a_united_sha() {
    let both = ApiRouter::new()
        .get("/bits", sha_bits::show)
        .get("/long", sha_long::show);
    let router = ApiRouter::new().get("/short", sha_short::show).merge(both);

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(
        schemas.keys().collect::<Vec<_>>(),
        vec!["Sha", "Sha2", "Sha256"]
    );
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/short"), json!("#/components/schemas/Sha"));
    assert_eq!(reference("/bits"), json!("#/components/schemas/Sha2"));
    assert_eq!(reference("/long"), json!("#/components/schemas/Sha256"));
}

mod sha1_named {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha1 {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha1> {
        axum::Json(Sha1 { hex: String::new() })
    }
}

mod sha02_named {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha02 {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha02> {
        axum::Json(Sha02 { hex: String::new() })
    }
}

mod sha3_named {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Sha3 {
        pub hex: String,
    }

    pub async fn show() -> axum::Json<Sha3> {
        axum::Json(Sha3 { hex: String::new() })
    }
}

fn united_with_sha_beside(extra: fn(ApiRouter) -> ApiRouter) -> Value {
    let both = extra(
        ApiRouter::new()
            .get("/bits", sha_bits::show)
            .get("/note", read_note),
    );
    let router = ApiRouter::new().get("/short", sha_short::show).merge(both);
    document(&router)
}

fn schema_names(document: &Value) -> Vec<&String> {
    document["components"]["schemas"]
        .as_object()
        .unwrap()
        .keys()
        .collect()
}

#[test]
fn a_name_ending_in_one_is_not_a_schemars_suffix() {
    let document = united_with_sha_beside(|router| router.get("/one", sha1_named::show));

    assert_eq!(schema_names(&document), vec!["Note", "Sha", "Sha1", "Sha2"]);
}

#[test]
fn a_name_ending_in_zero_then_two_is_not_a_schemars_suffix() {
    let document = united_with_sha_beside(|router| router.get("/zero", sha02_named::show));

    assert_eq!(
        schema_names(&document),
        vec!["Note", "Sha", "Sha02", "Sha2"]
    );
}

#[test]
fn a_name_whose_lower_suffixes_are_missing_is_not_a_schemars_suffix() {
    let document = united_with_sha_beside(|router| router.get("/three", sha3_named::show));

    assert_eq!(schema_names(&document), vec!["Note", "Sha", "Sha2", "Sha3"]);
}

#[test]
fn a_numbered_name_is_not_a_schemars_suffix_when_its_base_is_not_in_its_router() {
    let router = ApiRouter::new().get("/short", sha_short::show).merge(
        ApiRouter::new()
            .get("/hex", minted_from_hex::show)
            .get("/note", read_note),
    );

    let document = document(&router);

    assert_eq!(schema_names(&document), vec!["Note", "Sha", "Sha2"]);
}

#[test]
fn a_user_sha2_beside_its_routers_sha_keeps_its_name() {
    let both = ApiRouter::new()
        .get("/bits", sha_bits::show)
        .get("/two", minted_from_hex::show);
    let router = ApiRouter::new().get("/short", sha_short::show).merge(both);

    let document = document(&router);

    assert_eq!(schema_names(&document), vec!["Sha", "Sha2", "Sha3"]);
    let reference = |path: &str| {
        document["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"]
            .clone()
    };
    assert_eq!(reference("/short"), json!("#/components/schemas/Sha"));
    assert_eq!(reference("/two"), json!("#/components/schemas/Sha2"));
    assert_eq!(reference("/bits"), json!("#/components/schemas/Sha3"));
}

#[test]
fn a_third_router_reuses_an_already_renamed_schema() {
    let router = ApiRouter::new()
        .get("/a", first::show)
        .merge(ApiRouter::new().get("/b", second::show))
        .merge(ApiRouter::new().get("/c", second::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["User", "User2"]);
}

mod tree_named {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Tree {
        pub name: String,
        pub kids: Vec<Tree>,
    }

    pub async fn show() -> axum::Json<Tree> {
        axum::Json(Tree {
            name: String::new(),
            kids: Vec::new(),
        })
    }
}

mod tree_numbered {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Tree {
        pub id: u32,
        pub kids: Vec<Tree>,
    }

    pub async fn show() -> axum::Json<Tree> {
        axum::Json(Tree {
            id: 1,
            kids: Vec::new(),
        })
    }
}

#[test]
fn a_third_router_reuses_a_renamed_self_referencing_schema() {
    let router = ApiRouter::new()
        .get("/a", tree_named::show)
        .merge(ApiRouter::new().get("/b", tree_numbered::show))
        .merge(ApiRouter::new().get("/c", tree_numbered::show));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["Tree", "Tree2"]);
    assert_eq!(
        document["components"]["schemas"]["Tree2"]["properties"]["kids"]["items"]["$ref"],
        "#/components/schemas/Tree2"
    );
    assert_eq!(
        document["paths"]["/c"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
            ["$ref"],
        "#/components/schemas/Tree2"
    );
}

#[test]
fn keeps_one_schema_when_both_routers_define_it_identically() {
    let router = ApiRouter::new()
        .get("/a", read_note)
        .merge(ApiRouter::new().get("/b", list_notes));

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(schemas.keys().collect::<Vec<_>>(), vec!["Note"]);
    assert!(document["paths"].get("/a").is_some());
    assert!(document["paths"].get("/b").is_some());
}

#[test]
fn outer_scope_applies_to_nested_routes() {
    let router = ApiRouter::new()
        .tag("V1")
        .nest("/v1", ApiRouter::new().get("/note", read_note));

    let document = document(&router);

    assert_eq!(document["paths"]["/v1/note"]["get"]["tags"], json!(["V1"]));
}

#[test]
fn nested_routes_keep_their_own_details_beside_the_outer_scope() {
    let inner = ApiRouter::new()
        .get("/note", read_note)
        .detail(&Detail::new().tag("Inner").summary("Own summary"));
    let router = ApiRouter::new().tag("V1").nest("/v1", inner);

    let document = document(&router);

    let operation = &document["paths"]["/v1/note"]["get"];
    assert_eq!(operation["tags"], json!(["V1", "Inner"]));
    assert_eq!(operation["summary"], "Own summary");
}

#[test]
fn outer_guard_applies_to_merged_routes() {
    let router = ApiRouter::new()
        .guard(Detail::new().tag("Guarded"))
        .merge(ApiRouter::new().get("/note", read_note));

    let document = document(&router);

    assert_eq!(
        document["paths"]["/note"]["get"]["tags"],
        json!(["Guarded"])
    );
}

#[test]
fn ignores_the_inner_routers_openapi_config() {
    let inner = ApiRouter::new()
        .openapi(axum_autodoc::OpenApi::new().title("Inner").version("9.9.9"))
        .get("/note", read_note);
    let router = ApiRouter::new()
        .openapi(axum_autodoc::OpenApi::new().title("Outer"))
        .nest("/v1", inner);

    let document = document(&router);

    assert_eq!(document["info"]["title"], "Outer");
    assert!(document["paths"].get("/v1/note").is_some());
}

#[test]
#[should_panic(expected = "Nesting at the root")]
fn nest_at_the_root_panics_as_axum_does() {
    let _ = ApiRouter::<()>::new().nest("/", ApiRouter::new().get("/note", read_note));
}

#[test]
#[should_panic(expected = "Overlapping")]
fn overlapping_nested_route_panics_at_the_call() {
    let _ = ApiRouter::<()>::new()
        .get("/v1/note", read_note)
        .nest("/v1", ApiRouter::new().get("/note", read_note));
}

#[test]
fn prefix_parameter_documented_as_string() {
    let router = ApiRouter::new().nest("/orgs/{org}", ApiRouter::new().get("/note", note_in_org));

    let document = document(&router);

    let parameter = &document["paths"]["/orgs/{org}/note"]["get"]["parameters"][0];
    assert_eq!(parameter["name"], "org");
    assert_eq!(parameter["in"], "path");
    assert_eq!(parameter["required"], true);
    assert_eq!(parameter["schema"]["type"], "string");
}

#[test]
fn model_publishes_an_unreferenced_schema() {
    let router = ApiRouter::new().get("/ping", ping).model::<Event>();

    let document = document(&router);

    assert!(
        document["components"]["schemas"]["Event"]["properties"]
            .get("kind")
            .is_some()
    );
    #[cfg(feature = "ts")]
    assert!(
        axum_autodoc::typescript_client(&common::document(&router)).contains("export type Event")
    );
}

fn mark(schema: &mut Schema) {
    schema.insert("x-marked".to_string(), json!(true));
}

#[derive(Deserialize, JsonSchema)]
#[allow(dead_code)]
struct Payload {
    text: String,
}

async fn take_payload(Json(payload): Json<Payload>) -> &'static str {
    let _ = payload;
    "ok"
}

#[test]
fn schema_settings_apply_to_both_generators() {
    let router = ApiRouter::new()
        .schema_settings(|settings: &mut SchemaSettings| {
            settings.transforms.push(Box::new(mark));
        })
        .post("/echo", echo_draft)
        .post("/payload", take_payload)
        .get("/note", read_note);

    let document = document(&router);

    let schemas = document["components"]["schemas"].as_object().unwrap();
    assert_eq!(
        schemas.keys().collect::<Vec<_>>(),
        vec!["Draft", "Note", "Payload"]
    );
    for schema in schemas.values() {
        assert_eq!(schema["x-marked"], true);
    }
}

#[test]
#[should_panic(expected = "schema_settings")]
fn schema_settings_after_a_route_panics() {
    let _ = ApiRouter::<()>::new()
        .get("/note", read_note)
        .schema_settings(|_: &mut SchemaSettings| {});
}

#[test]
fn merging_an_empty_router_changes_nothing() {
    let alone = ApiRouter::new().get("/note", read_note);
    let merged = ApiRouter::new()
        .get("/note", read_note)
        .merge(ApiRouter::new())
        .nest("/empty", ApiRouter::new());

    assert_eq!(document(&merged), document(&alone));
}

#[test]
fn routes_added_after_a_merge_keep_registration_order() {
    let merged = ApiRouter::new()
        .get("/a", read_note)
        .merge(ApiRouter::new().get("/b", read_note))
        .get("/c", read_note);
    let grouped = ApiRouter::new()
        .get("/a", read_note)
        .get("/b", read_note)
        .get("/c", read_note);

    assert_eq!(document(&merged), document(&grouped));
}

#[derive(Serialize, JsonSchema)]
struct Problem {
    message: String,
}

fn denied() -> Detail {
    Detail::new().response_with::<Json<Problem>>(401, "denied")
}

fn denied_schema(document: &Value, path: &str) -> Value {
    document["paths"][path]["get"]["responses"]["401"]["content"]["application/json"]["schema"]
        ["$ref"]
        .clone()
}

fn summary(document: &Value, path: &str) -> Value {
    document["paths"][path]["get"]["summary"].clone()
}

#[test]
fn outer_guard_body_resolves_on_nested_routes() {
    let router = ApiRouter::new()
        .guard(denied())
        .nest("/v1", ApiRouter::new().get("/note", read_note));

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/v1/note"),
        "#/components/schemas/Problem"
    );
}

#[test]
fn outer_guard_body_resolves_on_routes_added_after_a_nest() {
    let router = ApiRouter::new()
        .guard(denied())
        .nest("/v1", ApiRouter::new().get("/note", read_note))
        .get("/after", read_note);

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/after"),
        "#/components/schemas/Problem"
    );
}

#[test]
fn outer_guard_body_resolves_on_routes_added_after_a_group_with_a_nest() {
    let router = ApiRouter::new()
        .guard(denied())
        .group("/g", |r| {
            r.nest("/n", ApiRouter::new().get("/note", read_note))
        })
        .get("/after", read_note);

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/g/n/note"),
        "#/components/schemas/Problem"
    );
    assert_eq!(
        denied_schema(&document, "/after"),
        "#/components/schemas/Problem"
    );
}

#[test]
fn group_guard_body_resolves_on_nested_routes() {
    let router = ApiRouter::new().group("/g", |r| {
        r.guard(denied())
            .nest("/n", ApiRouter::new().get("/note", read_note))
            .get("/after", read_note)
    });

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/g/n/note"),
        "#/components/schemas/Problem"
    );
    assert_eq!(
        denied_schema(&document, "/g/after"),
        "#/components/schemas/Problem"
    );
}

#[test]
fn detail_after_group_with_nest_covers_the_group() {
    let router = ApiRouter::new()
        .get("/a", ping)
        .get("/b", ping)
        .group("/g", |r| {
            r.nest("/n", ApiRouter::new().get("/x", ping))
                .get("/c", ping)
                .get("/d", ping)
                .get("/e", ping)
        })
        .detail(&Detail::new().summary("group summary"));

    let document = document(&router);

    assert_eq!(summary(&document, "/g/n/x"), "group summary", "/g/n/x");
    assert_eq!(summary(&document, "/g/c"), "group summary", "/g/c");
    assert_eq!(summary(&document, "/g/d"), "group summary", "/g/d");
    assert_eq!(summary(&document, "/g/e"), "group summary", "/g/e");
    assert_ne!(summary(&document, "/a"), "group summary", "/a");
    assert_ne!(summary(&document, "/b"), "group summary", "/b");
}

#[test]
fn detail_after_nest_covers_the_nested_routes() {
    let router = ApiRouter::new()
        .get("/a", ping)
        .nest(
            "/v1",
            ApiRouter::new().get("/x", read_note).get("/y", read_note),
        )
        .detail(&denied().summary("nested"));

    let document = document(&router);

    assert_eq!(summary(&document, "/v1/x"), "nested", "/v1/x");
    assert_eq!(summary(&document, "/v1/y"), "nested", "/v1/y");
    assert_eq!(
        denied_schema(&document, "/v1/x"),
        "#/components/schemas/Problem"
    );
    assert_ne!(summary(&document, "/a"), "nested", "/a");
}

#[test]
fn detail_after_nest_overrides_the_nested_routes_own_detail() {
    let inner = ApiRouter::new()
        .get("/x", read_note)
        .detail(&Detail::new().summary("own"));
    let router = ApiRouter::new()
        .nest("/v1", inner)
        .detail(&Detail::new().summary("outer"));

    let document = document(&router);

    assert_eq!(summary(&document, "/v1/x"), "outer");
}

#[test]
fn detail_after_merge_covers_the_merged_routes() {
    let router = ApiRouter::new()
        .get("/a", ping)
        .merge(ApiRouter::new().get("/x", read_note))
        .detail(&denied().summary("merged"));

    let document = document(&router);

    assert_eq!(summary(&document, "/x"), "merged", "/x");
    assert_eq!(
        denied_schema(&document, "/x"),
        "#/components/schemas/Problem"
    );
    assert_ne!(summary(&document, "/a"), "merged", "/a");
}

#[test]
fn detail_body_after_a_route_following_a_nest_resolves() {
    let router = ApiRouter::new()
        .nest("/v1", ApiRouter::new().get("/x", read_note))
        .get("/after", ping)
        .detail(&denied());

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/after"),
        "#/components/schemas/Problem"
    );
}

mod inner_problem {
    use schemars::JsonSchema;
    use serde::Serialize;

    #[derive(Serialize, JsonSchema)]
    pub struct Problem {
        pub code: u32,
    }

    pub async fn show() -> axum::Json<Problem> {
        axum::Json(Problem { code: 1 })
    }
}

async fn outer_problem_route() -> Json<Problem> {
    Json(Problem {
        message: String::new(),
    })
}

fn copies(document: &Value, schema: &Value) -> Vec<String> {
    document["components"]["schemas"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, value)| *value == schema)
        .map(|(name, _)| name.clone())
        .collect()
}

fn guarded_problem_router() -> ApiRouter {
    ApiRouter::new()
        .guard(denied())
        .get("/outer", outer_problem_route)
}

#[test]
fn guard_body_named_like_an_inner_type_publishes_once_after_nest() {
    let router =
        guarded_problem_router().nest("/v1", ApiRouter::new().get("/inner", inner_problem::show));

    let document = document(&router);
    let outer = document["components"]["schemas"]["Problem"].clone();

    assert_eq!(copies(&document, &outer), vec!["Problem".to_string()]);
}

#[test]
fn guard_body_named_like_an_inner_type_publishes_once_after_merge() {
    let router =
        guarded_problem_router().merge(ApiRouter::new().get("/inner", inner_problem::show));

    let document = document(&router);
    let outer = document["components"]["schemas"]["Problem"].clone();

    assert_eq!(copies(&document, &outer), vec!["Problem".to_string()]);
}

#[test]
fn detail_body_named_like_an_inner_type_publishes_once_after_nest() {
    let router = ApiRouter::new()
        .get("/outer", outer_problem_route)
        .nest("/v1", ApiRouter::new().get("/inner", inner_problem::show))
        .detail(&denied());

    let document = document(&router);
    let outer = document["components"]["schemas"]["Problem"].clone();

    assert_eq!(copies(&document, &outer), vec!["Problem".to_string()]);
    assert_eq!(
        denied_schema(&document, "/v1/inner"),
        "#/components/schemas/Problem"
    );
}

#[test]
fn an_outer_type_introduced_only_after_the_nest_is_named_after_the_inner_one() {
    let router = ApiRouter::new()
        .nest("/v1", ApiRouter::new().get("/inner", inner_problem::show))
        .detail(&denied());

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/v1/inner"),
        "#/components/schemas/Problem2",
        "{}",
        document["components"]
    );
    assert_eq!(
        document["components"]["schemas"]["Problem"]["properties"]["code"]["type"],
        "integer"
    );
    assert_eq!(
        document["components"]["schemas"]["Problem2"]["properties"]["message"]["type"],
        "string"
    );
}

#[test]
fn nested_routers_and_a_group_give_one_document_for_an_outer_type_introduced_after_the_nest() {
    let nested = ApiRouter::new()
        .nest("/v1", ApiRouter::new().get("/inner", inner_problem::show))
        .detail(&denied());
    let grouped = ApiRouter::new()
        .group("/v1", |r| r.get("/inner", inner_problem::show))
        .detail(&denied());

    assert_eq!(document(&nested), document(&grouped));
}

#[test]
fn outer_guard_body_on_nested_routes_follows_the_outer_routers_schema_settings() {
    let router = ApiRouter::new()
        .schema_settings(|settings: &mut SchemaSettings| {
            settings.transforms.push(Box::new(mark));
        })
        .guard(denied())
        .nest("/v1", ApiRouter::new().get("/note", read_note));

    let document = document(&router);

    assert_eq!(
        denied_schema(&document, "/v1/note"),
        "#/components/schemas/Problem"
    );
    assert_eq!(
        document["components"]["schemas"]["Problem"]["x-marked"],
        true
    );
}

#[test]
fn guards_two_routers_deep_resolve_each_body_in_its_own_router() {
    let middle = ApiRouter::new()
        .guard(Detail::new().response_with::<Json<inner_problem::Problem>>(403, "forbidden"))
        .nest("/b", ApiRouter::new().get("/note", read_note));
    let router = guarded_problem_router().nest("/a", middle);

    let document = document(&router);
    let body = |status: &str| {
        document["paths"]["/a/b/note"]["get"]["responses"][status]["content"]["application/json"]
            ["schema"]["$ref"]
            .clone()
    };
    let outer = document["components"]["schemas"]["Problem"].clone();

    assert_eq!(body("401"), json!("#/components/schemas/Problem"));
    assert_eq!(body("403"), json!("#/components/schemas/Problem2"));
    assert_eq!(copies(&document, &outer), vec!["Problem".to_string()]);
    assert!(
        document["components"]["schemas"]["Problem2"]["properties"]
            .get("code")
            .is_some()
    );
}

#[cfg(feature = "extra")]
mod typed {
    use super::{ApiRouter, Detail, denied, denied_schema, document, summary};
    use axum_extra::routing::TypedPath;
    use schemars::JsonSchema;
    use serde::Deserialize;

    #[derive(TypedPath, Deserialize, JsonSchema)]
    #[typed_path("/typed/{id}")]
    struct Typed {
        id: u32,
    }

    async fn typed(Typed { id }: Typed) -> String {
        format!("typed {id}")
    }

    #[test]
    fn outer_guard_body_resolves_on_typed_routes_added_after_a_nest() {
        let router = ApiRouter::new()
            .guard(denied())
            .nest("/v1", ApiRouter::new().get("/x", super::read_note))
            .typed_get(typed);

        let document = document(&router);

        assert_eq!(
            denied_schema(&document, "/typed/{id}"),
            "#/components/schemas/Problem"
        );
    }

    #[test]
    fn detail_after_a_typed_route_leaves_the_nested_routes_alone() {
        let router = ApiRouter::new()
            .nest("/v1", ApiRouter::new().get("/x", super::read_note))
            .typed_get(typed)
            .detail(&Detail::new().summary("typed only"));

        let document = document(&router);

        assert_eq!(summary(&document, "/typed/{id}"), "typed only");
        assert_ne!(summary(&document, "/v1/x"), "typed only");
    }
}

#[test]
#[should_panic(expected = "schema_settings")]
fn schema_settings_after_an_inline_only_guard_panics() {
    let _ = ApiRouter::<()>::new()
        .guard(Detail::new().response_with::<Json<u32>>(401, "denied"))
        .schema_settings(|_: &mut SchemaSettings| {});
}

#[test]
#[should_panic(expected = "schema_settings")]
fn schema_settings_after_an_inline_only_model_panics() {
    let _ = ApiRouter::<()>::new()
        .model::<u32>()
        .schema_settings(|_: &mut SchemaSettings| {});
}

#[test]
fn schema_settings_after_a_tag_is_allowed() {
    let router = ApiRouter::new()
        .tag("Notes")
        .schema_settings(|settings: &mut SchemaSettings| {
            settings.transforms.push(Box::new(mark));
        })
        .get("/note", read_note);

    let document = document(&router);

    assert_eq!(document["components"]["schemas"]["Note"]["x-marked"], true);
}

#[derive(Debug, Clone)]
struct RouteSpec {
    path: usize,
    method: usize,
    handler: usize,
}

fn add(router: ApiRouter, spec: &RouteSpec) -> ApiRouter {
    let path = format!("/p{}", spec.path);
    match (spec.method, spec.handler) {
        (0, 0) => router.get(&path, read_note),
        (0, 1) => router.get(&path, list_notes),
        (1, _) => router.post(&path, echo_draft),
        (_, 0) => router.delete(&path, read_note),
        _ => router.delete(&path, list_notes),
    }
}

fn guarded(router: ApiRouter, guard: bool) -> ApiRouter {
    if guard {
        router.guard(denied())
    } else {
        router
    }
}

fn routes() -> impl Strategy<Value = (Vec<RouteSpec>, usize)> {
    proptest::collection::btree_set((0usize..5, 0usize..3), 0..8).prop_flat_map(|keys| {
        let specs: Vec<RouteSpec> = keys
            .into_iter()
            .map(|(path, method)| RouteSpec {
                path,
                method,
                handler: path % 2,
            })
            .collect();
        let len = specs.len();
        (Just(specs), 0..=len)
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn merge_matches_group_for_any_split_of_routes((specs, cut) in routes(), guard in any::<bool>()) {
        let (head, tail) = specs.split_at(cut);
        let one = specs.iter().fold(guarded(ApiRouter::new(), guard), add);
        let first = head.iter().fold(guarded(ApiRouter::new(), guard), add);
        let second = tail.iter().fold(ApiRouter::new(), add);

        let merged = first.merge(second);

        prop_assert_eq!(unpinned(&merged), unpinned(&one));
    }
}

macro_rules! clashing_module {
    ($module:ident, $user_field:ident, $pet_field:ident) => {
        mod $module {
            use axum::Json;
            use schemars::JsonSchema;
            use serde::{Deserialize, Serialize};

            #[derive(Serialize, Deserialize, JsonSchema)]
            pub struct User {
                pub $user_field: String,
            }

            #[derive(Serialize, Deserialize, JsonSchema)]
            pub struct Pet {
                pub $pet_field: u32,
            }

            pub async fn user(Json(body): Json<User>) -> Json<User> {
                Json(body)
            }

            pub async fn pet(Json(body): Json<Pet>) -> Json<Pet> {
                Json(body)
            }
        }
    };
}

clashing_module!(clash_a, a_user, a_pet);
clashing_module!(clash_b, b_user, b_pet);
clashing_module!(clash_c, c_user, c_pet);

const DISTINGUISHING_FIELDS: [&str; 6] = ["a_user", "a_pet", "b_user", "b_pet", "c_user", "c_pet"];

fn clashing_route(router: ApiRouter, path: &str, kind: usize) -> ApiRouter {
    match kind {
        0 => router.post(path, clash_a::user),
        1 => router.post(path, clash_a::pet),
        2 => router.post(path, clash_b::user),
        3 => router.post(path, clash_b::pet),
        4 => router.post(path, clash_c::user),
        _ => router.post(path, clash_c::pet),
    }
}

#[derive(Debug, Clone)]
struct Part {
    how: usize,
    kinds: std::collections::BTreeSet<usize>,
}

fn parts() -> impl Strategy<Value = Vec<Part>> {
    proptest::collection::vec(
        (0usize..4, proptest::collection::btree_set(0usize..6, 1..=3))
            .prop_map(|(how, kinds)| Part { how, kinds }),
        1..=4,
    )
}

fn united(parts: &[Part]) -> (ApiRouter, Vec<(String, usize)>) {
    let mut expected = Vec::new();
    let mut router = ApiRouter::new();
    for (index, part) in parts.iter().enumerate() {
        let inner = |router: ApiRouter, registered: &str| {
            part.kinds.iter().fold(router, |router, &kind| {
                clashing_route(router, &format!("{registered}/p{kind}"), kind)
            })
        };
        let prefix = match part.how {
            0 => format!("/m{index}"),
            1 => format!("/n{index}"),
            2 => format!("/n{index}/in"),
            _ => format!("/w{index}"),
        };
        router = match part.how {
            0 => router.merge(inner(ApiRouter::new(), &prefix)),
            1 => router.nest(&format!("/n{index}"), inner(ApiRouter::new(), "")),
            2 => router.nest(
                &format!("/n{index}"),
                ApiRouter::new().nest("/in", inner(ApiRouter::new(), "")),
            ),
            _ => router.merge(ApiRouter::new().nest(&prefix, inner(ApiRouter::new(), ""))),
        };
        expected.extend(
            part.kinds
                .iter()
                .map(|&kind| (format!("{prefix}/p{kind}"), kind)),
        );
    }
    (router, expected)
}

fn resolved_properties<'a>(document: &'a Value, reference: &Value) -> &'a Value {
    let name = reference
        .as_str()
        .unwrap()
        .strip_prefix("#/components/schemas/")
        .unwrap();
    &document["components"]["schemas"][name]["properties"]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_ref_resolves_to_its_own_type(parts in parts()) {
        let (router, expected) = united(&parts);

        let document = unpinned(&router);

        for (path, kind) in expected {
            let operation = &document["paths"][path.as_str()]["post"];
            let request = &operation["requestBody"]["content"]["application/json"]["schema"]["$ref"];
            let response =
                &operation["responses"]["200"]["content"]["application/json"]["schema"]["$ref"];
            for reference in [request, response] {
                prop_assert!(
                    resolved_properties(&document, reference)
                        .get(DISTINGUISHING_FIELDS[kind])
                        .is_some(),
                    "{path}: {reference} lacks {}",
                    DISTINGUISHING_FIELDS[kind]
                );
            }
        }
    }
}
