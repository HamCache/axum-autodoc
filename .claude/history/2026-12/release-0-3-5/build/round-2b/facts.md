base: 7a817a7afd7dd7d29a27fcb81fea73103c78b7df
head: 335c2f03841dda2304e01137bd81141cb2cff1c6
range: 7a817a7afd7d..working tree
commits: 8
  257e18c81327 Fix round 1e: guide facts on aud, versions, export and docs routes
      The auth guide says a token carrying aud is refused until the expected
      audience is set, and how to set it. Compatibility says an
      openapi_version outside 3.0 to 3.2 makes no valid document and lists
      every dependency floor. The app() snippets define their state, the
      export_ts note names when it fails, and a map_router route on a docs
      path is a panic only for a GET.
  105c5411b964 Fix round 1e: guide facts on aud, versions, export and docs routes
      The auth guide says a token carrying aud is refused until the expected
      audience is set, and how to set it. Compatibility says an
      openapi_version outside 3.0 to 3.2 makes no valid document and lists
      every dependency floor. The app() snippets define their state, the
      export_ts note names when it fails, and a map_router route on a docs
      path is a panic only for a GET.
  5c50c0ad2d57 Fix round 1d: changelog links and claims, docs-route collisions, README
      The changelog gains its 0.3.5 compare link, states the startup range,
      the semver baseline and the __proto__ exception as they are, and lists
      the guide text added for what the crate already did. The existing-app
      and troubleshooting pages say a map_router route on a docs path panics
      only for a GET. The users example names its fourth variable, the
      README's router snippet is taken from a compiled example and its garde
      row names Headers and Cookies, and a test keeps the crate page's hello
      program equal to examples/hello.rs.
  e5d548d9d00c Fix round 1d: changelog links and claims, docs-route collisions, README
      The changelog gains its 0.3.5 compare link, states the startup range,
      the semver baseline and the __proto__ exception as they are, and lists
      the guide text added for what the crate already did. The existing-app
      and troubleshooting pages say a map_router route on a docs path panics
      only for a GET. The users example names its fourth variable, the
      README's router snippet is taken from a compiled example and its garde
      row names Headers and Cookies, and a test keeps the crate page's hello
      program equal to examples/hello.rs.
  9d14801b5e0e Route details: a map_router collision panics only for a GET
      The page said any path added through map_router that collides with a
      docs route is axum's panic. Only a GET does; a route with another
      method is merged onto the docs path without a warning.
  b2e5bbb7a440 Route details: a map_router collision panics only for a GET
      The page said any path added through map_router that collides with a
      docs route is axum's panic. Only a GET does; a route with another
      method is merged onto the docs path without a warning.
  717cc07668c2 Rustdoc: tested examples on every exported error type
      Each error a user can meet now shows where it comes from and how to
      read it: the body and validation rejections, the auth errors, the
      finish and export errors, and the JWT key and signing errors. JwtKeys
      says that a token carrying aud is refused until the expected audience
      is set, with a test showing both ways to accept it.
  335c2f03841d Rustdoc: tested examples on every exported error type
      Each error a user can meet now shows where it comes from and how to
      read it: the body and validation rejections, the auth errors, the
      finish and export errors, and the JWT key and signing errors. JwtKeys
      says that a token carrying aud is refused until the expected audience
      is set, with a test showing both ways to accept it.

size whole: 11 files, +360 -7 (367 changed lines), tier fan-out
size production: 4 files, +326 -1 (327 changed lines), tier default

changed files:
  M  +82 -0  axum-autodoc/src/adapters/outbound/jwt.rs
  M  +45 -0  axum-autodoc/src/application/authenticate_error.rs
  M  +31 -0  axum-autodoc/src/application/publish_service.rs
  M  +168 -1  axum-autodoc/src/domain/errors.rs
  M  +1 -1  docs/guide/auth.md
  M  +9 -1  docs/guide/compatibility.md
  M  +1 -1  docs/guide/documentation-page.md
  M  +11 -1  docs/guide/getting-started.md
  M  +1 -1  docs/guide/route-details.md
  M  +1 -1  docs/guide/typescript-client.md
  M  +10 -0  docs/index.md

languages: md 7, rs 4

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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2b/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2b/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2b/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2b/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2b/spec-team.txt
