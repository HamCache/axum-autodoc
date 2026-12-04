# Rules for axum-autodoc 0.3.5 builders and reviewers

The repository has no hamcache stack skill (Rust); these are the rules it enforces, each with the file it comes from.

- Toolchain 1.100 from `rust-toolchain.toml`; MSRV 1.89 (`Cargo.toml` `rust-version`), checked by CI's `cargo check --workspace --all-features --all-targets` on 1.89 (`.github/workflows/ci.yml`). No language or std feature newer than 1.89.
- Edition 2024, resolver 3 (`Cargo.toml`).
- `RUSTFLAGS=-D warnings` and `CARGO_BUILD_WARNINGS=deny` (`.github/workflows/ci.yml`, CONTRIBUTING.md): no warning anywhere.
- `cargo fmt --all --check` (`rustfmt.toml`) and `cargo clippy --workspace --all-targets --all-features -- -D warnings` (`clippy.toml`, `[workspace.lints]` in `Cargo.toml`).
- Tests: `cargo test --workspace --all-features`, `--no-default-features`, default features, and `AXUM_AUTODOC_ENABLED=false cargo test --workspace --all-features` (the disabled build; every documented type has an empty twin under `src/adapters/inbound/http/disabled/`) (CONTRIBUTING.md, ci.yml).
- CI's feature matrix runs clippy and tests with each feature alone: `garde`, `jwt`, `macros`, `ts`, `extra`, `sse`, `ws`, `multipart`, `test-client` (ci.yml `check` job). A change behind a feature compiles with that feature alone.
- `cargo doc --workspace --all-features --no-deps` with `RUSTDOCFLAGS=-D warnings` (ci.yml).
- Examples build under their `required-features` alone (ci.yml, the `cargo check -p axum-autodoc --example …` list).
- Byte-identical documents: the compat fixtures in `axum-autodoc/tests/fixtures/` pin every example and test router's served document and client byte for byte, key order included (`tests/document_compat.rs`, CHANGELOG Unreleased). They change only when a plan item says so. `AXUM_AUTODOC_CAPTURE_COMPAT` and `AXUM_AUTODOC_RECAPTURE_COMPAT` re-capture them: never use them to make a red fixture green.
- Patch release (CHANGELOG policy): no public item removed or renamed, no new required setting; additions only (plan adr.html D2). Everything not exported stays crate-private.
- Hexagonal layout: `domain/` has no axum, `application/` the services, `adapters/inbound/http` axum, `adapters/outbound` schemas, typescript, jwt, docs page (docs/guide/architecture.md).
- Docs: guide pages in `docs/guide/*.md` with frontmatter; Rust snippets checked by `cd docs && bun run check:snippets`, TS snippets by `cd e2e && bun ../docs/check-ts-snippets.ts` (docs.yml, ci.yml).
- The packages exclude `/tests/` (`axum-autodoc/Cargo.toml` `exclude`); CI's `package` job fails when `cargo package --workspace --list` names a test path. A new bench or helper crate must stay out of the published packages.
- Comments: none by default (hamcache `autopilot/references/no-comments.md`); rustdoc on public items is documentation, not comments, and every public item has it (CHANGELOG 0.3.3).
