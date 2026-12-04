// Run: `cargo run -p axum-autodoc --example typed_paths --features extra`, then open http://127.0.0.1:3005/openapi
use axum::Json;
use axum_autodoc::{ApiRouter, OpenApi, api};
use axum_extra::routing::TypedPath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, JsonSchema)]
struct Item {
    id: u32,
    name: String,
}

#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/typed/{id}")]
struct TypedItem {
    id: u32,
}

#[derive(TypedPath, Deserialize, JsonSchema)]
#[typed_path("/shops/{shop}/items/{id}")]
struct ShopItem {
    shop: String,
    id: u32,
}

#[api(tag = "Typed", summary = "Show an item", response(200, "The item"))]
async fn show(TypedItem { id }: TypedItem) -> Json<Item> {
    Json(Item {
        id,
        name: format!("item {id}"),
    })
}

#[api(
    tag = "Typed",
    summary = "Show a shop's item",
    response(200, "The item")
)]
async fn show_in_shop(ShopItem { shop, id }: ShopItem) -> Json<Item> {
    Json(Item {
        id,
        name: format!("{shop} item {id}"),
    })
}

fn app() -> Result<axum::Router, Box<dyn std::error::Error>> {
    Ok(ApiRouter::new()
        .openapi(OpenApi::new().title("Typed paths").version("1.0.0"))
        .typed_get(show)
        .typed_get(show_in_shop)
        .try_finish(())?)
}

#[tokio::main]
#[allow(clippy::print_stdout)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app()?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3005").await?;
    println!("docs page: http://127.0.0.1:3005/openapi");
    println!("document: http://127.0.0.1:3005/openapi/json");
    println!("GET /typed/{{id}}: http://127.0.0.1:3005/typed/1");
    println!("GET /shops/{{shop}}/items/{{id}}: http://127.0.0.1:3005/shops/books/items/1");
    axum::serve(listener, app).await?;
    Ok(())
}
