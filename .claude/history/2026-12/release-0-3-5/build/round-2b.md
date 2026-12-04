# Round 2, area b: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Ran: --doc all-features 127 passed, no-default 86, AXUM_AUTODOC_ENABLED=false 74; check-snippets 101/101. Read: aud sentence true and its fixes work (JwtKeys doc test covers refused, set_audience, validate_aud=false); compatibility floors match both manifests; unparsed-version sentence; export_ts condition; map_router wording; app() snippets match readme.rs:517-526.

Findings:
1. correctness · axum-autodoc/src/domain/errors.rs:170 · MissingCredentials doc says Option<Auth<C>> "never sees it"; OptionalFromRequestParts (auth.rs:113-126) treats any Bearer scheme as present, so `Authorization: Bearer ` (empty token) is refused with Missing (401), not None. Scaffold: build/scaffold-round-2b/axum-autodoc/tests/zz-r2b-optional_auth_empty_bearer.rs.txt · `panicked at axum-autodoc/tests/zz-r2b-optional_auth_empty_bearer.rs:28:5: errors.rs MissingCredentials says Option<Auth<C>> never sees it, but `Authorization: Bearer ` gave Err(Missing(MissingCredentials))`
Cleanups:
2. docs/guide/getting-started.md:182-190, docs/index.md:193-201 · snippet names AppState and ExpectedApiKey, defined on neither page; getting-started.md:209 says state "holds the JWT keys" (it holds the API key too). Say so and link examples/readme.rs:53-66, :163.
3. axum-autodoc/src/application/publish_service.rs:12, :28 · ClientDisabled and ExportClientError rustdoc omit "only in a debug build or with export_in_release(true)".

Round 1e's not reached: uploads.md:74 Upload<T> in memory true by reading (multipart.rs:439-457); documentation-page.md ETag/304 proven by tests/docs_routes_cache.rs; inference.md:441-450 workarounds read, not compiled (need axum-extra features); why.md versions and downloads match crates.io, rovo #[rovo] and axum-auto-openapi default responses confirmed; yes/no cells for validation, every status and TS client not checked, aide README not fetched.

Not reached: inference.md:441-450 compile; why.md:40-43 competitor cells. guard: same.
