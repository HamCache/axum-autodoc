base: 88c7dec2a97654d591f4e29052db6dd2a9ef480c
head: 64115bf529f63629346693f3119bea3fb3957947
range: 88c7dec2a976..working tree
commits: 2
  fac5a52b76c5 Fix round 3: what Option<Auth<C>> sees, and where ExpectedApiKey lives
      Over HTTP a bare Bearer header reaches the handler as None, since the
      parser trims its trailing space; MissingCredentials now says so instead
      of claiming a refusal. The getting-started and home pages link
      ExpectedApiKey's own line.
  64115bf529f6 Fix round 3: what Option<Auth<C>> sees, and where ExpectedApiKey lives
      Over HTTP a bare Bearer header reaches the handler as None, since the
      parser trims its trailing space; MissingCredentials now says so instead
      of claiming a refusal. The getting-started and home pages link
      ExpectedApiKey's own line.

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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4/spec-team.txt
