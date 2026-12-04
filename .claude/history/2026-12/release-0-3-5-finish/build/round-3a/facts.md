base: 099469d90efa31bef7765a080411f46712e9ba17
head: e58776a8be4085cab6cf99964182d8d0fafbdd4b
range: 099469d90efa..working tree
commits: 7
  37e76229c73d Add a gentle background gradient to the default Scalar page
      The default palette now paints the page behind the sidebar and the
      content with a soft gradient: a lavender mist into a pale blue-violet
      in light mode, blue-grey into a deep lavender in dark mode, fixed to
      the viewport so scrolling shows no band. Panels, cards, code blocks
      and buttons keep their solid surfaces, and every text and method
      colour stays at 5:1 or more against both ends of the gradient.
  6f07c498fca6 Add a gentle background gradient to the default Scalar page
      The default palette now paints the page behind the sidebar and the
      content with a soft gradient: a lavender mist into a pale blue-violet
      in light mode, blue-grey into a deep lavender in dark mode, fixed to
      the viewport so scrolling shows no band. Panels, cards, code blocks
      and buttons keep their solid surfaces, and every text and method
      colour stays at 5:1 or more against both ends of the gradient.
  0a8c8c801fc4 Set the own-helper flag only from revivers the client writes
      The flag that appends runtime_own.ts was set by every reviver the
      renderer computed, including the fixpoint pass over every component,
      components the client never reaches and the request-type check. A
      date field named like an Object.prototype member in a request-only or
      unreached component therefore appended the file to a client that
      calls no own-property helper. Computing a reviver now leaves the flag
      as it was; only revivers written into the client set it.
  ad85b39c2b0c Set the own-helper flag only from revivers the client writes
      The flag that appends runtime_own.ts was set by every reviver the
      renderer computed, including the fixpoint pass over every component,
      components the client never reaches and the request-type check. A
      date field named like an Object.prototype member in a request-only or
      unreached component therefore appended the file to a client that
      calls no own-property helper. Computing a reviver now leaves the flag
      as it was; only revivers written into the client set it.
  2344f4b7a2ff Pin the Scalar palette by value and narrow the changelog summary
      The escaping test passed even when nothing was escaped, since the
      palette holds no <, > or &. The test now parses the configuration the
      page hands to Scalar and checks that customCss equals
      scalar-theme.css and theme is "none"; the gradient test reads the
      same parsed value. The 0.3.5 summary now says only a revived field or
      a oneOf variant key named like an Object.prototype member changes a
      client, and that the default Scalar page's HTML changes.
  a6eb381eea79 Pin the Scalar palette by value and narrow the changelog summary
      The escaping test passed even when nothing was escaped, since the
      palette holds no <, > or &. The test now parses the configuration the
      page hands to Scalar and checks that customCss equals
      scalar-theme.css and theme is "none"; the gradient test reads the
      same parsed value. The 0.3.5 summary now says only a revived field or
      a oneOf variant key named like an Object.prototype member changes a
      client, and that the default Scalar page's HTML changes.
  e58776a8be40 Revert "Pin the Scalar palette by value and narrow the changelog summary"
      This reverts commit a6eb381eea79c2bf73a8fec9f253e361d57c6aba, reversing
      changes made to ad85b39c2b0cb6dd5b4a68a248b9e3723e5d712f.

size whole: 5 files, +116 -18 (134 changed lines), tier default
size production: 3 files, +41 -18 (59 changed lines), tier small

changed files:
  M  +1 -1  CHANGELOG.md
  M  +11 -1  axum-autodoc/src/adapters/outbound/scalar-theme.css
  M  +29 -16  axum-autodoc/src/adapters/outbound/typescript/client.rs
  M  +23 -0  axum-autodoc/tests/features.rs
  M  +52 -0  axum-autodoc/tests/typescript_runtime.rs

languages: rs 3, css 1, md 1

packages:
  .: no stack skill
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
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-3a/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-3a/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-3a/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-3a/spec-team.txt
