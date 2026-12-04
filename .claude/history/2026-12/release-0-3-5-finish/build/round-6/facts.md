base: f90cb8b10388f35d9b40c9d09cf1a1b078ab3c84
head: 38705278ec80ddd07e5fc9dc72e70c2470cb45b5
range: f90cb8b10388..working tree
commits: 2
  ad3203a4909a Word the changelog exception and binary-size provenance exactly
      The client exception covers a union that revives anything, a date
      variant included, since variants_reviver emits reviveOwnVariants
      whenever any variant revives. The binary-size table names where each
      row was measured: the docs-on row at 50d329a, the disabled row again
      at f90cb8b (same code, same 1,343,704 B), and plain axum, which does
      not depend on this repository's commit.
  38705278ec80 Word the changelog exception and binary-size provenance exactly
      The client exception covers a union that revives anything, a date
      variant included, since variants_reviver emits reviveOwnVariants
      whenever any variant revives. The binary-size table names where each
      row was measured: the docs-on row at 50d329a, the disabled row again
      at f90cb8b (same code, same 1,343,704 B), and plain axum, which does
      not depend on this repository's commit.

size whole: 2 files, +2 -2 (4 changed lines), tier small
size production: 1 files, +1 -1 (2 changed lines), tier small

changed files:
  M  +1 -1  CHANGELOG.md
  M  +1 -1  docs/guide/performance.md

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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-6/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-6/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-6/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-6/spec-team.txt
