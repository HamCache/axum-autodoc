# Shared brief: release-0-3-5-finish

- Plugin root: /home/user/Claude-AI/plugins/hamcache. Builder method: skills/implement/steps/4-build-test-first.md → Builder mode. Load the `tests` skill before a test; `typescript-best-practices` before editing a .ts file.
- Repository rules (Rust, no stack skill): /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/rules.md.
- Maintainer's rule (adr D2): nothing new for a user to learn (no attribute, flag or config), handlers and routers written as before, generated documents and TypeScript clients byte-identical unless your piece says otherwise.
- Edit only your piece's files (and tests you add). Do not edit CHANGELOG.md: the changelog piece writes it; say in your reply the one CHANGELOG line your change needs, if any.
- Before replying, from your worktree: `cargo fmt --all --check`, the tests your change touches, and (whenever you changed any .rs file, tests included) `bash /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/clippy-matrix.sh` (CI's 14 clippy configurations; it must end `clippy matrix: 14 of 14 clean`) when you changed Rust. Use CARGO_BUILD_JOBS=2 and CARGO_PROFILE_DEV_DEBUG=0 (six builders share 4 CPUs). Delete your worktree's target/ before replying (the disk filled once). Commit nothing.
- Reply: first line `done` or `failed: {reason}`, then files changed and why, the result line of each run, and your CHANGELOG line.
