base: 0556749e7c97432210f447765d4aa58dade7333e
head: 9f06909aa18c9e587a3e1cc8007bf7a36264e19b
range: 0556749e7c97..working tree
commits: 2
  8688b9bd1054 Gate test helpers on the features whose tests use them
      CI runs clippy with -D warnings for each feature on its own, and the
      test-only counters in router.rs, the TcpListener import of
      document_compat.rs and the shared helpers of properties.rs and
      allocations.rs were unused under some of those sets. Each is now gated
      on the features of the tests that call it, and the non-ts
      client_renderer moves above the test modules.
  9f06909aa18c Gate test helpers on the features whose tests use them
      CI runs clippy with -D warnings for each feature on its own, and the
      test-only counters in router.rs, the TcpListener import of
      document_compat.rs and the shared helpers of properties.rs and
      allocations.rs were unused under some of those sets. Each is now gated
      on the features of the tests that call it, and the non-ts
      client_renderer moves above the test modules.

size whole: 4 files, +20 -12 (32 changed lines), tier default
size production: 1 files, +9 -10 (19 changed lines), tier small

changed files:
  M  +9 -10  axum-autodoc/src/adapters/inbound/http/router.rs
  M  +5 -0  axum-autodoc/tests/allocations.rs
  M  +2 -2  axum-autodoc/tests/document_compat.rs
  M  +4 -0  axum-autodoc/tests/properties.rs

languages: rs 4

packages:
  axum-autodoc: no stack skill
typescript-best-practices: no

binding rules:
  .github/workflows/ci.yml
  .github/workflows/docs.yml
  .github/workflows/perf.yml
  .github/workflows/release.yml
  .github/workflows/sri.yml
  CONTRIBUTING.md
  Cargo.toml
  axum-autodoc/Cargo.toml
  clippy.toml
  deny.toml
  rust-toolchain.toml
  rustfmt.toml

spec texts:
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-ci/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-ci/build/round-1/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-ci/build/round-1/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-ci/build/round-1/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-ci/build/round-1/spec-team.txt
