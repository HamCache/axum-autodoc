# Round 5: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Scope: fix-round-4's diff against 64115bf (3 files, +3 -3), about 4 minutes.

Findings:
1. correctness · axum-autodoc/src/domain/errors.rs:165 · comes back from round 2b/3 (cause build: round 4's rewrite dropped round 3's qualifier "as an HTTP client sends it"). A header built in-process as `Authorization: Bearer ` (trailing space, as a tower oneshot test builds it) matches the scheme (auth.rs:118-123), authenticate trims the token to empty and refuses it with Missing (401). Restore the qualifier. Scaffold: build/scaffold-round-5/axum-autodoc/tests/zz-r5-bare_bearer_in_process.rs.txt · `panicked at axum-autodoc/tests/zz-r5-bare_bearer_in_process.rs:28:5: errors.rs:165 says a bare Bearer with nothing after it gives None, but `Authorization: Bearer ` gave Err(Missing(MissingCredentials))`

Confirmed: no header, Basic, non-ASCII give None (read); `Bearer not.a.jwt` 401 invalid token (jwt.rs:471-478, auth.rs:59); lowercase bearer checked; #L53-L68 covers AppState and both FromRef impls (measured); doc tests 127 passed.

Not reached: nothing. guard: same.
