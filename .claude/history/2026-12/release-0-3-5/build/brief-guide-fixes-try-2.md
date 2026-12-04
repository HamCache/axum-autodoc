Piece: guide-fixes (try 2). Worktree: /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-guide-fixes (branch team/release-0-3-5--guide-fixes-try-2). The worktree is branched from the integration tip and holds try 1's whole change uncommitted (the lead restored it); keep all of it and fix only what below names.

Try 1 failed at the merge: the suite went red in all three build modes on axum-autodoc/tests/coverage_tables.rs (the lead's suite log: /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/suite.md). That test parses the tables of docs/guide/inference.md (the Extractors, Responses, the crate's own `## Responses` and `### Errors` tables) against tests/doc_parity.rs ROWS and tests/wire_truth.rs, and pins the row counts (extractors 36, responses 45, own responses 21, errors 23). Failure lines:
- `ROWS of tests/doc_parity.rs and the Extractors, Responses and Errors tables of docs/guide/inference.md differ / in the tables, not in ROWS: ["&'static [u8; N]", "()", "(StatusCode, T)", "T: DocOutput", "TypedHeader<H>", "extra"]`
- `tests/wire_truth.rs and the Responses and Errors tables ... differ / in the tables, with no wire row: ["&'static [u8; N]", "()", "CookieJar", "PrivateCookieJar<K>", "SignedCookieJar<K>", "T: DocOutput", "TypedHeader<H>", "extra"]`
- `the_parsers_find_the_rows_that_exist_today` (the counts).

Read coverage_tables.rs to see how it parses a table (which heading, which column). Those tables are the guide's contract with the parity and wire tests: a row there must be a type the tests cover. So in inference.md: put the coverage rows you added or renamed back to the names and count the tests expect, and move the facts you wanted to add (e.g. the R14 axum-extra types, unit, tuples, byte arrays, TypedHeader) out of those parsed tables: prose or a list under its own heading that the parser does not read (check the parser's heading match so your new heading is not caught). Do not edit any test or .rs file: if a fact you need can only live in a parsed table, reply `failed: contract needs {file}` with the row.

Your files: only docs/guide/inference.md for this fix (the rest of try 1's change stays as it is).

Then run, in the worktree: `cargo test -p axum-autodoc --all-features --test coverage_tables` and the same with `--no-default-features` (green both; quote the result lines), plus `bun check-snippets.ts` and `npx vitepress build` in docs/ (the nine new pages are merged now, so expect no dead links). Then the suite per the shared brief (`--only fmt,clippy,test-all,test-none,test-disabled`).

Everything else: read /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5/build/brief-shared.md and follow it.
