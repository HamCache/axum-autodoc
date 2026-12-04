---
title: Release 0.3.5 decisions
summary: What axum-autodoc 0.3.5 changed, the choices behind it and what stays open.
sources: []
updated: 2026-12-04
---
axum-autodoc 0.3.5 is a performance, diagnostics and documentation release. No public item is removed or renamed, and generated documents and clients stay byte-identical to 0.3.4, except that a `__proto__` property or route segment is now written as a computed key in the TypeScript client, a client carrying a field or required variant key named like an `Object.prototype` member changes (see below), and the default Scalar page's HTML changes.

## Decisions

- Startup is linear in routes: `finish()` at 1,000 routes went from about 45 s to 0.12 to 0.21 s (measured on a loaded 4-CPU machine, medians). A startup bench runs in CI with a 2 s gate at 1,000 routes.
- A JWT whose `nbf` is in the future is now refused with 401. This is the one behaviour change a client can notice, and it is the reason for the CHANGELOG's security note. Rollback is to yank 0.3.5, which leaves 0.3.4 users unaffected.
- Per-request allocation counts are held in a test through `dhat`, which keeps `unsafe_code = "forbid"`.
- The default docs page pins its CDN scripts with subresource integrity. The hashes were computed from the npm package files because the CDNs were unreachable during the build, and a CI workflow checks them against the real CDN.
- The macros build on syn 3, and dependency floors are the first versions that resolve and compile; CI gates minimal versions, cargo-deny, semver checks and the MSRV (1.89).
- CI runs clippy with warnings denied and cargo test under each feature set it checks, 14 configurations (jobs `check` and `disabled`). A check with only `--all-features` misses code that is unused under a smaller set, so a local check must run the same matrix before a push. Test-only helpers are gated on the features of the tests that call them (2026-12-04).
- The release workflow tags the sha the CI gate checked, not a later one.
- Compat examples serve on a port the test picks: each is split into `fn app()` and `main`, not given an environment variable or flag.
- axum-extra types get a documentation table and tested workarounds and no trait impls, since none is reachable through the enabled features.
- Two schema copies stay in `document()`: removing them changed no measured number worth the risk.
- Every exported error type carries a tested rustdoc example.

- The TypeScript client tells an absent field or variant key named like an `Object.prototype` member (`toString`, `constructor`) from an inherited one. Each reviver carries a bit saying it calls an own-property helper, and `runtime_own.ts` is appended only when the written client calls one, so other clients keep their bytes. The `__proto__` follow-up was closed as not a bug: `JSON.parse` makes it an own data property (measured; decided 2026-12-04).
- The default Scalar page ships a soft light and dark palette with a page-background gradient, applied as `theme: "none"` plus `customCss` only when the user sets neither `theme` nor `customCss`. It is a default and not an option, so there is nothing new to learn; every text colour keeps 4.5:1 contrast or more (decided 2026-12-04).
- The SRI workflow also fails unless each pinned CDN file answers with an `access-control-allow-origin` header (`bench/check-sri.sh --cors`).
- The Performance page holds every number measured in this release, each with its commit, machine and runs, including the binary size.

## Known behaviour documented, not changed

`Option<Auth<C>>` reads a bare `Bearer` header from an HTTP client as no token (`None`). A header value that is not ASCII text and starts with the `Bearer` scheme is now refused with the 401 `Auth<C>` gives, as the `nbf` change was; other non-ASCII values stay `None` (changed 2026-12-04, listed under Security in the CHANGELOG). A header built in a test as `Bearer ` (with the trailing space) is refused with `MissingCredentials`, because hyper's parser trims it in a real request.

## Open follow-ups

- Post the outreach drafts (awesome-axum entry, users.rust-lang.org post, r/rust post) once 0.3.5 is on crates.io: posting is the maintainer's call.
- The SRI CORS step has not run against the real CDN, since the build machine could not reach it; watch the first CI run.
