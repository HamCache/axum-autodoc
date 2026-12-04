base: a97d92833c96a7f9cbfab0ffd5627732014b5e90
head: 099469d90efa31bef7765a080411f46712e9ba17
range: a97d92833c96..working tree
commits: 15
  c0acc8d4685b Record the 0.3.5 follow-ups in the changelog
      The 0.3.5 section now lists the Option<Auth<C>> non-ASCII Bearer fix,
      the TypeScript client's revival of keys named like Object.prototype
      members, and the CI check that the pinned CDN files answer CORS. The
      start-up entry quotes the CI runner's numbers from the performance
      guide (finish() at 1,000 routes in 67 ms flat and 87 ms nested) in
      place of the loaded-machine figure.
  a33e873610fa Record the 0.3.5 follow-ups in the changelog
      The 0.3.5 section now lists the Option<Auth<C>> non-ASCII Bearer fix,
      the TypeScript client's revival of keys named like Object.prototype
      members, and the CI check that the pinned CDN files answer CORS. The
      start-up entry quotes the CI runner's numbers from the performance
      guide (finish() at 1,000 routes in 67 ms flat and 87 ms nested) in
      place of the loaded-machine figure.
  77c4f82d3679 Move the CDN CORS check into check-sri.sh
      The SRI workflow's CORS step copied check-sri.sh's URL parser and read
      access-control-allow-origin across every redirect hop, so a final
      response without the header could pass. The check is now
      check-sri.sh --cors: it reuses the script's one parser and reads the
      header of the final response only. SRI_CDN_BASE and SRI_ORIGIN let it
      run against a local server.
  aeec4bd58956 Move the CDN CORS check into check-sri.sh
      The SRI workflow's CORS step copied check-sri.sh's URL parser and read
      access-control-allow-origin across every redirect hop, so a final
      response without the header could pass. The check is now
      check-sri.sh --cors: it reuses the script's one parser and reads the
      header of the final response only. SRI_CDN_BASE and SRI_ORIGIN let it
      run against a local server.
  1ad8f79785f6 Use one export method in the publish service
      export_spec and export_rendered_client had the same body, a write of
      the text to the target. PublishService now has one export method, and
      the router calls it for the spec and for the client. Behaviour is
      unchanged.
  481a06270ad8 Revert "Move the CDN CORS check into check-sri.sh"
      This reverts commit aeec4bd58956c4fc610e48f9d7e6774938a6d79b, reversing
      changes made to a33e873610fa1b7b9c88583457391fe8e10e15ad.
  8b594b9b613c Use one export method in the publish service
      export_spec and export_rendered_client had the same body, a write of
      the text to the target. PublishService now has one export method, and
      the router calls it for the spec and for the client. Behaviour is
      unchanged.
  03d3caccb3e0 Fix the own-property revivers' __proto__ and byte-identity gaps
      A oneOf variant told apart by a required key __proto__ used
      reviveVariants, and "__proto__" in value is true for every object, so
      the variant matched a response without the key. Such a variant now
      uses reviveOwnVariants.
      runtime_own.ts was appended whenever the client text contained
      "reviveOwn", so an operation description with that word changed the
      client's bytes. The renderer now reports whether it chose an
      own-property helper, and only that appends the file. An object is
      checked for inherited names among its revived fields only.
      Every router document the tests pin now also renders its TypeScript
      client and checks that a client without an inherited name ends its
      runtime with runtime.ts and calls no own-property helper.
  ac26ea6a7b3e Fix the own-property revivers' __proto__ and byte-identity gaps
      A oneOf variant told apart by a required key __proto__ used
      reviveVariants, and "__proto__" in value is true for every object, so
      the variant matched a response without the key. Such a variant now
      uses reviveOwnVariants.
      runtime_own.ts was appended whenever the client text contained
      "reviveOwn", so an operation description with that word changed the
      client's bytes. The renderer now reports whether it chose an
      own-property helper, and only that appends the file. An object is
      checked for inherited names among its revived fields only.
      Every router document the tests pin now also renders its TypeScript
      client and checks that a client without an inherited name ends its
      runtime with runtime.ts and calls no own-property helper.
  5a16ce228bbe Put every 0.3.5 performance measurement on the performance page
      The performance guide now carries the per-request micro and router
      benches against by-hand axum baselines, the allocation counts the
      tests pin, the 50-route crate's compile times and binary sizes, the
      served sizes behind the ETag and 304 answers, and the 0.3.4 reviver
      loop that took 42,154 of 42,170 ms at start-up. Each table names its
      commit, machine load and runs; the start-up table links its CI run,
      and the binary sizes are re-measured on a33e873.
  34c69a0017c6 Put every 0.3.5 performance measurement on the performance page
      The performance guide now carries the per-request micro and router
      benches against by-hand axum baselines, the allocation counts the
      tests pin, the 50-route crate's compile times and binary sizes, the
      served sizes behind the ETag and 304 answers, and the 0.3.4 reviver
      loop that took 42,154 of 42,170 ms at start-up. Each table names its
      commit, machine load and runs; the start-up table links its CI run,
      and the binary sizes are re-measured on a33e873.
  84d8d7dbe8f1 Give the default Scalar page a soft light and dark palette
      The Scalar docs page now passes theme "none" and a custom stylesheet,
      scalar-theme.css, to Scalar: lavender-mist surfaces and a muted indigo
      accent in light mode, blue-grey surfaces and a lavender accent in dark
      mode, with small steps between surface levels, and Scalar's top
      toolbar following the page in dark mode. Every text and method colour
      is at 4.5:1 or more on each surface it sits on. A page that sets theme
      or customCss with .config(..) gets exactly that and no palette. The
      OpenAPI document and the TypeScript client are unchanged.
  150d4370ce55 Give the default Scalar page a soft light and dark palette
      The Scalar docs page now passes theme "none" and a custom stylesheet,
      scalar-theme.css, to Scalar: lavender-mist surfaces and a muted indigo
      accent in light mode, blue-grey surfaces and a lavender accent in dark
      mode, with small steps between surface levels, and Scalar's top
      toolbar following the page in dark mode. Every text and method colour
      is at 4.5:1 or more on each surface it sits on. A page that sets theme
      or customCss with .config(..) gets exactly that and no palette. The
      OpenAPI document and the TypeScript client are unchanged.
  70117fe4436f Move the CDN CORS check into check-sri.sh
      The SRI workflow's CORS step copied check-sri.sh's URL parser and read
      access-control-allow-origin across every redirect hop, so a final
      response without the header could pass. The check is now
      check-sri.sh --cors: it reuses the script's one parser and reads the
      header of the final response only. SRI_CDN_BASE and SRI_ORIGIN let it
      run against a local server.
  099469d90efa Move the CDN CORS check into check-sri.sh
      The SRI workflow's CORS step copied check-sri.sh's URL parser and read
      access-control-allow-origin across every redirect hop, so a final
      response without the header could pass. The check is now
      check-sri.sh --cors: it reuses the script's one parser and reads the
      header of the final response only. SRI_CDN_BASE and SRI_ORIGIN let it
      run against a local server.

size whole: 14 files, +521 -120 (641 changed lines), tier fan-out
size production: 9 files, +199 -102 (301 changed lines), tier fan-out

changed files:
  M  +1 -39  .github/workflows/sri.yml
  M  +6 -2  CHANGELOG.md
  M  +2 -2  axum-autodoc/src/adapters/inbound/http/router.rs
  M  +6 -1  axum-autodoc/src/adapters/outbound/docs_page.rs
  A  +84 -0  axum-autodoc/src/adapters/outbound/scalar-theme.css
  M  +47 -39  axum-autodoc/src/adapters/outbound/typescript/client.rs
  M  +2 -2  axum-autodoc/src/adapters/outbound/typescript/mod.rs
  M  +6 -14  axum-autodoc/src/application/publish_service.rs
  M  +40 -0  axum-autodoc/tests/common/mod.rs
  M  +55 -1  axum-autodoc/tests/features.rs
  M  +142 -0  axum-autodoc/tests/typescript_runtime.rs
  M  +45 -3  bench/check-sri.sh
  M  +2 -0  docs/guide/documentation-page.md
  M  +83 -17  docs/guide/performance.md

languages: rs 8, md 3, css 1, sh 1, yml 1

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
  spec-team.txt <- /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/team.html

files written:
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-2/diff.patch
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-2/facts.md
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-2/status.json
  /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-2/spec-team.txt
