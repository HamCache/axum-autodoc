# R14: axum-extra types with no impl (for the docs pieces)

None of the eight is reachable through the axum-extra features axum-autodoc enables (measured by the extra-impls builder: `cargo tree -e features`, axum-extra 0.12.6's cfg gates, and an import test that failed with E0432 for each). Under Q2's default no feature is added, so each goes into the coverage table with its workaround. The workaround lines are the builder's reading of the API, not runs: check each before it is written.

| Type | axum-extra feature it needs | Workaround today |
| :--- | :--- | :--- |
| `Cached<T>` | `cached` | Take `T` directly, or a local newtype extractor implementing `FromRequestParts` and `DocInput` that delegates to `T`. |
| `JsonDeserializer<T>` | `json-deserializer` | Take `axum::Json<T>`, or a local newtype whose `DocInput` calls `<axum::Json<T> as DocInput>::describe`. |
| `InternalServerError<T>` | `error-response` | Return `(StatusCode::INTERNAL_SERVER_ERROR, body)`, a local error type with `DocOutput`, or `#[api(response(500, ..))]`. |
| `Scheme` | `scheme` | Read `uri().scheme()` from `Parts`, or a local newtype with an empty `DocInput`. |
| axum-extra `Multipart` | axum-extra's `multipart` | `axum::extract::Multipart` with `#[derive(Multipart)]` or `multipart::Form` (axum-autodoc's `multipart` feature). |
| `MultipartForm` (response) | axum-extra's `multipart` | Return `Response` with `#[api(response(200, content_type = "multipart/mixed"))]`, or a local `DocOutput` newtype. |
| `FileStream<S>` | `file-stream` | Return `axum::body::Body`, `([(CONTENT_TYPE, ..)], Body)` or `Attachment<Body>`. |
| `Protobuf<T>` | `protobuf` | Return `([(CONTENT_TYPE, "application/x-protobuf")], Bytes)`, or a local newtype with a binary schema. |

Note: there is no `disabled/extra.rs`; the disabled twins are the `mod empty` block at the bottom of `extra.rs`.
