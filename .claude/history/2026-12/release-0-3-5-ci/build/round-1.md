# Round 1: reviewer reply (saved by the lead)

Verdict: ship. Fixed point 0556749, head 9f06909; tier small (production: 1 file, 19 lines); 3b inline.

No gate sits on a #[test] item or a module that holds tests. counters moved to all(test, ts), the gate of its only callers; allocations.rs's helper gate is the union of its caller modules (31, 91, 131); properties.rs's gate is the union of its callers (22, 151); document_compat.rs names std::net::TcpListener at its one caller (137). Ran `cargo test -p axum-autodoc --lib --no-default-features --features ts,test-client -- router::tests`: 6 passed (the 5 counter tests and test_client_builds_the_document_once, which still asserts documents() == 1). The non-test build is unchanged (traced).

Findings:
1. cleanup · axum-autodoc/tests/allocations.rs:3-23, tests/properties.rs:3-15 · the same cfg predicate repeats on each import and helper (5 and 4 times); one `#[cfg(any(..))] mod support` per file would write it once. Optional, low value.

Note: team.html's piece lists three files; tests/allocations.rs changed too (named in the commit message).

Not reached: nothing. guard: same.
