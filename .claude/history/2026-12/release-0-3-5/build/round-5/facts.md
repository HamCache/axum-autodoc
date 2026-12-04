base: 64115bf529f63629346693f3119bea3fb3957947
head: 8a2ea8fd54c7e17e357f6f91bc1875f673c31fc9
range: 64115bf529f6..working tree
commits: 2
  a02c48b4ba62 Fix round 4: list every case Option<Auth<C>> reads as no token
      MissingCredentials names each request that reaches Option<Auth<C>> as
      None, a header value that is not ASCII text among them, and says a
      Bearer header with an ASCII token is checked. The AppState link covers
      its FromRef impl.
  8a2ea8fd54c7 Fix round 4: list every case Option<Auth<C>> reads as no token
      MissingCredentials names each request that reaches Option<Auth<C>> as
      None, a header value that is not ASCII text among them, and says a
      Bearer header with an ASCII token is checked. The AppState link covers
      its FromRef impl.

size whole: 3 files, +3 -3 (6 changed lines), tier small
size production: 1 files, +1 -1 (2 changed lines), tier small

changed files:
  M  +1 -1  axum-autodoc/src/domain/errors.rs
  M  +1 -1  docs/guide/getting-started.md
  M  +1 -1  docs/index.md

languages: md 2, rs 1

packages:
  axum-autodoc: no stack skill
  docs: no stack skill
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
  spec-spec.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/plan/spec.html
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-5/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-5/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-5/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-5/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-5/spec-team.txt
