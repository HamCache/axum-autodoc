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

use std::future::Future;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

type Built = Result<axum::Router, Box<dyn std::error::Error>>;

fn serve_and_fetch(spec_path: &str, app: impl Future<Output = Built> + Send + 'static) -> String {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let address = listener.local_addr().unwrap();
    let server = runtime.spawn(async move {
        let app = app.await.unwrap();
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let mut stream = TcpStream::connect(address).unwrap();
    let request =
        format!("GET {spec_path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut raw = String::new();
    let read = stream.read_to_string(&mut raw);
    if server.is_finished() {
        runtime.block_on(server).unwrap();
    }
    read.unwrap();
    let (head, body) = raw.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(!head.to_ascii_lowercase().contains("chunked"), "{head}");
    body.to_string()
}

macro_rules! served_example {
    ($name:ident, $file:literal, $app:expr) => {
        served_example!($name, $file, $app, "/openapi/json");
    };
    ($name:ident, $file:literal, $app:expr, $spec_path:literal) => {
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

            pub async fn build() -> super::Built {
                $app
            }
        }

        #[test]
        fn $name() {
            common::pin_text(&serve_and_fetch($spec_path, $name::build()));
        }
    };
}

#[cfg(all(feature = "macros", feature = "sse"))]
served_example!(event_stream_example, "event_stream.rs", app());

#[cfg(all(feature = "macros", feature = "ws"))]
served_example!(websocket_example, "websocket.rs", app());

#[cfg(all(feature = "macros", feature = "multipart"))]
served_example!(upload_example, "upload.rs", app());

served_example!(mounted_example, "mounted.rs", app(), "/api/openapi/json");

#[cfg(all(feature = "macros", feature = "extra"))]
served_example!(typed_paths_example, "typed_paths.rs", app());

#[cfg(all(feature = "macros", feature = "extra"))]
served_example!(responses_example, "responses.rs", app());

#[cfg(all(feature = "macros", feature = "extra", feature = "multipart"))]
served_example!(errors_example, "errors.rs", app());

#[cfg(all(feature = "macros", feature = "extra", feature = "multipart"))]
served_example!(inputs_example, "inputs.rs", app());

#[cfg(feature = "macros")]
served_example!(
    webhooks_example,
    "webhooks.rs",
    Ok(app(OpenApiVersion::default()).try_finish(())?)
);

#[cfg(all(feature = "macros", feature = "extra"))]
served_example!(
    multiple_documents_example,
    "multiple_documents.rs",
    Ok(app(StaffPassword("compat".to_string()))?)
);

#[cfg(all(feature = "macros", feature = "sse"))]
#[test]
fn a_busy_old_port_is_not_the_servers_port() {
    if let Ok(decoy) = std::net::TcpListener::bind("127.0.0.1:3002") {
        std::thread::spawn(move || {
            for stream in decoy.incoming() {
                let mut stream = stream.unwrap();
                let mut seen = [0u8; 1024];
                let _ = stream.read(&mut seen);
                let body = "{\"decoy\":true}";
                let reply = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
    }

    let served = serve_and_fetch("/openapi/json", event_stream_example::build());

    assert!(served.contains("Event stream API"), "{served}");
}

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

    pub async fn build() -> super::Built {
        app()
    }
}

#[cfg(all(feature = "macros", feature = "garde", feature = "jwt", feature = "ts"))]
#[test]
fn readme_example() {
    if std::env::var_os("API_KEY").is_some() {
        common::pin_text(&serve_and_fetch("/openapi/json", readme::build()));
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
