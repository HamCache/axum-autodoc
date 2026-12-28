# Contributing to axum-autodoc

Thanks for taking the time to help. Bug reports, missing extractors, docs fixes and new examples are all welcome.

## Where to start

- **Found a bug?** Open a [bug report](https://github.com/HamCache/axum-autodoc/issues/new?template=bug_report.yml). A handler signature and the document you expected is the most useful thing you can include.
- **An axum or axum-extra type is not documented?** Open a [missing type request](https://github.com/HamCache/axum-autodoc/issues/new?template=missing_type.yml). The [coverage table](https://axum-autodoc.hamcache.work/guide/inference#axum-and-axum-extra-coverage) lists what is covered today.
- **Have a question or an idea?** Start a [discussion](https://github.com/HamCache/axum-autodoc/discussions).
- **Looking for something to work on?** Issues labelled [`good first issue`](https://github.com/HamCache/axum-autodoc/labels/good%20first%20issue) and [`help wanted`](https://github.com/HamCache/axum-autodoc/labels/help%20wanted) are a good place to begin. Comment on the issue so nobody else starts the same work.

For a larger change, open an issue first so we can agree on the approach before you write the code.

## Setting up

You need [rustup](https://rustup.rs). The repository pins its toolchain in `rust-toolchain.toml`, so `cargo` picks the right version on its own. The end-to-end tests and the docs site also need [Bun](https://bun.sh).

```sh
git clone https://github.com/HamCache/axum-autodoc
cd axum-autodoc
cargo test --workspace --all-features
```

## Before you open a pull request

CI runs the same commands, with `CARGO_BUILD_WARNINGS=deny` set so a compiler warning fails the build, so running them the same way locally saves a round trip:

```sh
export CARGO_BUILD_WARNINGS=deny
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
```

The crate must also build with documentation compiled out:

```sh
AXUM_AUTODOC_ENABLED=false cargo test --workspace --all-features
```

If you changed what goes into the OpenAPI document or the TypeScript client, run the end-to-end checks too. They lint the served document with Redocly, type-check the generated client with `tsc --strict` and call a running server from Bun:

```sh
cargo run -p axum-autodoc --example users --all-features &
cd e2e && bun install && bun run test
```

If you changed the docs site, check that every snippet still compiles and the site builds:

```sh
cd docs && bun install && bun run check:snippets && bun run build
```

## Writing the change

- **Compatibility fixtures.** Every example and test router's document is pinned byte for byte, one JSON file per test file in `axum-autodoc/tests`. A failing comparison means the document changed: fix the code, never the fixture. Two variables write fixtures, and only when a change is meant to alter a document: `AXUM_AUTODOC_CAPTURE_COMPAT=1 cargo test -p axum-autodoc --all-features --test {name}` writes only the entries that are missing and leaves every existing one as it is (use it for a new test), and `AXUM_AUTODOC_RECAPTURE_COMPAT=1` overwrites the entries the run reaches (use it only when you changed a document on purpose, then review the diff of the fixture file and say why in the pull request).
- **Examples.** Each example opens with a `// Run:` line holding its `cargo run` command. The examples `document_compat` serves build their router in `fn app() -> Result<Router, Box<dyn Error>>` and `main` binds the port, so the test can bind port 0 itself: keep that shape.
- **Startup bench and allocation counts.** `bench/` is a standalone crate (not published): `cargo run --release --manifest-path bench/Cargo.toml -- --sizes 10,100,1000` prints the median `finish()` and `document()` times, and CI fails when `finish()` at 1,000 routes reaches 2 s. `axum-autodoc/tests/allocations.rs` pins exact per-request allocation counts, so a change that adds an allocation on those paths fails and its count is updated on purpose. `axum-autodoc/tests/properties.rs` holds the proptest properties; the client-name property needs `tsc` and is skipped without it.
- **Tests.** Integration tests live in `axum-autodoc/tests`, one file per area (`responses.rs`, `validation.rs`, `typescript.rs`, ...). A bug fix should come with a test that fails without it. Compile-fail tests for the macros live in `axum-autodoc-macros/tests/ui`.
- **Architecture.** The crate is hexagonal: `domain` depends only on serde and thiserror, `application` assembles the document, and `adapters` holds everything that touches axum, schemars, garde and the outside world. See the [architecture guide](https://axum-autodoc.hamcache.work/guide/architecture).
- **Vocabulary.** [`CONTEXT.md`](CONTEXT.md) defines the terms used in the code and docs (documented route, hidden route, excluded route, ...). Please use them in names, comments and docs.
- **Changelog.** Add a line under `## [Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md) for anything a user would notice.
- **MSRV.** Supported Rust: 1.89 or later (MSRV), tested on 1.100.0 and the latest 1.100.x. CI checks the minimum, so avoid newer language or library features.
- **Public API.** Only the root items and the `openapi`, `routing`, `error` and `with_validator` modules are public. If your change adds to them, say so in the pull request.

## License

By contributing, you agree that your contributions are dual-licensed under the [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE) licenses, the same as the project, without any additional terms or conditions.
