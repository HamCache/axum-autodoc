# Round 1 brief: release-0-3-5-finish

Load athena (Skill tool, `hamcache:athena`) with arguments that end with the line:
No review folder: return the findings to the run.
and run it under /home/user/Claude-AI/plugins/hamcache/skills/athena/phases/team-run.md. Review only your area (first line of your prompt); leave every other file alone. Round 2: effort medium, time box 10 minutes.

- Plugin root: /home/user/Claude-AI/plugins/hamcache. Athena scripts: /home/user/Claude-AI/plugins/hamcache/skills/athena/scripts. mutate.mjs: /home/user/Claude-AI/plugins/hamcache/skills/tests/scripts/mutate.mjs.
- Checkout: /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-finish-review-2, detached at 099469d (every piece merged). Two reviewers share it read-only: build any cargo target in your own CARGO_TARGET_DIR under your scratchpad, never in the checkout.
- Gather folder: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/round-2/ (fixed point a97d928, the tip round 1 reviewed; diff.patch, facts.md, spec-team.txt). Spec source: build/team.html → Task and Questions (the Questions rows are the lead's decisions; rows 10 and 11 set the Scalar palette, and round 1's findings (Round 1 table) are what the fix pieces had to fix). The maintainer's rule (0.3.5 adr D2): nothing new for a user to learn, handlers and routers written as before, generated documents and TypeScript clients byte-identical except where a decision says otherwise.
- Last merge's suite: build/suite.md (green, CI's 14 clippy and 14 test configurations included). Do not rerun the whole suite. One config: `env CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR={yours} cargo test -p axum-autodoc --all-features --test {name}`. The bun/tsc client tests are `#[ignore]`d and need e2e/node_modules; /opt/node22/bin/tsc exists. Delete your target dir before replying.
- Repository rules: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/rules.md.
- Scaffolding: build/scaffold-round-2{letter}/ via scaffold.mjs, prefix zz-r2{letter}-.
- End with `node /home/user/Claude-AI/plugins/hamcache/skills/athena/scripts/gather.mjs guard --root {checkout} --out {gather folder} --ignore zz-r2`.
- Reply: first line `done` or `failed: {reason}`, then verdict and findings per team-run.md, ending with `Not reached:`.
