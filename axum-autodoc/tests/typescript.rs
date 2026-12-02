#![cfg(all(feature = "ts", not(autodoc_disabled)))]

mod common;

use axum::Json;
use axum::extract::Path;
use axum_autodoc::openapi::{Document, Info, Json as Schema, Method, Operation, Response};
use axum_autodoc::{ApiRouter, OpenApi, typescript_client};
use common::get;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Pet {
    id: u32,
    tag: Option<String>,
}

async fn find_pet(Path(id): Path<u32>) -> Json<Pet> {
    Json(Pet { id, tag: None })
}

#[tokio::test]
async fn serves_client_source() {
    let app = ApiRouter::new().get("/pets/{id}", find_pet).finish(());
    let reply = get(&app, "/client.ts").await;
    assert!(reply.body.contains("export type Pet = {"));
    assert!(reply.body.contains("pets: (p0: { id: number }) =>"));
    assert!(reply.body.contains("export const createClient"));
}

#[tokio::test]
async fn client_endpoint_can_be_moved_or_disabled() {
    let moved = ApiRouter::new()
        .openapi(OpenApi::new().client_path(Some("/sdk.ts")))
        .get("/pets/{id}", find_pet)
        .finish(());
    assert_eq!(get(&moved, "/sdk.ts").await.status, 200);
    let disabled = ApiRouter::new()
        .openapi(OpenApi::new().client_path(None))
        .get("/pets/{id}", find_pet)
        .finish(());
    assert_eq!(get(&disabled, "/client.ts").await.status, 404);
}

#[tokio::test]
async fn exports_client_in_debug_builds() {
    let dir = std::env::temp_dir().join(format!("axum-autodoc-ts-{}", std::process::id()));
    let target = dir.join("web/api.ts");
    let router = ApiRouter::new()
        .openapi(OpenApi::new().export_ts(&target.to_string_lossy()))
        .get("/pets/{id}", find_pet);
    let source = typescript_client(&common::document(&router));
    let _app = router.try_finish(()).unwrap();
    if cfg!(debug_assertions) {
        assert_eq!(std::fs::read_to_string(&target).unwrap(), source);
        std::fs::remove_dir_all(dir).unwrap();
    } else {
        assert!(!target.exists());
    }
}

#[tokio::test]
async fn reports_export_failures() {
    let file = std::env::temp_dir().join(format!("axum-autodoc-file-{}", std::process::id()));
    std::fs::write(&file, "not a dir").unwrap();
    let target = file.join("api.ts");
    let result = ApiRouter::new()
        .openapi(OpenApi::new().export_ts(&target.to_string_lossy()))
        .get("/pets/{id}", find_pet)
        .try_finish(());
    std::fs::remove_file(&file).unwrap();
    if cfg!(debug_assertions) {
        assert!(result.is_err());
    }
}

#[test]
fn default_response_and_websocket_operations_render() {
    let mut doc = Document::new(Info::default());
    let mut fallback = Operation::default();
    fallback.add_response(
        Operation::DEFAULT_STATUS,
        Response::with_content(
            "any",
            "application/json",
            Schema::object([("type", Schema::string("string"))]),
        ),
    );
    doc.paths
        .entry("/fallback".into())
        .or_default()
        .insert(Method::Get, fallback);
    let mut socket = Operation::default();
    socket.set_extension(
        "x-autodoc-websocket",
        Schema::object([
            ("send", Schema::object([("type", Schema::string("string"))])),
            (
                "receive",
                Schema::object([("type", Schema::string("integer"))]),
            ),
        ]),
    );
    doc.paths
        .entry("/live".into())
        .or_default()
        .insert(Method::Get, socket);
    let ts = typescript_client(&doc);
    assert!(ts.contains("send<Ok<number, string> | Err<number, string>>"));
    assert!(ts.contains("openSocket<string, number>(baseUrl, `/live`, options)"));
    assert!(ts.contains("export const createClient"));
}

#[test]
fn client_skips_connect_and_trace_operations() {
    let router: ApiRouter<()> = ApiRouter::new()
        .route_method(Method::Get, "/pets/{id}", find_pet)
        .route_method(Method::Connect, "/tunnel", find_pet)
        .route_method(Method::Trace, "/t", find_pet);
    let document = common::document(&router);
    let methods: Vec<Method> = document
        .operations()
        .filter(|(path, _, _)| matches!(*path, "/tunnel" | "/t"))
        .map(|(_, method, _)| method)
        .collect();
    assert_eq!(methods.len(), 2);

    let ts = typescript_client(&document);
    assert!(!ts.contains("connect"), "{ts}");
    assert!(!ts.contains("trace"), "{ts}");
    assert!(!ts.contains("tunnel"), "{ts}");
    assert!(!ts.contains("/t`"), "{ts}");
    assert!(ts.contains("pets"), "{ts}");
}

fn error_types(ts: &str) -> Vec<&str> {
    ts.lines().filter(|line| line.contains("send<")).collect()
}

#[cfg(feature = "macros")]
mod typed_errors {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum_autodoc::DocError;
    use serde::Deserialize;

    #[derive(Deserialize, Serialize, JsonSchema)]
    struct NewUser {
        name: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct ApiError {
        message: String,
    }

    #[derive(DocError)]
    #[doc_error(body = ApiError)]
    enum CreateUserError {
        /// The name is already taken
        #[doc_error(status = 400)]
        NameTaken,
    }

    impl IntoResponse for CreateUserError {
        fn into_response(self) -> axum::response::Response {
            let body = ApiError {
                message: "name taken".to_string(),
            };
            (StatusCode::BAD_REQUEST, Json(body)).into_response()
        }
    }

    async fn create_user(Json(user): Json<NewUser>) -> Result<Json<NewUser>, CreateUserError> {
        if user.name.is_empty() {
            return Err(CreateUserError::NameTaken);
        }
        Ok(Json(user))
    }

    #[test]
    fn client_types_a_status_as_all_its_media_types() {
        let router = ApiRouter::<()>::new().post("/users", create_user);
        let ts = typescript_client(&common::document(&router));

        let call = error_types(&ts);
        assert_eq!(call.len(), 1, "{ts}");
        assert!(
            call[0].contains("Ok<200, NewUser> | Err<400, ApiError | string> |"),
            "{}",
            call[0]
        );
    }
}

#[cfg(feature = "extra")]
mod shared_default {
    use super::*;
    use axum::http::StatusCode;
    use axum_extra::TypedHeader;
    use axum_extra::headers::RetryAfter;

    #[derive(Serialize, JsonSchema)]
    struct User {
        name: String,
    }

    #[derive(Serialize, JsonSchema)]
    struct ApiError {
        message: String,
    }

    type RetryLater = (StatusCode, (TypedHeader<RetryAfter>, Json<ApiError>));

    async fn shared_default() -> Result<(StatusCode, Json<User>), RetryLater> {
        unreachable!()
    }

    #[test]
    fn client_types_both_sides_of_a_shared_default() {
        let router = ApiRouter::<()>::new().get("/shared", shared_default);
        let ts = typescript_client(&common::document(&router));

        let call = error_types(&ts);
        assert_eq!(call.len(), 1, "{ts}");
        assert!(
            call[0].contains("send<Ok<number, User | ApiError> | Err<number, User | ApiError>>"),
            "{}",
            call[0]
        );
    }
}

#[test]
fn client_lists_an_identical_media_type_once() {
    let text = Schema::object([("type", Schema::string("string"))]);
    let mut response = Response::with_content("both", "application/json", text.clone());
    response.content.insert(
        "text/plain".into(),
        axum_autodoc::openapi::MediaType::new(text),
    );
    let mut operation = Operation::default();
    operation.add_response(400, response);
    let mut doc = Document::new(Info::default());
    doc.paths
        .entry("/twice".into())
        .or_default()
        .insert(Method::Get, operation);

    let ts = typescript_client(&doc);
    let call = error_types(&ts);
    assert_eq!(call.len(), 1, "{ts}");
    assert!(call[0].contains("send<Err<400, string>>"), "{}", call[0]);
}
