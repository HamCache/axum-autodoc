base: 50d329ad7ddbd97f7caef92de741b31f17c48f69
head: f90cb8b10388f35d9b40c9d09cf1a1b078ab3c84
range: 50d329ad7ddb..working tree
commits: 2
  6811034a2e5e Bring the performance page and changelog in line with the final code
      The docs-on hello binary is 2,592,224 B at 50d329a, 1.21 MiB larger
      than plain axum, since the TypeScript client change after ad85b39.
      The page no longer calls ad85b39 the final code, and says the
      compile-time table's commit was not recorded. The 0.3.5 summary now
      names exactly which clients change: a revived field, or a required
      oneOf or anyOf variant key in a union that revives a field, named
      like an Object.prototype member.
  f90cb8b10388 Bring the performance page and changelog in line with the final code
      The docs-on hello binary is 2,592,224 B at 50d329a, 1.21 MiB larger
      than plain axum, since the TypeScript client change after ad85b39.
      The page no longer calls ad85b39 the final code, and says the
      compile-time table's commit was not recorded. The 0.3.5 summary now
      names exactly which clients change: a revived field, or a required
      oneOf or anyOf variant key in a union that revives a field, named
      like an Object.prototype member.

size whole: 2 files, +6 -6 (12 changed lines), tier small
size production: 1 files, +1 -1 (2 changed lines), tier small

changed files:
  M  +1 -1  CHANGELOG.md
  M  +5 -5  docs/guide/performance.md

languages: md 2

packages:
  .: no stack skill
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
  clippy.toml
  deny.toml
  rust-toolchain.toml
  rustfmt.toml

spec texts:
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-5/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-5/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-5/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-5/spec-team.txt
