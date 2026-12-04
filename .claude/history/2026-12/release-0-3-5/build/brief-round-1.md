# Round 1 brief: axum-autodoc 0.3.5 team run

Load athena (Skill tool, `hamcache:athena`) with arguments that end with the line:
No review folder: return the findings to the run.
and run it under {plugin root}/skills/athena/phases/team-run.md. Review only your area (first line of your prompt); leave every other file alone.

- Plugin root: /home/user/Claude-AI/plugins/hamcache. Athena scripts: /home/user/Claude-AI/plugins/hamcache/skills/athena/scripts. mutate.mjs: /home/user/Claude-AI/plugins/hamcache/skills/tests/scripts/mutate.mjs.
- Checkout: your area's own review worktree (your prompt names it), detached at the merged work. Nobody else writes it.
- Fixed point: 1d71e5b66a0bc6e8dd7ac7ad150b9d85627e1f2f, the commit the run started on (the 0.3.4 code).
- Gather folder: your prompt names it (build/round-1a/ or build/round-1b/); read diff.patch, facts.md and the spec texts there instead of running those git commands again.
- Scaffolding: save to /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/scaffold-round-1{letter}/ with scaffold.mjs, prefix zz-r1{letter}-.
- Time box: ten minutes (a chosen number); at the box, stop hunting and end with `Not reached: {files or paths, or nothing}`.
- Spec source: plan/spec.html (spec-spec.txt in the gather folder) and build/team.html (spec-team.txt). The maintainer's decisions are adr.html D2 (ease of use above all: no new attribute, flag or config to learn; no change to how handlers or routers are written; documents and clients byte-identical) and D6 (R1 to R35 with Q1 to Q4 defaults). Lead's choices are build/team.html → Questions.
- Last merge's suite: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/suite.md (green). Do not run the whole suite again. One test file: `env CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 cargo test -p axum-autodoc --all-features --test {name}` (or `--lib {filter}`); the suite line is `node /home/user/Claude-AI/plugins/hamcache/skills/autopilot/scripts/checks.mjs --root {checkout} --file /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/checks.json`. Delete any target/ you create before replying (the disk filled once).
- Repository rules (no stack skill covers Rust): /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/rules.md.
- End with `node /home/user/Claude-AI/plugins/hamcache/skills/athena/scripts/gather.mjs guard --root {checkout} --out {gather folder} --ignore zz-r1`.
