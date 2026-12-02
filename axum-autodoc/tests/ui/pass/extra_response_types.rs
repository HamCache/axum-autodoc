use axum_autodoc::ApiRouter;
use axum_extra::response::{Css, JavaScript, Wasm};

async fn javascript() -> JavaScript<&'static str> {
    JavaScript("console.log(1)")
}

async fn css() -> Css<&'static str> {
    Css("body {}")
}

async fn wasm() -> Wasm<&'static [u8]> {
    Wasm(b"\0asm")
}

fn main() {
    let _: ApiRouter = ApiRouter::new()
        .get("/javascript", javascript)
        .get("/css", css)
        .get("/wasm", wasm);
}
