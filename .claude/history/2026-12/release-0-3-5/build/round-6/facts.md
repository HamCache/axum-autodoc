base: 8a2ea8fd54c7e17e357f6f91bc1875f673c31fc9
head: 92bbc9ec06e90e84dd0c509af1d5568fdbdafc7f
range: 8a2ea8fd54c7..working tree
commits: 2
  6d5b6a5eb1a7 MissingCredentials: say when a bare Bearer is refused
      A bare Bearer from an HTTP client reaches Option<Auth<C>> as None, while
      a header built in a test as "Bearer " with its trailing space is refused
      with MissingCredentials. The rustdoc now states both.
  92bbc9ec06e9 MissingCredentials: say when a bare Bearer is refused
      A bare Bearer from an HTTP client reaches Option<Auth<C>> as None, while
      a header built in a test as "Bearer " with its trailing space is refused
      with MissingCredentials. The rustdoc now states both.

size whole: 1 files, +1 -1 (2 changed lines), tier small
size production: 1 files, +1 -1 (2 changed lines), tier small

changed files:
  M  +1 -1  axum-autodoc/src/domain/errors.rs

languages: rs 1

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
  spec-spec.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/plan/spec.html
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-6/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-6/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-6/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-6/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-6/spec-team.txt
