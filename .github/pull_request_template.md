## What this changes

<!-- What does this pull request do, and why? Link the issue it closes, for example "Closes #12". -->

## Checklist

- [ ] `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` pass
- [ ] `cargo test --workspace --all-features` passes
- [ ] Added or updated a test for the change
- [ ] Added a line under `## [Unreleased]` in `CHANGELOG.md` (if a user would notice the change)
- [ ] Updated the guide in `docs/` (if behaviour or the public API changed)
- [ ] Ran `e2e` (`cd e2e && bun install && bun run test`, with the `users` example running) if the OpenAPI document or the TypeScript client changed
