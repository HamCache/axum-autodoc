Piece: fix-round-4 (try 1). Worktree: /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-fix-round-4 (branch team/release-0-3-5--fix-round-4).

Round 4's findings (reply: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/round-4.md). Your files, and only these: axum-autodoc/src/domain/errors.rs (rustdoc only), docs/guide/getting-started.md, docs/index.md. No code change: the lead chose to narrow the text, not to change the extractor.

1. errors.rs ~:165, MissingCredentials rustdoc: the clause "a bearer header that carries a token is checked and refused when it is wrong" is false for a header value that is not visible ASCII (`Bearer abc\xffdef` gives None under Option<Auth<C>> over HTTP/1.1; the required Auth refuses it with this error). Rewrite the sentence so every case it states is what the round-4 run measured: no header, another scheme, a bare Bearer, and a header value that is not ASCII text give None under Option<Auth<C>>; a Bearer header with an ASCII token is checked and a wrong one is refused (401 invalid token). Short, for a user. Run the scaffold /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/scaffold-round-4/axum-autodoc/tests/zz-r4-optional_auth_cases.rs.txt as a temporary test before and after (its assertion encodes the old sentence, so it stays red; quote its line, and check your new sentence against each case it prints), then delete it.
2. getting-started.md:205 and index.md:238: the AppState link `#L53-L66` becomes `#L53-L68` (the FromRef impl ends at :68).

Checks: `cargo test -p axum-autodoc --all-features --doc`; in docs/, `bun check-snippets.ts` and `npx vitepress build`; the suite per the shared brief with `--only fmt,clippy,doc`.

Everything else: read /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/brief-shared.md first and follow it.
