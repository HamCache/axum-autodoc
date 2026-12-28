# axum-autodoc

A published Rust crate that generates an OpenAPI 3.2 document, a Scalar or Swagger UI page and a typed TypeScript client from plain axum handlers. Its users are Rust developers building axum services.

## Layout

- `axum-autodoc/`: the library. `src/domain` (document model, no axum), `src/application` (assembles and publishes the document), `src/adapters` (axum, schemars, garde, JWT, TypeScript rendering). `src/adapters/inbound/http/disabled/` holds the twins used when documentation is compiled out.
- `axum-autodoc-macros/`: `#[api]`, `#[api_impl]`, `#[derive(DocError)]`.
- `docs/`: the VitePress site. `e2e/`: Bun checks of the served document and client.
- `bench/` and `downstream/`: standalone crates outside the workspace, not published.
- `CONTEXT.md`: the vocabulary to use in names, comments and docs.

## Checks before a change is done

```sh
export CARGO_BUILD_WARNINGS=deny
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
AXUM_AUTODOC_ENABLED=false cargo test --workspace --all-features
```

`CONTRIBUTING.md` has the end-to-end, docs snippet and bench commands.

## Rules

- Build each feature on its own new branch and merge it into `main`. Never push to `main` directly.
- A breaking change needs a deprecation in an earlier release first.
- A new public item also needs its form in the disabled build.
- Fixtures pin documents byte for byte. When a comparison fails, fix the code; recapture only when the document was meant to change (see `CONTRIBUTING.md`).
- A user-visible change gets a line under `## [Unreleased]` in `CHANGELOG.md`.
- The MSRV is Rust 1.89.

@.hamcache/memory/MEMORY.md
