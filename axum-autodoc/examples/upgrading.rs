// Run: `cargo run -p axum-autodoc --example upgrading`; it checks the code of the 0.3 to 0.4 upgrade guide and exits, serving nothing
use axum::Json;
#[cfg(not(autodoc_disabled))]
use axum::body::{Body, to_bytes};
use axum::extract::Path;
#[cfg(not(autodoc_disabled))]
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, NoContent, Response};
use axum_autodoc::routing::on;
use axum_autodoc::{ApiRouter, Documented, Method, OpenApi, OpenApiVersion};
#[cfg(not(autodoc_disabled))]
use tower::ServiceExt;

async fn health() -> &'static str {
    "ok"
}

async fn delete_user(Path(_id): Path<u32>) -> NoContent {
    NoContent
}

fn openapi() -> OpenApi {
    OpenApi::new()
        .title("Users")
        .spec_version(OpenApiVersion::V3_1)
}

fn openapi_3_1_1() -> OpenApi {
    OpenApi::new()
        .title("Users")
        .spec_version(OpenApiVersion::V3_1)
        .transform(|document| document["openapi"] = "3.1.1".into())
}

fn openapi_from_env() -> Result<OpenApi, Box<dyn std::error::Error>> {
    let version = std::env::var("OPENAPI_VERSION").unwrap_or_else(|_| "3.2".to_string());
    Ok(OpenApi::new().title("Users").spec_version(version.parse()?))
}

fn accepts_body(method: Method) -> bool {
    matches!(
        method,
        Method::Post | Method::Put | Method::Patch | Method::Delete
    )
}

fn load_names() -> Vec<String> {
    vec!["Ann".to_string()]
}

async fn names() -> Documented<Response, Json<Vec<String>>> {
    Documented::new(Json(load_names()).into_response())
}

fn webhook_route(method: Method) -> ApiRouter {
    ApiRouter::new().route("/webhook", on(method.into(), health))
}

fn webhook_from_text(name: &str) -> Result<ApiRouter, String> {
    let method = Method::parse(name).ok_or_else(|| format!("unknown method: {name}"))?;
    Ok(webhook_route(method))
}

fn router() -> ApiRouter {
    ApiRouter::new()
        .openapi(openapi())
        .get("/health", health)
        .get("/names", names)
        .tag("Users")
        .delete("/users/{id}", delete_user)
}

#[cfg(not(autodoc_disabled))]
mod document {
    use axum_autodoc::openapi::{Document, Json, Operation, Parameter};

    pub fn has_tag(operation: &Operation, tag: &str) -> bool {
        operation.tags.iter().any(|name| name == tag)
    }

    pub fn paths_tagged(document: &Document, tag: &str) -> Vec<String> {
        document
            .operations()
            .filter(|(_, _, operation)| has_tag(operation, tag))
            .map(|(path, _, _)| path.to_string())
            .collect()
    }

    pub fn tenant_header() -> Parameter {
        let schema = Json::object([("type", Json::string("string"))]);
        let mut header = Parameter::header("x-tenant", schema, true);
        header.description = Some("The tenant's id".to_string());
        header
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _app = router().try_finish(())?;
    let custom_number = ApiRouter::new().openapi(openapi_3_1_1()).try_finish(())?;
    let _app = ApiRouter::new()
        .openapi(openapi_from_env()?)
        .try_finish(())?;

    assert_eq!(NoContent.into_response().status(), StatusCode::NO_CONTENT);
    assert!(accepts_body(Method::Post) && !accepts_body(Method::Get));
    assert_eq!(names().await.into_response().status(), StatusCode::OK);
    let _app = webhook_from_text("put")?.try_finish(())?;
    assert!(webhook_from_text("fetch").is_err());

    #[cfg(autodoc_disabled)]
    let _app = custom_number;
    #[cfg(not(autodoc_disabled))]
    {
        let request = Request::get("/openapi/json").body(Body::empty())?;
        let body = to_bytes(
            custom_number.oneshot(request).await?.into_body(),
            usize::MAX,
        )
        .await?;
        let served: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(served["openapi"], "3.1.1");

        let users = document::paths_tagged(&router().document(), "Users");
        assert_eq!(users, ["/users/{id}"]);
        assert_eq!(
            document::tenant_header().description.as_deref(),
            Some("The tenant's id")
        );
        assert!(webhook_route(Method::Put).document().paths["/webhook"].contains_key(&Method::Put));
    }
    Ok(())
}
