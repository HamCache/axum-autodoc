#![cfg(feature = "validator")]
#![allow(clippy::unwrap_used)]

mod common;

use axum::Json;
use axum::body::Body as HttpBody;
use axum::http::{Request, StatusCode};
use axum_autodoc::ApiRouter;
use axum_autodoc::with_validator::{Body, Cookies, Headers, Params, Query};
use common::{get, post_json, send};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use validator::{Validate, ValidationError};

#[derive(Deserialize, Validate, JsonSchema)]
struct Address {
    #[validate(length(min = 1, max = 20))]
    city: String,
}

fn not_reserved(name: &str) -> Result<(), ValidationError> {
    if name == "admin" {
        return Err(ValidationError::new("reserved"));
    }
    Ok(())
}

fn passwords_differ_from_name(signup: &Signup) -> Result<(), ValidationError> {
    if signup.name == signup.password {
        return Err(
            ValidationError::new("password_is_name").with_message("choose another password".into())
        );
    }
    Ok(())
}

#[derive(Deserialize, Validate, JsonSchema)]
#[validate(schema(function = "passwords_differ_from_name", skip_on_field_errors = false))]
struct Signup {
    #[validate(length(min = 3, max = 20), custom(function = "not_reserved"))]
    name: String,
    #[validate(email)]
    email: String,
    #[validate(range(min = 18, exclusive_max = 150))]
    age: u8,
    #[validate(contains(pattern = "-"))]
    code: String,
    password: String,
    #[validate(must_match(other = "password"))]
    repeated: String,
    #[validate(length(equal = 2, message = "use a two letter country code"))]
    country: String,
    #[validate(nested)]
    home: Address,
    #[validate(nested)]
    addresses: Vec<Address>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Search {
    #[validate(range(min = 1, max = 50))]
    limit: u32,
    #[validate(length(max = 2))]
    #[serde(default)]
    tag: Vec<String>,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Slug {
    #[validate(length(min = 2))]
    slug: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Client {
    #[serde(rename = "x-request-id")]
    #[validate(length(min = 8))]
    request_id: String,
}

#[derive(Deserialize, Validate, JsonSchema)]
struct Session {
    #[validate(length(min = 8))]
    sid: String,
}

async fn signup(Body(body): Body<Signup>) -> Json<String> {
    Json(body.name)
}

async fn addresses(Body(body): Body<Vec<Address>>) -> Json<usize> {
    Json(body.len())
}

async fn search(Query(query): Query<Search>) -> Json<(u32, usize)> {
    Json((query.limit, query.tag.len()))
}

async fn by_slug(Params(path): Params<Slug>) -> Json<String> {
    Json(path.slug)
}

async fn session(Headers(client): Headers<Client>, Cookies(cookies): Cookies<Session>) -> String {
    format!("{} {}", client.request_id, cookies.sid)
}

fn api() -> ApiRouter {
    ApiRouter::new()
        .post("/signup", signup)
        .post("/addresses", addresses)
        .get("/search", search)
        .get("/slugs/{slug}", by_slug)
        .get("/session", session)
}

fn valid() -> Value {
    json!({
        "name": "ann",
        "email": "ann@example.com",
        "age": 30,
        "code": "a-b",
        "password": "s3cret-pass",
        "repeated": "s3cret-pass",
        "country": "TH",
        "home": { "city": "Bangkok" },
        "addresses": [{ "city": "Trang" }],
    })
}

fn refused(issues: &[(&str, &str)]) -> Value {
    let issues: Vec<Value> = issues
        .iter()
        .map(|(path, message)| json!({ "path": path, "message": message }))
        .collect();
    json!({ "error": "validation", "issues": issues })
}

#[tokio::test]
async fn valid_values_reach_the_handler() {
    let app = api().finish(());

    let reply = post_json(&app, "/signup", &valid().to_string()).await;
    assert_eq!((reply.status, reply.json()), (StatusCode::OK, json!("ann")));
    let reply = get(&app, "/search?limit=5&tag=a&tag=b").await;
    assert_eq!(reply.json(), json!([5, 2]));
    let reply = get(&app, "/slugs/news").await;
    assert_eq!(reply.json(), json!("news"));
}

#[tokio::test]
async fn every_failed_rule_is_named_with_its_path_and_no_sent_value() {
    let app = api().finish(());
    let body = json!({
        "name": "zz",
        "email": "zz-nobody",
        "age": 7,
        "code": "zzcode",
        "password": "zz",
        "repeated": "zz-other",
        "country": "zzz",
        "home": { "city": "" },
        "addresses": [{ "city": "Trang" }, { "city": "" }, { "city": "z".repeat(21) }],
    });

    let reply = post_json(&app, "/signup", &body.to_string()).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        reply.json(),
        refused(&[
            ("", "choose another password"),
            ("addresses[1].city", "length (min: 1, max: 20)"),
            ("addresses[2].city", "length (min: 1, max: 20)"),
            ("age", "range (min: 18, exclusive_max: 150)"),
            ("code", "contains (needle: \"-\")"),
            ("country", "use a two letter country code"),
            ("email", "email"),
            ("home.city", "length (min: 1, max: 20)"),
            ("name", "length (min: 3, max: 20)"),
            ("repeated", "must_match"),
        ])
    );
    assert!(!reply.body.contains("zz"), "{}", reply.body);
}

#[tokio::test]
async fn a_custom_rule_without_a_message_gives_its_code() {
    let app = api().finish(());
    let mut body = valid();
    body["name"] = json!("admin");

    let reply = post_json(&app, "/signup", &body.to_string()).await;

    assert_eq!(reply.json(), refused(&[("name", "reserved")]));
}

#[tokio::test]
async fn a_field_named_after_a_keyword_has_its_plain_name() {
    #[derive(Deserialize, Validate, JsonSchema)]
    struct Event {
        #[validate(length(min = 1))]
        r#type: String,
        #[validate(range(min = 1))]
        size: u8,
    }
    async fn record(Body(event): Body<Event>) -> String {
        format!("{} {}", event.r#type, event.size)
    }
    let app = ApiRouter::<()>::new().post("/events", record).finish(());
    let body = json!({ "type": "", "size": 0 }).to_string();
    let reply = post_json(&app, "/events", &body).await;
    assert_eq!(
        reply.json(),
        refused(&[("size", "range (min: 1)"), ("type", "length (min: 1)")])
    );
}

#[tokio::test]
async fn a_list_as_the_body_names_the_element() {
    let app = api().finish(());

    let reply = post_json(&app, "/addresses", r#"[{"city":"Trang"},{"city":""}]"#).await;

    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        reply.json(),
        refused(&[("[1].city", "length (min: 1, max: 20)")])
    );
}

#[tokio::test]
async fn the_other_extractors_validate_too() {
    let app = api().finish(());
    let request = |id: &str, cookie: &str| {
        Request::get("/session")
            .header("X-Request-Id", id)
            .header("cookie", cookie)
            .body(HttpBody::empty())
            .unwrap()
    };

    let reply = get(&app, "/search?limit=99&tag=a&tag=b&tag=c").await;
    assert_eq!(
        reply.json(),
        refused(&[
            ("limit", "range (min: 1, max: 50)"),
            ("tag", "length (max: 2)")
        ])
    );
    let reply = get(&app, "/slugs/a").await;
    assert_eq!(reply.json(), refused(&[("slug", "length (min: 2)")]));
    let reply = send(&app, request("short", "sid=12345678")).await;
    assert_eq!(reply.json(), refused(&[("request_id", "length (min: 8)")]));
    let reply = send(&app, request("12345678", "sid=short")).await;
    assert_eq!(reply.json(), refused(&[("sid", "length (min: 8)")]));
    let reply = send(&app, request("12345678", "sid=abcdefgh")).await;
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (StatusCode::OK, "12345678 abcdefgh")
    );
}

#[tokio::test]
async fn a_request_that_cannot_be_read_is_malformed() {
    let app = api().finish(());

    for reply in [
        post_json(&app, "/signup", "{").await,
        get(&app, "/search?limit=many").await,
        get(&app, "/session").await,
    ] {
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.json()["error"], "malformed");
    }
    let plain = Request::post("/signup").body(HttpBody::from("{}")).unwrap();
    let reply = send(&app, plain).await;
    assert_eq!(reply.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[cfg(not(autodoc_disabled))]
#[test]
#[allow(
    unused_qualifications,
    reason = "schemars 1.0.0 derives such a path for `required`"
)]
fn the_document_has_the_rules_json_schema_can_say() {
    #[derive(Deserialize, Validate, JsonSchema)]
    #[allow(dead_code)]
    struct Rules {
        #[validate(length(min = 1, max = 5))]
        length: String,
        #[validate(length(equal = 2))]
        equal: String,
        #[validate(range(min = 1, max = 5))]
        range: i32,
        #[validate(range(exclusive_min = 1, exclusive_max = 5))]
        exclusive: i32,
        #[validate(email)]
        email: String,
        #[validate(url)]
        url: String,
        #[validate(ip)]
        ip: String,
        #[validate(contains(pattern = "a-b"))]
        contains: String,
        #[validate(does_not_contain(pattern = "a-b"))]
        does_not_contain: String,
        #[validate(required)]
        required: Option<String>,
        #[validate(must_match(other = "email"))]
        must_match: String,
    }
    async fn rules(_: Body<Rules>) {}

    let document = ApiRouter::<()>::new().post("/", rules).document();
    let document = serde_json::to_value(document).unwrap();
    let fields = &document["components"]["schemas"]["Rules"]["properties"];
    let text = json!({ "type": "string" });

    assert_eq!(
        fields["length"],
        json!({ "type": "string", "minLength": 1, "maxLength": 5 })
    );
    assert_eq!(
        fields["equal"],
        json!({ "type": "string", "minLength": 2, "maxLength": 2 })
    );
    assert_eq!(
        fields["range"],
        json!({ "type": "integer", "format": "int32", "minimum": 1, "maximum": 5 })
    );
    assert_eq!(
        fields["exclusive"],
        json!({ "type": "integer", "format": "int32" })
    );
    assert_eq!(
        fields["email"],
        json!({ "type": "string", "format": "email" })
    );
    assert_eq!(fields["ip"], json!({ "type": "string", "format": "ip" }));
    assert_eq!(fields["url"], json!({ "type": "string", "format": "uri" }));
    assert_eq!(
        fields["contains"],
        json!({ "type": "string", "pattern": "a\\-b" })
    );
    assert_eq!(fields["does_not_contain"], text);
    assert_eq!(fields["required"], text);
    assert_eq!(fields["must_match"], text);
}

#[cfg(feature = "multipart")]
mod uploads {
    use super::*;
    use axum_autodoc::File;
    use axum_autodoc::with_validator::Upload;

    #[derive(Deserialize, Validate, JsonSchema)]
    struct Avatar {
        #[validate(length(min = 3))]
        name: String,
        image: File,
    }

    async fn upload(Upload(form): Upload<Avatar>) -> Json<(String, usize)> {
        Json((form.name, form.image.bytes.len()))
    }

    fn form(name: &str) -> Request<HttpBody> {
        let body = format!(
            "--x\r\ncontent-disposition: form-data; name=\"name\"\r\n\r\n{name}\r\n\
             --x\r\ncontent-disposition: form-data; name=\"image\"; filename=\"a.png\"\r\n\r\nabcd\r\n\
             --x--\r\n"
        );
        Request::post("/avatars")
            .header("content-type", "multipart/form-data; boundary=x")
            .body(HttpBody::from(body))
            .unwrap()
    }

    #[tokio::test]
    async fn an_upload_is_validated() {
        let app = ApiRouter::new().post("/avatars", upload).finish(());

        assert_eq!(send(&app, form("ann")).await.json(), json!(["ann", 4]));
        let reply = send(&app, form("a")).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.json(), refused(&[("name", "length (min: 3)")]));
    }
}

#[cfg(all(feature = "garde", not(autodoc_disabled)))]
mod beside_garde {
    use super::*;

    mod garde_types {
        use super::*;
        use garde::Validate;

        #[derive(Deserialize, Validate, JsonSchema)]
        pub struct Address {
            #[garde(length(min = 1, max = 20))]
            pub city: String,
        }

        #[derive(Deserialize, Validate, JsonSchema)]
        pub struct Search {
            #[garde(range(min = 1, max = 50))]
            pub limit: u32,
            #[garde(length(max = 2))]
            #[serde(default)]
            pub tag: Vec<String>,
        }
    }

    mod garde_routes {
        use super::garde_types::{Address, Search};
        use axum_autodoc::{Body, Query};

        pub async fn create(_: Query<Search>, _: Body<Address>) {}
    }

    mod validator_routes {
        use super::super::{Address, Search};
        use axum_autodoc::with_validator::{Body, Query};

        pub async fn create(_: Query<Search>, _: Body<Address>) {}
    }

    #[test]
    fn both_libraries_give_the_same_document() {
        let of = |api: ApiRouter| serde_json::to_value(api.document()).unwrap();

        let garde = of(ApiRouter::new().post("/x", garde_routes::create));
        let validator = of(ApiRouter::new().post("/x", validator_routes::create));

        assert_eq!(validator, garde);
        assert_eq!(
            garde["components"]["schemas"]["Address"]["properties"]["city"]["maxLength"],
            20
        );
    }

    #[tokio::test]
    async fn both_libraries_serve_in_one_app() {
        let app = ApiRouter::new()
            .post("/garde", garde_routes::create)
            .post("/validator", validator_routes::create)
            .finish(());

        for path in ["/garde", "/validator"] {
            let bad = format!("{path}?limit=0");
            let reply = post_json(&app, &bad, r#"{"city":"Trang"}"#).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST);
            assert_eq!(reply.json()["error"], "validation");
            assert_eq!(reply.json()["issues"][0]["path"], "limit");
        }
    }
}
