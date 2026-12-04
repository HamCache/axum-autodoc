base: c89da75e073934c31627725ec97bba8eee112ba6
head: a97d92833c96a7f9cbfab0ffd5627732014b5e90
range: c89da75e0739..working tree
commits: 12
  64e80103c56d Check that the pinned CDN files allow cross-origin loads
      The docs page loads the default Scalar and Swagger UI files with
      integrity and crossorigin, which the browser refuses unless the CDN
      answers with Access-Control-Allow-Origin. The SRI workflow now requests
      each pinned file with an Origin header and fails unless the response
      allows it.
  feb6e14fb3bf Check that the pinned CDN files allow cross-origin loads
      The docs page loads the default Scalar and Swagger UI files with
      integrity and crossorigin, which the browser refuses unless the CDN
      answers with Access-Control-Allow-Origin. The SRI workflow now requests
      each pinned file with an Origin header and fails unless the response
      allows it.
  71d697fdcb8c Pass export_rendered_client the rendered text, not a Result
      The method took a Result<&str, ClientDisabled> so that each caller
      built one with as_deref and map_err. It now takes the text and writes
      it, like export_spec, and try_finish turns a missing renderer into
      ExportClientError::Disabled itself. A test covers that path in a build
      without the ts feature, which the unit test no longer reaches.
  6fdf5d0a481b Pass export_rendered_client the rendered text, not a Result
      The method took a Result<&str, ClientDisabled> so that each caller
      built one with as_deref and map_err. It now takes the text and writes
      it, like export_spec, and try_finish turns a missing renderer into
      ExportClientError::Disabled itself. A test covers that path in a build
      without the ts feature, which the unit test no longer reaches.
  c1a3f1407353 Refuse a non-ASCII Bearer header under Option<Auth<C>>
      Option<Auth<C>> read the scheme through to_str, so a header that was not
      ASCII text counted as no token and the handler ran anonymously, while
      Auth<C> refused the same header with 401. The optional extractor now
      reads the scheme from the raw bytes: a header that starts with
      "Bearer " goes on to authentication and gets the same 401. A non-ASCII
      header without that scheme is still anonymous. The MissingCredentials
      rustdoc and the auth guide's table say so.
  2b2e7c80199f Refuse a non-ASCII Bearer header under Option<Auth<C>>
      Option<Auth<C>> read the scheme through to_str, so a header that was not
      ASCII text counted as no token and the handler ran anonymously, while
      Auth<C> refused the same header with 401. The optional extractor now
      reads the scheme from the raw bytes: a header that starts with
      "Bearer " goes on to authentication and gets the same 401. A non-ASCII
      header without that scheme is still anonymous. The MissingCredentials
      rustdoc and the auth guide's table say so.
  b5f156d9b0a2 Write each test file's helper cfg once
      allocations.rs and properties.rs repeated one cfg predicate on every
      shared helper and import, so a new caller module had to edit each copy
      and a missed one failed only in a single-feature CI run. The helpers
      now live in one cfg-gated support module per file. Each file runs the
      same tests as before in every feature configuration.
  b8c31262704c Write each test file's helper cfg once
      allocations.rs and properties.rs repeated one cfg predicate on every
      shared helper and import, so a new caller module had to edit each copy
      and a missed one failed only in a single-feature CI run. The helpers
      now live in one cfg-gated support module per file. Each file runs the
      same tests as before in every feature configuration.
  43d5716a2a62 Performance page: CI runner start-up times and binary size
      The start-up table now comes from the startup job on a GitHub
      ubuntu-latest runner instead of a loaded 4-CPU machine, and a new
      section gives the stripped size of the hello example with the docs on,
      with AXUM_AUTODOC_ENABLED=false and for plain axum.
  91c4290b21d3 Performance page: CI runner start-up times and binary size
      The start-up table now comes from the startup job on a GitHub
      ubuntu-latest runner instead of a loaded 4-CPU machine, and a new
      section gives the stripped size of the hello example with the docs on,
      with AXUM_AUTODOC_ENABLED=false and for plain axum.
  76ca82db48b9 TypeScript client: check own properties for inherited names
      reviveObject and reviveVariants tested a field with `key in value`,
      which is true for any name on Object.prototype. An absent optional field
      named toString gained the inherited function as an own property, and a
      variant told apart by a key named constructor matched a response
      without it, so its date reviver did not run. A client whose field or
      variant key collides with an Object.prototype name now uses
      own-property helpers, appended to the runtime only then; every other
      client keeps its bytes.
  a97d92833c96 TypeScript client: check own properties for inherited names
      reviveObject and reviveVariants tested a field with `key in value`,
      which is true for any name on Object.prototype. An absent optional field
      named toString gained the inherited function as an own property, and a
      variant told apart by a key named constructor matched a response
      without it, so its date reviver did not run. A client whose field or
      variant key collides with an Object.prototype name now uses
      own-property helpers, appended to the runtime only then; every other
      client keeps its bytes.

size whole: 15 files, +472 -84 (556 changed lines), tier fan-out
size production: 9 files, +187 -33 (220 changed lines), tier fan-out

changed files:
  M  +40 -0  .github/workflows/sri.yml
  M  +4 -6  axum-autodoc/src/adapters/inbound/http/auth.rs
  M  +29 -2  axum-autodoc/src/adapters/inbound/http/router.rs
  M  +56 -11  axum-autodoc/src/adapters/outbound/typescript/client.rs
  M  +7 -1  axum-autodoc/src/adapters/outbound/typescript/mod.rs
  A  +23 -0  axum-autodoc/src/adapters/outbound/typescript/runtime_own.ts
  M  +20 -0  axum-autodoc/src/adapters/outbound/typescript/types.rs
  M  +7 -12  axum-autodoc/src/application/publish_service.rs
  M  +1 -1  axum-autodoc/src/domain/errors.rs
  M  +21 -23  axum-autodoc/tests/allocations.rs
  M  +31 -1  axum-autodoc/tests/auth.rs
  M  +15 -16  axum-autodoc/tests/properties.rs
  M  +189 -0  axum-autodoc/tests/typescript_runtime.rs
  M  +2 -0  docs/guide/auth.md
  M  +27 -11  docs/guide/performance.md

languages: rs 11, md 2, ts 1, yml 1

packages:
  .: no stack skill
  axum-autodoc: no stack skill
  docs: no stack skill
typescript-best-practices: yes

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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-1/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-1/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-1/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-1/spec-team.txt
