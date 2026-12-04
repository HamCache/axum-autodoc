# Round 2, area a: reviewer reply (saved by the lead)

Verdict: ship. Every fix from rounds 1c and 1d does what its finding asked. Checked: release.yml wires ci-passed's sha output into release's checkout (read); bun install in e2e gives e2e/node_modules/.bin/tsc 7.0.2, the path properties.rs:333 reads (ran); readme_hello's crate-page comparison fails on a real drift and passes otherwise (ran); check-snippets 101/101 including README, vitepress build ok (ran); every CHANGELOG claim matched code or docs; README matrix and garde lines; GET-only panic text; readme.rs run line; config.mts 0.8.4; bench rejects --max-finish-ms without 1000.

Findings:
1. cleanup · bench/src/main.rs:144 · no CI job runs the three bench unit tests (bench excluded from the workspace; perf.yml only runs cargo run). Add `cargo test --manifest-path bench/Cargo.toml` to perf.yml or ci.yml.

Not reached: nothing. Not run (need GitHub): release.yml, semver job's default baseline, the bun step in CI; bench tests read, not run. guard: same.
