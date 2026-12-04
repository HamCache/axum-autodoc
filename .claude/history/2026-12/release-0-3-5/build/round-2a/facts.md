base: 995be5ba82c955e9523647b12f11ba3b04440f7f
head: 335c2f03841dda2304e01137bd81141cb2cff1c6
range: 995be5ba82c9..working tree
commits: 12
  148bdf054647 Fix round 1c: release gate, readme run line, CI and bench checks
      The release job now tags the exact commit the CI gate checked, not a
      ref resolved again later. The readme example's run line sets API_KEY,
      the semver check compares against the latest release, CI installs the
      e2e TypeScript compiler so the client type-check property runs, the
      README states the feature matrix and the validated extractors exactly,
      and the startup bench rejects a finish limit without the 1000-route
      size.
  6da9fb42539f Fix round 1c: release gate, readme run line, CI and bench checks
      The release job now tags the exact commit the CI gate checked, not a
      ref resolved again later. The readme example's run line sets API_KEY,
      the semver check compares against the latest release, CI installs the
      e2e TypeScript compiler so the client type-check property runs, the
      README states the feature matrix and the validated extractors exactly,
      and the startup bench rejects a finish limit without the 1000-route
      size.
  2eee6bc83042 Correct and complete the existing guide pages
      Install shows a minimal Cargo.toml, the smallest program is hello.rs,
      the router snippets use fn app() with try_finish, and the axum floor
      reads 0.8.4. The pages gain the 401 body, the body and message size
      defaults, the AXUM_AUTODOC_ENABLED parsing rules, the Swagger base-URL
      form of .cdn(..), integrity hashes and caching of the docs routes, and
      links to the new Production, Troubleshooting, Migrating and Upgrading
      pages. Every Rust snippet in the guide now matches a compiled example.
      The forms the coverage tables do not pin (unit, Infallible, a status
      tuple, TypedHeader and the cookie jars alone) are listed under their
      own heading, so the tables stay in step with the parity and wire tests.
  7a817a7afd7d Correct and complete the existing guide pages
      Install shows a minimal Cargo.toml, the smallest program is hello.rs,
      the router snippets use fn app() with try_finish, and the axum floor
      reads 0.8.4. The pages gain the 401 body, the body and message size
      defaults, the AXUM_AUTODOC_ENABLED parsing rules, the Swagger base-URL
      form of .cdn(..), integrity hashes and caching of the docs routes, and
      links to the new Production, Troubleshooting, Migrating and Upgrading
      pages. Every Rust snippet in the guide now matches a compiled example.
      The forms the coverage tables do not pin (unit, Infallible, a status
      tuple, TypedHeader and the cookie jars alone) are listed under their
      own heading, so the tables stay in step with the parity and wire tests.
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

size whole: 12 files, +103 -21 (124 changed lines), tier fan-out
size production: 8 files, +65 -18 (83 changed lines), tier fan-out

changed files:
  M  +4 -1  .github/workflows/ci.yml
  M  +5 -1  .github/workflows/release.yml
  M  +8 -6  CHANGELOG.md
  M  +6 -6  README.md
  M  +1 -1  axum-autodoc/examples/readme.rs
  M  +1 -1  axum-autodoc/examples/users/main.rs
  M  +35 -0  axum-autodoc/tests/readme_hello.rs
  M  +39 -1  bench/src/main.rs
  M  +1 -1  docs/.vitepress/config.mts
  M  +1 -1  docs/guide/examples.md
  M  +1 -1  docs/guide/existing-app.md
  M  +1 -1  docs/guide/troubleshooting.md

languages: md 5, rs 4, yml 2, mts 1

packages:
  .: no stack skill
  axum-autodoc: no stack skill
  bench: no stack skill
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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2a/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2a/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2a/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2a/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-2a/spec-team.txt
