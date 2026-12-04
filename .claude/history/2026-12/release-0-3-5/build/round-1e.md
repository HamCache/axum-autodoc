# Round 1, area e: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Checked against code: AXUM_AUTODOC_ENABLED parsing (build.rs); Scalar .cdn script URL, Swagger base URL, SRI only on pinned default (docs_page.rs); /client.ts default; 401 texts (auth.rs:58-61); 60 s leeway and nbf (jwt.rs:408-411); 2 MiB body, 64 MiB socket; FinishError variants; defaults "API"/"1.0.0"; ports and run lines; Redocly 2.84.0; CI jobs; why.md versions and downloads from crates.io. Ran: check-snippets 100/101 (README.md:67 known); vitepress build exit 0; coverage_tables 4 passed.

Findings:
1. correctness (spec gap R18) · docs/guide/auth.md:61 · jsonwebtoken 12's default Validation has validate_aud true, so a token carrying `aud` gets 401 `invalid token` when no audience is set; the page says aud must match "any you set". Add one sentence (set the audience via with_validation, or validation.validate_aud = false). Same sentence fits JwtKeys rustdoc, jwt.rs:38.
2. correctness · docs/guide/compatibility.md:144 · an openapi_version string that does not parse as 3.<minor> is not written "with the 3.1 shapes": it gets None for every shape rule (license loses identifier, mutualTLS dropped); any non-3.x drops mutualTLS. Say it gets a mix that is not a valid document of any version; do not use it.
Scaffold: build/scaffold-round-1e/axum-autodoc/tests/zz-r1e-docs_facts.rs.txt · `auth_md_a_token_with_aud_is_accepted_when_no_audience_is_set` line 52 `left: 401 right: 200`; `compatibility_md_an_unparsed_version_gets_the_3_1_shapes` line 73 `left: {"name":"MIT"} right: {"identifier":"MIT","name":"MIT"}`.

Cleanups:
3. docs/guide/getting-started.md:181-191, docs/index.md:192-203 · fn app() snippet uses undefined `state`; add the `let state = AppState { … };` lines from examples/readme.rs:518-526.
4. docs/guide/getting-started.md:413, docs/guide/typescript-client.md:274 · export_ts(..) fails without ts only in a debug build or with export_in_release(true) (router.rs:1232, :1276-1280).
5. docs/guide/compatibility.md:119-127 · "the lowest version of each dependency" but the table lists five; bytes 1.9.0, serde_json 1.0.127, thiserror 2.0.7, jsonwebtoken 12, garde 0.23 missing. List all or retitle.

Not reached: why.md competitor feature claims; inference.md:216-229 axum-extra workarounds; uploads.md:289 Upload<T> memory claim; documentation-page.md:267-269 ETag/304 (read, not run). guard: same.
