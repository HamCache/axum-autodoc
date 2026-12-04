Piece: fix-round-1c (try 1). Worktree: /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-fix-round-1c (branch team/release-0-3-5--fix-round-1c).

This piece lands the findings of athena round 1, area c (the reviewer's reply: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-1c.md). Each fix is test-first where a test can show it; for a workflow file the scaffold script is the test (run it red on the old file, green on the fixed one).

Your files, and only these:
- axum-autodoc/examples/readme.rs (only its run line at the top)
- .github/workflows/release.yml
- .github/workflows/ci.yml (only the semver step's baseline line and the check job's steps for the tsc gap below)
- README.md (only the two sentences of findings 4 and 5)
- bench/src/main.rs

Findings to land:
1. correctness · axum-autodoc/examples/readme.rs:1 · the run line `cargo run -p axum-autodoc --example readme --features garde,jwt` exits 1 with `Error: "set API_KEY to the key clients must send"`. Fix: `API_KEY=dev cargo run -p axum-autodoc --example readme --features garde,jwt`, as ci.yml runs it. Scaffold (the red test): /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/scaffold-round-1c/zz-r1c-readme-run-line.sh.txt · failure line `FAIL: 'cargo run -p axum-autodoc --example readme --features garde,jwt' exited (1) before serving http://127.0.0.1:3001/openapi`. Copy it to your scratch folder as a .sh, run it red, fix, run it green.
2. correctness · .github/workflows/release.yml:29, :40-42, :57 · ci-passed resolves inputs.ref to a sha and checks CI for it; release resolves the ref again and tags `git rev-parse HEAD`, so a main that moved in between is tagged unchecked. Fix: ci-passed exposes the sha it checked as a job output; release checks out exactly `needs.ci-passed.outputs.sha` and tags that sha. Scaffold: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/scaffold-round-1c/zz-r1c-release-ref-race.sh.txt · failure line `FAIL: ci-passed checked ab0ace0bc9b24aa2aa6f0290d2a1f255dbb295f5 but release tags 99afba631f1677a4b540accee7fb92503dfacca8`. Run it red, fix, run it green (adapt only its paths, never its assertion).
3. cleanup · .github/workflows/ci.yml:285 · remove `baseline-version: 0.3.4` so cargo-semver-checks compares against the latest published release (check the action's README for that default if the network allows; else say inferred).
4. cleanup · README.md:173 · "the tests in each feature combination on its own" overclaims; the matrix (ci.yml:23-35) tests all features, the default set, no features and each feature alone. Say exactly that.
5. cleanup · README.md:146-148 · the garde sentence must name `Headers<T>` and `Cookies<T>` beside the extractors it lists (src/lib.rs:122-123 says which validate).
6. cleanup · bench/src/main.rs:115-121 · `--max-finish-ms` with a size list lacking 1000 checks nothing and exits 0; make that an error with a clear message (exit non-zero). Test: a unit test in bench/src/main.rs, or run the binary both ways and quote the lines (bench is a standalone crate excluded from the workspace: build it with `cargo run --manifest-path bench/Cargo.toml --release -- ...`).
7. not reached, prove first · axum-autodoc/tests/properties.rs:460 · the TypeScript property passes without checking when no tsc is found, and ci.yml's check job installs no e2e node_modules, so CI may never type-check the generated clients there. Read properties.rs around :460 and ci.yml; if CI indeed runs that test with no tsc reachable, add the smallest ci.yml step that makes one reachable for that test (the e2e folder's own lockfile install, e.g. `npm ci` in the folder holding the tsc the test looks for), before the test step. Do not edit properties.rs (not your file); if the only real fix is there, reply `failed: contract needs axum-autodoc/tests/properties.rs` with the change.

No compat fixture, generated document or client changes. Facts for words: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/notes-for-docs.md.

Everything else: read /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/brief-shared.md first and follow it. Your checks.mjs run: `--only fmt,clippy,test-all` (no Rust in your list but readme.rs's comment line; run them anyway).
