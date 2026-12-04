# Round 3: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Scope: fix-round-2's diff (7 files, 18 lines) against 335c2f0. Ran 1.5 min over the 4-minute box for the doc tests and docs builds.

Findings:
1. correctness · axum-autodoc/src/domain/errors.rs:165 · comes back from round 2b finding 1 (cause: build; the round 2b scaffold built the header in-process, skipping hyper's parser). Over HTTP/1.1, httparse 1.10.1 trims trailing whitespace from header values, so `Authorization: Bearer ` reaches the extractor as `Bearer`; split_once(' ') at auth.rs:118-123 finds no scheme and Option<Auth<C>> gets None (200), not a 401. Drop the empty-token sentence or state the wire behaviour. Scaffold: build/scaffold-round-3/axum-autodoc/tests/zz-r3-optional_auth_wire.rs.txt · `panicked at axum-autodoc/tests/zz-r3-optional_auth_wire.rs:33:5: errors.rs:165 says `Authorization: Bearer ` is refused with MissingCredentials, but over HTTP/1.1 the server answered `HTTP/1.1 200 OK` body `none``
2. cleanup · docs/guide/getting-started.md:205, docs/index.md:238 · ExpectedApiKey is at examples/readme.rs:163, not in L53-L66; add that link.

Verified: export condition (doc tests 127 passed; config.rs:508); inference.md InternalServerError row (output.rs:111, :450-458, :409); MultipartForm path exists in axum-extra 0.12.6; why.md note wording; perf.yml step read; check-snippets 101/101, vitepress build ok.

Not reached: why.md:40-43 competitor cells (no network for aide's source); perf.yml step not run (needs CI). guard: same.
