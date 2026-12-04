base: 335c2f03841dda2304e01137bd81141cb2cff1c6
head: 88c7dec2a97654d591f4e29052db6dd2a9ef480c
range: 335c2f03841d..working tree
commits: 2
  56db6cbe0b53 Fix round 2: optional auth, export condition, workarounds, comparison
      MissingCredentials says an empty bearer token is still refused when the
      handler takes Option<Auth<C>>. The export errors name when export_ts
      runs. The getting-started and home snippets say where AppState and
      ExpectedApiKey come from. The axum-extra workarounds were compiled: the
      InternalServerError one now implements DocError::responses, a status
      tuple is documented as default, and MultipartForm names its real path.
      The comparison table says a "no" means the crate's documentation does
      not mention it. perf.yml runs the bench's own tests.
  88c7dec2a976 Fix round 2: optional auth, export condition, workarounds, comparison
      MissingCredentials says an empty bearer token is still refused when the
      handler takes Option<Auth<C>>. The export errors name when export_ts
      runs. The getting-started and home snippets say where AppState and
      ExpectedApiKey come from. The axum-extra workarounds were compiled: the
      InternalServerError one now implements DocError::responses, a status
      tuple is documented as default, and MultipartForm names its real path.
      The comparison table says a "no" means the crate's documentation does
      not mention it. perf.yml runs the bench's own tests.

size whole: 7 files, +11 -7 (18 changed lines), tier default
size production: 3 files, +5 -3 (8 changed lines), tier small

changed files:
  M  +2 -0  .github/workflows/perf.yml
  M  +2 -2  axum-autodoc/src/application/publish_service.rs
  M  +1 -1  axum-autodoc/src/domain/errors.rs
  M  +1 -1  docs/guide/getting-started.md
  M  +2 -2  docs/guide/inference.md
  M  +1 -1  docs/guide/why.md
  M  +2 -0  docs/index.md

languages: md 4, rs 2, yml 1

packages:
  .: no stack skill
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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-3/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-3/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-3/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-3/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-3/spec-team.txt
