#![cfg(not(autodoc_disabled))]
#![allow(dead_code, unused_macros, clippy::unwrap_used)]

mod common;

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client"
))]
#[allow(dead_code, unused_imports, clippy::wildcard_imports)]
#[path = "../examples/users/adapters/mod.rs"]
mod adapters;

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client"
))]
#[allow(dead_code, unused_imports, clippy::wildcard_imports)]
#[path = "../examples/users/application/mod.rs"]
mod application;

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client"
))]
#[allow(dead_code, unused_imports, clippy::wildcard_imports)]
#[path = "../examples/users/domain/mod.rs"]
mod domain;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn serve_and_fetch(port: u16, serve: fn()) -> String {
    std::thread::spawn(serve);
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
            let request =
                "GET /openapi/json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
            stream.write_all(request.as_bytes()).unwrap();
            let mut raw = String::new();
            stream.read_to_string(&mut raw).unwrap();
            let (head, body) = raw.split_once("\r\n\r\n").unwrap();
            assert!(head.starts_with("HTTP/1.1 200"), "{head}");
            assert!(!head.to_ascii_lowercase().contains("chunked"), "{head}");
            return body.to_string();
        }
        assert!(
            Instant::now() < deadline,
            "the example did not listen on port {port}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

macro_rules! served_example {
    ($name:ident, $file:literal, $port:literal) => {
        mod $name {
            #![allow(
                dead_code,
                unused_imports,
                clippy::print_stdout,
                clippy::wildcard_imports,
                clippy::unused_async,
                clippy::unused_async_trait_impl
            )]
            include!(concat!("../examples/", $file));

            pub fn serve() {
                let _ = main();
            }
        }

        #[test]
        fn $name() {
            common::pin_text(&serve_and_fetch($port, $name::serve));
        }
    };
}

#[cfg(all(feature = "macros", feature = "sse"))]
served_example!(event_stream_example, "event_stream.rs", 3002);

#[cfg(all(feature = "macros", feature = "ws"))]
served_example!(websocket_example, "websocket.rs", 3003);

#[cfg(all(feature = "macros", feature = "multipart"))]
served_example!(upload_example, "upload.rs", 3004);

#[cfg(all(feature = "macros", feature = "extra"))]
served_example!(typed_paths_example, "typed_paths.rs", 3005);

#[cfg(all(feature = "macros", feature = "extra"))]
served_example!(responses_example, "responses.rs", 3006);

#[cfg(all(feature = "macros", feature = "extra", feature = "multipart"))]
served_example!(errors_example, "errors.rs", 3007);

#[cfg(all(feature = "macros", feature = "extra", feature = "multipart"))]
served_example!(inputs_example, "inputs.rs", 3008);

#[cfg(all(feature = "macros", feature = "garde", feature = "jwt", feature = "ts"))]
mod readme {
    #![allow(
        dead_code,
        unused_imports,
        clippy::print_stdout,
        clippy::wildcard_imports,
        clippy::unused_async,
        clippy::unused_async_trait_impl
    )]
    include!("../examples/readme.rs");

    pub fn serve() {
        let _ = main();
    }
}

#[cfg(all(feature = "macros", feature = "garde", feature = "jwt", feature = "ts"))]
#[test]
fn readme_example() {
    if std::env::var_os("API_KEY").is_some() {
        common::pin_text(&serve_and_fetch(3001, readme::serve));
        return;
    }
    let scratch = std::env::temp_dir().join(format!("axum-autodoc-compat-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "readme_example", "--nocapture"])
        .env("API_KEY", "compat")
        .current_dir(&scratch)
        .status()
        .unwrap();
    std::fs::remove_dir_all(&scratch).unwrap();
    assert!(status.success(), "the readme example's child run failed");
}

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client"
))]
#[tokio::test]
async fn users_example() {
    use std::sync::Arc;

    use adapters::InMemoryUserRepo;
    use adapters::http::{AppState, router};
    use application::UserService;

    let state = AppState::new(
        UserService::new(Arc::new(InMemoryUserRepo::default())),
        axum_autodoc::JwtKeys::hs256(b"change-me").unwrap(),
    );
    let app = router(state, None);
    common::spec(&app).await;
}

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client",
    feature = "extra"
))]
mod api_surface {
    #![allow(
        dead_code,
        unused_imports,
        clippy::print_stdout,
        clippy::wildcard_imports
    )]
    include!("../examples/api_surface.rs");

    pub fn surface() -> ApiRouter<JwtKeys> {
        router()
    }
}

#[cfg(all(
    feature = "macros",
    feature = "garde",
    feature = "jwt",
    feature = "ts",
    feature = "multipart",
    feature = "sse",
    feature = "ws",
    feature = "test-client",
    feature = "extra"
))]
#[test]
fn api_surface_example() {
    common::document(&api_surface::surface());
}
