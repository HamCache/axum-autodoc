# Round 1, area c: reviewer reply (saved by the lead)

Verdict: fix-then-ship. Area c (tests, examples, bench, CI, README) does what R9's tests, R20 to R25, R32 and R33 ask. The reviewer ran the CI hello step: /openapi answered and /openapi/json held "/users/{id}".

Findings:
1. correctness · axum-autodoc/examples/readme.rs:1 · the run line `cargo run -p axum-autodoc --example readme --features garde,jwt` exits 1 with `Error: "set API_KEY to the key clients must send"` (app() needs API_KEY, readme.rs:524). Fix: `API_KEY=dev cargo run ...` as ci.yml:202 runs it. Scaffold: build/scaffold-round-1c/zz-r1c-readme-run-line.sh.txt · `FAIL: 'cargo run -p axum-autodoc --example readme --features garde,jwt' exited (1) before serving http://127.0.0.1:3001/openapi`
2. correctness · .github/workflows/release.yml:29, :40-42, :57 · ci-passed resolves inputs.ref (default main) to a sha and checks CI for it; release resolves the ref again and tags `git rev-parse HEAD`, so a moved main is tagged unchecked (R20's gate bypassed). Fix: ci-passed outputs the sha; release checks out needs.ci-passed.outputs.sha. Scaffold: build/scaffold-round-1c/zz-r1c-release-ref-race.sh.txt · `FAIL: ci-passed checked ab0ace0bc9b24aa2aa6f0290d2a1f255dbb295f5 but release tags 99afba631f1677a4b540accee7fb92503dfacca8`
3. cleanup · .github/workflows/ci.yml:285 · `baseline-version: 0.3.4` pinned; after 0.3.5 it compares against the wrong release and README.md:175 becomes false. Drop it (the action's default is the latest release: inferred).
4. cleanup · README.md:173 · "the tests in each feature combination on its own" overclaims; the matrix (ci.yml:23-35) tests all, default, none and each feature alone. Reword.
5. cleanup · README.md:146-148 · the garde sentence omits Headers<T> and Cookies<T> (lib.rs:122-123).
6. cleanup · bench/src/main.rs:115-121 · --max-finish-ms with sizes lacking 1000 checks nothing and exits 0; reject that.

Not reached: tests/properties.rs:460, unproven: the TypeScript property passes without checking when no tsc is found, and CI's check job installs no e2e node_modules, so CI may never run it (whether the runner has a global tsc was not checked). Not run (need GitHub or network): minimal-versions, deny, semver jobs; perf.yml; sri.yml's real fetch.

Checked and holding: check-sri.sh reads all three constants and builds all three URLs; deny.toml's chrono ignore is true (dev-only); bench excluded from the workspace; the decoy-port test fails on the old code; docs_routes_cache covers strong ETag, 304, weak, list, * and HEAD; allocation counts cfg-gated; every other run line matches its example.

guard: same.
