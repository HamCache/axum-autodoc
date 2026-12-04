# Round 1, area b: reviewer reply (saved by the lead)

Verdict: ship. No correctness, security or spec-gap finding in R6, R7, R8, R10, R11, R13, R17, R18. Traced: auth.rs:78-87 keeps the deleted BearerToken parsing rules and the rejection mapping; headers.rs canonical_of (330-344) picks the last declared name as the old BTreeMap did; jwt.rs:108 and :288 are the only Validation constructors and both use default_validation, which with_validation clones; jsonwebtoken 12.0.0 validation.rs:289 rejects only nbf > now + leeway (60, :125), an absent nbf is not checked.

Findings (cleanups only):
1. cleanup · jwt.rs:398-404, :439-449: JwtKeys::verifier (#[doc(hidden)] pub) and JwtVerifier<C> have no user left after the TokenVerifier/AuthService deletion. Delete, if a doc-hidden item is outside the no-removal rule.
2. cleanup · axum-autodoc-macros/Cargo.toml:19: proc-macro2 floor 1.0.83 is below syn 3.0.10's own requirement (1.0.91), so the declared floor is never what resolves. Raise to 1.0.91.

Notes: R8's lowercased flatten-cache names are met by case-insensitive comparison (no per-request lowercasing left; the read lock stays, R8 did not ask to remove it). Every R13 diagnostic links /guide/troubleshooting, which guide-new-pages must create: keep them together. With validate_nbf on, a malformed nbf claim is now rejected too (validation.rs:274): name it in the changelog beside the nbf fix.

Scaffolding: none. Not reached: nothing. guard: same.
