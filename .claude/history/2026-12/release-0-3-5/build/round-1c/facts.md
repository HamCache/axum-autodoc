base: 1d71e5b66a0bc6e8dd7ac7ad150b9d85627e1f2f
head: ebf5faca8bd72a01a532ca3533bf3340ab149c28
range: 1d71e5b66a0b..working tree
commits: 33
  661c797f861a Render the TypeScript client revivers in linear time
      The reviver loop rescanned every pending reviver over the whole growing
      client text on each pass, so a large API took tens of seconds to finish.
      Scan the body once and each reviver once as it is reached, keeping the
      same revivers in the same order. A __proto__ property or route segment
      is now a computed key in object literals, so it sets a field instead of
      the prototype; every other key keeps its bytes.
  0fba10fe8c5a Render the TypeScript client revivers in linear time
      The reviver loop rescanned every pending reviver over the whole growing
      client text on each pass, so a large API took tens of seconds to finish.
      Scan the body once and each reviver once as it is reached, keeping the
      same revivers in the same order. A __proto__ property or route segment
      is now a computed key in object literals, so it sets a field instead of
      the prototype; every other key keeps its bytes.
  30b1aeb6d649 Revert "Render the TypeScript client revivers in linear time"
      This reverts commit 0fba10fe8c5a4f03d46869bab0fed26ad0cf829f, reversing
      changes made to 1d71e5b66a0bc6e8dd7ac7ad150b9d85627e1f2f.
  71670fb617f3 Declare the dependency floors the crate builds on, and gate CI
      axum 0.8.0 to 0.8.3 lack Router::reset_fallback and axum-extra 0.12.0
      to 0.12.2 need the routing feature, so a lockfile holding them failed
      inside the crate. Raise each floor to the first version that resolves
      and compiles under -Z direct-minimal-versions on Rust 1.89.
      CI gains a minimal-versions job, cargo-deny, cargo-semver-checks against
      0.3.4, read-only permissions and dependabot; a release now needs a
      passing CI run on its sha.
  fdf00d632482 Declare the dependency floors the crate builds on, and gate CI
      axum 0.8.0 to 0.8.3 lack Router::reset_fallback and axum-extra 0.12.0
      to 0.12.2 need the routing feature, so a lockfile holding them failed
      inside the crate. Raise each floor to the first version that resolves
      and compiles under -Z direct-minimal-versions on Rust 1.89.
      CI gains a minimal-versions job, cargo-deny, cargo-semver-checks against
      0.3.4, read-only permissions and dependabot; a release now needs a
      passing CI run on its sha.
  67ea1a9db71c Render the client and spec once, and let browsers cache the docs routes
      finish rendered the TypeScript client even with no client route, and
      again for export_ts; embed_spec serialized the spec twice and
      test_client built the document twice. Each is now done once, with the
      same bytes.
      The spec, docs page and client now carry a strong ETag computed once at
      finish and Cache-Control: no-cache, and a matching If-None-Match gets
      304 with no body, so a reload does not download the document again.
  ecdb67a70507 Render the client and spec once, and let browsers cache the docs routes
      finish rendered the TypeScript client even with no client route, and
      again for export_ts; embed_spec serialized the spec twice and
      test_client built the document twice. Each is now done once, with the
      same bytes.
      The spec, docs page and client now carry a strong ETag computed once at
      finish and Cache-Control: no-cache, and a matching If-None-Match gets
      304 with no body, so a reload does not download the document again.
  84f85a003a7e Move route registration's work out of the generic functions
      ApiMethodRouter::on, describe_moved, path_params_from,
      query_params_from and describe_with_headers were generic over the
      handler or input type, so each route compiled its own copy of the whole
      body. Each is now a thin generic head over a non-generic tail, which
      cuts the LLVM lines of a 50-route crate by about a tenth with the same
      documents.
  6117c1db4030 Move route registration's work out of the generic functions
      ApiMethodRouter::on, describe_moved, path_params_from,
      query_params_from and describe_with_headers were generic over the
      handler or input type, so each route compiled its own copy of the whole
      body. Each is now a thin generic head over a non-generic tail, which
      cuts the LLVM lines of a 50-route crate by about a tenth with the same
      documents.
  e12bb3de08ce Render the TypeScript client revivers in linear time
      The reviver loop rescanned every pending reviver over the whole growing
      client text on each pass, so a large API took tens of seconds to finish.
      Scan the body once and each reviver once as it is reached, keeping the
      same revivers in the same order. A __proto__ property or route segment
      is now a computed key in object literals, so it sets a field instead of
      the prototype; every other key keeps its bytes.
  b147c167f3a0 Render the TypeScript client revivers in linear time
      The reviver loop rescanned every pending reviver over the whole growing
      client text on each pass, so a large API took tens of seconds to finish.
      Scan the body once and each reviver once as it is reached, keeping the
      same revivers in the same order. A __proto__ property or route segment
      is now a computed key in object literals, so it sets a field instead of
      the prototype; every other key keeps its bytes.
  1027bb8ffb19 Resolve schema refs through an index and stop cloning the registry
      Every ref was resolved by scanning and re-encoding all schema names,
      union composition cloned the whole component map, and the claimed-name
      check rescanned the mapping on each name. The registry now keeps a
      name-to-ref index, components are moved out instead of cloned, schemas
      are cloned only when a ref moves, and claims are counted as the mapping
      changes. document() at 1,000 routes drops from about 190 ms to 67 ms
      with the same bytes.
  e534dfc42e3d Resolve schema refs through an index and stop cloning the registry
      Every ref was resolved by scanning and re-encoding all schema names,
      union composition cloned the whole component map, and the claimed-name
      check rescanned the mapping on each name. The registry now keeps a
      name-to-ref index, components are moved out instead of cloned, schemas
      are cloned only when a ref moves, and claims are counted as the mapping
      changes. document() at 1,000 routes drops from about 190 ms to 67 ms
      with the same bytes.
  e66fa9f1eae0 Read Headers and Cookies without rebuilding a name table per request
      Headers<T> built an Arc of field names and a lowercased BTreeMap on every
      request. It now matches header names case-insensitively against the
      static field names, the last declared name still winning, and pre-sizes
      its buffers, as Cookies<T> now does too. Upload<T> checks the
      multipart prefix case-insensitively instead of lowercasing a copy of
      the content type. A two-field Headers<T> goes from 16 allocations and
      1,143 B to 7 allocations and 418 B per request.
  a8b006413b39 Read Headers and Cookies without rebuilding a name table per request
      Headers<T> built an Arc of field names and a lowercased BTreeMap on every
      request. It now matches header names case-insensitively against the
      static field names, the last declared name still winning, and pre-sizes
      its buffers, as Cookies<T> now does too. Upload<T> checks the
      multipart prefix case-insensitively instead of lowercasing a copy of
      the content type. A two-field Headers<T> goes from 16 allocations and
      1,143 B to 7 allocations and 418 B per request.
  d1906e8b56dc Explain in plain words why a handler or type cannot be documented
      A handler whose argument or return type had no documentation failed with
      a bare "the trait bound ... is not satisfied" naming crate traits the
      user never wrote. DocInput, DocOutput, DocHandler and DocTypedHandler
      now carry diagnostic::on_unimplemented messages, in the disabled build
      too: they name the type or say which part of the handler is at fault,
      list the usual fixes, and link the troubleshooting page. The trybuild
      snapshots change on purpose; documents and clients do not.
  a360a6f2e830 Explain in plain words why a handler or type cannot be documented
      A handler whose argument or return type had no documentation failed with
      a bare "the trait bound ... is not satisfied" naming crate traits the
      user never wrote. DocInput, DocOutput, DocHandler and DocTypedHandler
      now carry diagnostic::on_unimplemented messages, in the disabled build
      too: they name the type or say which part of the handler is at fault,
      list the usual fixes, and link the troubleshooting page. The trybuild
      snapshots change on purpose; documents and clients do not.
  9b1bb078ddae Pin the default docs page scripts with subresource integrity
      The default Scalar script and Swagger script and stylesheet now carry
      integrity and crossorigin attributes, so a tampered CDN file is refused
      by the browser. A custom cdn or version keeps today's markup, since its
      bytes are unknown. The hashes come from the pinned npm package files.
  ddaad3f4df47 Pin the default docs page scripts with subresource integrity
      The default Scalar script and Swagger script and stylesheet now carry
      integrity and crossorigin attributes, so a tampered CDN file is refused
      by the browser. A custom cdn or version keeps today's markup, since its
      bytes are unknown. The hashes come from the pinned npm package files.
  8ee990a10324 Build the macros on syn 3
      axum-autodoc-macros was the only crate in the default build that still
      pulled syn 2, while serde_derive, schemars_derive and others pull syn 3,
      so every default build compiled both. The port is two edits; the
      generated code and every trybuild snapshot are unchanged, and syn 2
      leaves the default dependency tree.
  5334ff293361 Build the macros on syn 3
      axum-autodoc-macros was the only crate in the default build that still
      pulled syn 2, while serde_derive, schemars_derive and others pull syn 3,
      so every default build compiled both. The port is two edits; the
      generated code and every trybuild snapshot are unchanged, and syn 2
      leaves the default dependency tree.
  ed39445f75db Reject JWTs that are not yet valid and decode the borrowed token
      A token whose nbf lay in the future was accepted. JwtKeys now validates
      nbf within the same 60 s leeway as exp, and a too-early token gets the
      existing 401 invalid token. Auth<C> decodes the header's token in place
      instead of boxing a verifier and copying the token, going from 9 to 7
      allocations per request, as many as calling jsonwebtoken directly. The
      crate-private service, token and port types that path used are gone;
      the rustdoc on JwtKeys states the leeway, nbf and the HS256 secret
      length.
  8eaa9b44c13d Reject JWTs that are not yet valid and decode the borrowed token
      A token whose nbf lay in the future was accepted. JwtKeys now validates
      nbf within the same 60 s leeway as exp, and a too-early token gets the
      existing 401 invalid token. Auth<C> decodes the header's token in place
      instead of boxing a verifier and copying the token, going from 9 to 7
      allocations per request, as many as calling jsonwebtoken directly. The
      crate-private service, token and port types that path used are gone;
      the rustdoc on JwtKeys states the leeway, nbf and the HS256 secret
      length.
  5175cce5f854 Serve the compat examples on a port the test picks
      document_compat served each example on a fixed port from 3001 to 3008
      and dropped the bind error, so a busy port could make the test read
      another server's document and pass. Each served example now builds its
      router in app() and main binds the same port as before, so cargo run
      --example is unchanged; the test binds port 0 itself and fails loudly on
      a bind or serve error.
  2d2d57b4cb2e Serve the compat examples on a port the test picks
      document_compat served each example on a fixed port from 3001 to 3008
      and dropped the bind error, so a busy port could make the test read
      another server's document and pass. Each served example now builds its
      router in app() and main binds the same port as before, so cargo run
      --example is unchanged; the test binds port 0 itself and fails loudly on
      a bind or serve error.
  d9b973da9888 Add a startup bench and CI checks for startup time and CDN hashes
      bench/ is a standalone crate, outside the published packages, that
      generates 10, 100 and 1,000 routes, flat and nested, and prints the
      median finish() and document() times. perf.yml fails when finish() at
      1,000 routes reaches 2 s, which the old quadratic client loop took
      about 45 s to do. sri.yml fetches the pinned default Scalar and Swagger
      files weekly and on changes to the docs page, and fails unless their
      sha384 matches the integrity constants in docs_page.rs.
  d75af4b2216d Add a startup bench and CI checks for startup time and CDN hashes
      bench/ is a standalone crate, outside the published packages, that
      generates 10, 100 and 1,000 routes, flat and nested, and prints the
      median finish() and document() times. perf.yml fails when finish() at
      1,000 routes reaches 2 s, which the old quadratic client loop took
      about 45 s to do. sri.yml fetches the pinned default Scalar and Swagger
      files weekly and on changes to the docs page, and fails unless their
      sha384 matches the integrity constants in docs_page.rs.
  79bb34724db3 Hold the per-request allocation counts in a test
      A new test counts heap blocks with dhat's allocator in testing mode,
      which needs no unsafe code, so the workspace keeps forbidding it. It
      pins exact counts after a warm-up call: Headers<T> of two fields 7,
      Cookies<T> 6, Auth<Claims> 7 and a request for the spec route 13, so a
      change that adds an allocation on these paths fails CI.
  46d2a4f86a13 Hold the per-request allocation counts in a test
      A new test counts heap blocks with dhat's allocator in testing mode,
      which needs no unsafe code, so the workspace keeps forbidding it. It
      pins exact counts after a warm-up call: Headers<T> of two fields 7,
      Cookies<T> 6, Auth<Claims> 7 and a request for the spec route 13, so a
      change that adds an allocation on these paths fails CI.
  53821a245465 Open the README with a program that builds as pasted
      The first screen is now examples/hello.rs: two plain handlers with no
      annotations, an ApiRouter and main, then the URL to open, so the claim
      that handlers need no per-handler attribute holds at first sight;
      #[api] follows as optional polish. Install names the four cargo add
      lines, with garde and jwt moved to "add when you need them". A test
      keeps the README block and hello.rs equal, and CI starts hello and
      fetches its docs page and document. Every example gains a run line,
      the axum floor reads 0.8.4, and the README gains a stability note and
      a paragraph on how the crate is built and proven.
  3dd016b97585 Open the README with a program that builds as pasted
      The first screen is now examples/hello.rs: two plain handlers with no
      annotations, an ApiRouter and main, then the URL to open, so the claim
      that handlers need no per-handler attribute holds at first sight;
      #[api] follows as optional polish. Install names the four cargo add
      lines, with garde and jwt moved to "add when you need them". A test
      keeps the README block and hello.rs equal, and CI starts hello and
      fetches its docs page and document. Every example gains a run line,
      the axum floor reads 0.8.4, and the README gains a stability note and
      a paragraph on how the crate is built and proven.
  827855de3e54 Add property tests for token, header, cookie and client-name handling
      Thirteen proptest properties: any case and spacing of a Bearer header
      around a valid token is accepted and any other credential is rejected
      without a panic; header names reach their fields in any case, the last
      declared clashing name wins, and arbitrary bytes in undeclared headers
      or cookies never reject or panic; and a TypeScript client generated from
      reserved words, __proto__, digit-first, quoted and non-ASCII names
      compiles under tsc --strict, skipped when tsc is not installed.
  ebf5faca8bd7 Add property tests for token, header, cookie and client-name handling
      Thirteen proptest properties: any case and spacing of a Bearer header
      around a valid token is accepted and any other credential is rejected
      without a panic; header names reach their fields in any case, the last
      declared clashing name wins, and arbitrary bytes in undeclared headers
      or cookies never reject or panic; and a TypeScript client generated from
      reserved words, __proto__, digit-first, quoted and non-ASCII names
      compiles under tsc --strict, skipped when tsc is not installed.

size whole: 28 files, +1556 -88 (1644 changed lines), tier fan-out
size production: 23 files, +648 -51 (699 changed lines), tier fan-out

changed files:
  A  +10 -0  .github/dependabot.yml
  M  +41 -0  .github/workflows/ci.yml
  A  +29 -0  .github/workflows/perf.yml
  M  +19 -0  .github/workflows/release.yml
  A  +32 -0  .github/workflows/sri.yml
  M  +73 -15  README.md
  M  +1 -0  axum-autodoc/examples/api_surface.rs
  M  +9 -4  axum-autodoc/examples/errors.rs
  M  +10 -5  axum-autodoc/examples/event_stream.rs
  A  +30 -0  axum-autodoc/examples/hello.rs
  M  +10 -5  axum-autodoc/examples/inputs.rs
  M  +1 -0  axum-autodoc/examples/jwt_keys.rs
  M  +9 -4  axum-autodoc/examples/readme.rs
  M  +10 -5  axum-autodoc/examples/responses.rs
  M  +10 -5  axum-autodoc/examples/typed_paths.rs
  M  +9 -4  axum-autodoc/examples/upload.rs
  M  +1 -0  axum-autodoc/examples/users/main.rs
  M  +9 -4  axum-autodoc/examples/websocket.rs
  A  +162 -0  axum-autodoc/tests/allocations.rs
  A  +160 -0  axum-autodoc/tests/docs_routes_cache.rs
  M  +74 -37  axum-autodoc/tests/document_compat.rs
  A  +481 -0  axum-autodoc/tests/properties.rs
  A  +31 -0  axum-autodoc/tests/readme_hello.rs
  A  +18 -0  bench/Cargo.toml
  A  +107 -0  bench/build.rs
  A  +44 -0  bench/check-sri.sh
  A  +133 -0  bench/src/main.rs
  A  +33 -0  deny.toml

languages: rs 19, yml 5, toml 2, md 1, sh 1

packages:
  .: no stack skill
  axum-autodoc: no stack skill
  bench: no stack skill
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
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c/spec-spec.txt
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c/spec-team.txt
