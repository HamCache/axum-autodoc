# Round 4: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Scope: fix-round-3's diff against 88c7dec (3 files, +3 -3), about 2 min 10 s.

Findings:
1. correctness · axum-autodoc/src/domain/errors.rs:165 (OptionalFromRequestParts, auth.rs:118-123) · "a bearer header that carries a token is checked and refused when it is wrong" is false for a value that is not visible ASCII: `Authorization: Bearer abc\xffdef` over HTTP/1.1 fails to_str(), so Option<Auth<C>> gets None (200); the required Auth refuses it as MissingCredentials. Either narrow the clause or test the scheme on value.as_bytes(). Scaffold: build/scaffold-round-4/axum-autodoc/tests/zz-r4-optional_auth_cases.rs.txt · `panicked at axum-autodoc/tests/zz-r4-optional_auth_cases.rs:49:5: errors.rs:165 says a bearer header that carries a token is refused when wrong, but `Bearer abc\xffdef` over HTTP/1.1 got `HTTP/1.1 200 OK | none``
2. cleanup · getting-started.md:205, index.md:238 · AppState link #L53-L66 stops inside the FromRef impl; use #L53-L68.

Verified over HTTP/1.1 (measured): no header 200 none; Basic 200 none; bare Bearer 200 none; `Bearer not.a.jwt` 401 invalid token; lowercase `bearer` 401. readme.rs:163 is ExpectedApiKey. Doc tests 127 passed.

Not reached: nothing. guard: same.
