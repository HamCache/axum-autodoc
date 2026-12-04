// Run: `cargo run -p axum-autodoc --example upload --features multipart`, then open http://127.0.0.1:3004/openapi
use axum::Json;
use axum_autodoc::{ApiRouter, File, OpenApi, Status, Upload, api};
use garde::Validate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct NewAvatar {
    #[garde(skip)]
    pub image: File,
    #[garde(length(max = 100))]
    pub caption: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AvatarResponse {
    pub bytes: usize,
    pub content_type: Option<String>,
    pub caption: Option<String>,
}

#[api(
    summary = "Upload an avatar",
    description = "A multipart form with the image and an optional caption."
)]
pub async fn upload_avatar(Upload(form): Upload<NewAvatar>) -> Status<201, Json<AvatarResponse>> {
    Status(Json(AvatarResponse {
        bytes: form.image.bytes.len(),
        content_type: form.image.content_type,
        caption: form.caption,
    }))
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Upload API").version("1.0.0"))
        .post("/avatar", upload_avatar)
        .try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3004").await?;
    println!("docs page: http://127.0.0.1:3004/openapi");
    println!("document: http://127.0.0.1:3004/openapi/json");
    println!("POST /avatar: http://127.0.0.1:3004/avatar");
    axum::serve(listener, app).await?;
    Ok(())
}
