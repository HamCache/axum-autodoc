Piece: fix-round-1d (try 1). Worktree: /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-fix-round-1d (branch team/release-0-3-5--fix-round-1d).

This piece lands round 1d's findings (the reviewer's reply: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1d.md) and four small items the docs builders left (in /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/notes-for-docs.md, the last two sections).

Your files, and only these: CHANGELOG.md, docs/guide/existing-app.md, docs/guide/troubleshooting.md, docs/guide/examples.md, docs/.vitepress/config.mts, axum-autodoc/tests/readme_hello.rs, README.md, axum-autodoc/examples/users/main.rs (its run line only).

Findings:
1. CHANGELOG.md:274 · add `[0.3.5]: https://github.com/HamCache/axum-autodoc/compare/v0.3.4...v0.3.5` above `[0.3.4]:` and set `[Unreleased]: https://github.com/HamCache/axum-autodoc/compare/v0.3.5...HEAD`.
2. CHANGELOG.md:25 · R29: another piece (fix-r29-error-docs) is adding tested examples to the fourteen exported error types now; the line may stay "examples on ... the error types", naming SocketConnection::recv and send, SocketError and every exported error type. Say nothing more than that.
3. docs/guide/existing-app.md:77 and docs/guide/troubleshooting.md:265 · a map_router route on a docs path is axum's panic only for a GET; a route with another method is merged onto the docs path without a warning. Scaffold (the red test): /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/scaffold-round-1d/axum-autodoc/tests/zz-r1d-map_router_collision.rs.txt, failure line `panicked at axum-autodoc/tests/zz-r1d-map_router_collision.rs:11:5: existing-app.md:77 and troubleshooting.md:265 say a map_router collision with a docs path is axum's panic, but finish returned a router`. Run it in your worktree as a temporary test file to see the behaviour (delete it after), then fix both lines in plain words for a first-time reader.
4. docs/guide/examples.md:38 · users reads four environment variables, not three: add OPENAPI_VERSION (examples/users/adapters/http/routes.rs:18, default 3.2.0). Add it to examples/users/main.rs's `// Run:` line only if that line lists the other variables.
5. CHANGELOG.md:30 · "0.12 to 0.2 s" → "0.12 to 0.21 s" (measured 122.36 to 205.74 ms, build/perf-numbers.md).
6. CHANGELOG.md:38 · semver checks "against the latest release", not "against 0.3.4".
7. CHANGELOG.md:11 · the byte-identical clients claim needs "except a `__proto__` property or route segment" (line 31 says why).
8. docs/.vitepress/config.mts · every "axum 0.8" description (:227, :251) says "axum 0.8.4 or later".
9. axum-autodoc/tests/readme_hello.rs · also compare the crate page's hello block (axum-autodoc/src/lib.rs, the "A complete program" doc test, its `//!` lines stripped) with examples/hello.rs minus its first line, as the README block is compared. Seen red first (a one-character change in a copy of the expected text).
Left by the docs builders:
10. README.md:67 · `bun check-snippets.ts` (in docs/) reports `../README.md:67 is not taken from axum-autodoc/examples`. Make that snippet an excerpt of a compiled example (read docs/check-snippets.ts for how it matches), or mark it the way the checker accepts for a non-example snippet if it cannot be one. The check must pass: quote `N/N Rust snippets match the compiled examples`.
11. README.md:125 · the garde feature row lists Body<T>, Query<T>, Params<T>; add Headers<T> and Cookies<T> (src/lib.rs:122-123).
12. CHANGELOG.md · check the Added and Fixed lines against what the docs pieces really merged (the guide pages under docs/guide/, git log 1d71e5b..HEAD on the integration branch); add what is missing in one line each (e.g. R26's finish row, R27's slim build, the 64 MiB socket limit), remove nothing true.

Checks: in docs/, `bun check-snippets.ts` (all pass) and `npx vitepress build` (no dead link); `cargo test -p axum-autodoc --all-features --test readme_hello`; then the suite per the shared brief (`--only fmt,clippy,test-all`).

Everything else: read /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/brief-shared.md first and follow it.
