# Round 1, area d: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Snippets in the nine new pages come from compiled examples; Performance numbers match perf-numbers.md. Ran: doc tests 112 passed; vitepress build, no dead link; every /guide anchor resolves; R13 URL builds; troubleshooting error blocks match the trybuild .stderr; lib.rs crate example byte-equal to hello.rs lines 2..end.

Findings:
1. correctness · CHANGELOG.md:274 · no `[0.3.5]:` link definition; `[Unreleased]` still compares v0.3.4...HEAD. Fix: `[Unreleased]: .../compare/v0.3.5...HEAD`, add `[0.3.5]: .../compare/v0.3.4...v0.3.5` above `[0.3.4]:`.
2. correctness (spec gap R29) · CHANGELOG.md:25 · claims examples on "the error types"; only SocketError gained one. Fourteen exported error types have none: AuthenticateError, ExportClientError, ClientDisabled, ArtifactWriteError, SerializeError, InvalidToken, Issue, MalformedRequest, MissingCredentials, PayloadTooLarge, UnsupportedMediaType, ValidationError, InvalidJwtSecret, SignTokenError (domain/errors.rs, application/authenticate_error.rs, application/publish_service.rs, adapters/outbound/jwt.rs).
3. correctness · docs/guide/existing-app.md:77, docs/guide/troubleshooting.md:265 (and documentation-page.md:172, area e) · a map_router route on a docs path panics only for GET; another method is merged silently. Scaffold: build/scaffold-round-1d/axum-autodoc/tests/zz-r1d-map_router_collision.rs.txt · `panicked at axum-autodoc/tests/zz-r1d-map_router_collision.rs:11:5: existing-app.md:77 and troubleshooting.md:265 say a map_router collision with a docs path is axum's panic, but finish returned a router`
4. correctness · docs/guide/examples.md:38 · users reads four env vars, not three (OPENAPI_VERSION, routes.rs:18, default 3.2.0); examples/users/main.rs:1 run line leaves it out too.

Cleanups:
5. CHANGELOG.md:30 · "0.12 to 0.2 s" → "0.12 to 0.21 s" (122.36 to 205.74 ms).
6. CHANGELOG.md:38 · semver "against 0.3.4" → "against the latest release".
7. CHANGELOG.md:11 · byte-identical clients claim needs "except a `__proto__` property or segment" (line 31).
8. docs/.vitepress/config.mts:251 · "axum 0.8" → "axum 0.8.4 or later".
9. axum-autodoc/src/lib.rs:15-45 · no test keeps the crate page's hello block equal to examples/hello.rs; extend tests/readme_hello.rs.

Not reached: nothing. guard: same.
