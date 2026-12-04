base: e58776a8be4085cab6cf99964182d8d0fafbdd4b
head: 50d329ad7ddbd97f7caef92de741b31f17c48f69
range: e58776a8be40..working tree
commits: 6
  6d497a6bf131 Pin the Scalar palette by value and narrow the changelog summary
      The escaping test passed even when nothing was escaped, since the
      palette holds no <, > or &. The test now parses the configuration the
      page hands to Scalar and checks that customCss equals
      scalar-theme.css and theme is "none"; the gradient test reads the
      same parsed value. The 0.3.5 summary now says only a revived field or
      a oneOf variant key named like an Object.prototype member changes a
      client, and that the default Scalar page's HTML changes.
  32654f098213 Pin the Scalar palette by value and narrow the changelog summary
      The escaping test passed even when nothing was escaped, since the
      palette holds no <, > or &. The test now parses the configuration the
      page hands to Scalar and checks that customCss equals
      scalar-theme.css and theme is "none"; the gradient test reads the
      same parsed value. The 0.3.5 summary now says only a revived field or
      a oneOf variant key named like an Object.prototype member changes a
      client, and that the default Scalar page's HTML changes.
  cecf1b774f92 Re-measure the performance page's sizes on the final code
      The default docs page grew from 491 B to 3,476 B with the Scalar
      palette and gradient, and the binaries grew with the embedded
      stylesheet. The served sizes, the router bench and the binary sizes
      are re-measured at ad85b39, and every table names the commit it was
      measured at. The router bench ran at a higher machine load than
      before, and the page says so.
  a779571fd81c Re-measure the performance page's sizes on the final code
      The default docs page grew from 491 B to 3,476 B with the Scalar
      palette and gradient, and the binaries grew with the embedded
      stylesheet. The served sizes, the router bench and the binary sizes
      are re-measured at ad85b39, and every table names the commit it was
      measured at. The router bench ran at a higher machine load than
      before, and the page says so.
  8f9e04b0d80a Carry the own-helper bit with each reviver's text
      The flag that appends runtime_own.ts was set while revivers were
      computed, so a part computed and then dropped (a shadowed oneOf
      variant, the other variants a oneOf returns, a discarded inline
      branch) still set it, and a client that calls no own-property helper
      gained the file. Every reviver is now a Reviver { text, own }; a bit
      is kept only for parts that end up in the written text, and the
      client decides the flag from the operations, sockets and components
      it writes. The Cell and its save-and-restore helper are gone.
  50d329ad7ddb Carry the own-helper bit with each reviver's text
      The flag that appends runtime_own.ts was set while revivers were
      computed, so a part computed and then dropped (a shadowed oneOf
      variant, the other variants a oneOf returns, a discarded inline
      branch) still set it, and a client that calls no own-property helper
      gained the file. Every reviver is now a Reviver { text, own }; a bit
      is kept only for parts that end up in the written text, and the
      client decides the flag from the operations, sockets and components
      it writes. The Cell and its save-and-restore helper are gone.

size whole: 5 files, +355 -147 (502 changed lines), tier fan-out
size production: 2 files, +156 -108 (264 changed lines), tier default

changed files:
  M  +1 -1  CHANGELOG.md
  M  +155 -107  axum-autodoc/src/adapters/outbound/typescript/client.rs
  M  +27 -19  axum-autodoc/tests/features.rs
  M  +152 -0  axum-autodoc/tests/typescript_runtime.rs
  M  +20 -20  docs/guide/performance.md

languages: rs 3, md 2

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
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-4/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-4/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-4/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-4/spec-team.txt
