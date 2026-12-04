| check | exit | seconds | result |
| --- | --- | --- | --- |
| fmt | 0 | 0.5 |  |
| clippy | 0 | 0.2 | Finished `dev` profile [unoptimized] target(s) in 0.16s |
| test-all | 101 | 76.1 | test result: FAILED. 311 passed; 3 failed; 0 ignored (12 test binaries summed) |
| test-none | 101 | 15.1 | test result: FAILED. 205 passed; 3 failed; 0 ignored (12 test binaries summed) |
| test-disabled | 101 | 36.7 | test result: FAILED. 69 passed; 3 failed; 0 ignored (12 test binaries summed) |
| doc | 0 | 1.2 | Generated /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5/target/doc/axum_autodoc/index.html and 1 other fi |

suite: red (test-all, test-none, test-disabled)

### test-all
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- parity_rows_match_the_three_tables stdout ----

thread 'parity_rows_match_the_three_tables' (20395) panicked at axum-autodoc/tests/coverage_tables.rs:135:5:
ROWS of tests/doc_parity.rs and the Extractors, Responses and Errors tables of docs/guide/inference.md differ
in the tables, not in ROWS: ["&'static [u8; N]", "()", "(StatusCode, T)", "T: DocOutput", "TypedHeader<H>", "extra"]
in ROWS, in no table: []
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: coverage_tables::parity_rows_match_the_three_tables
   3: coverage_tables::parity_rows_match_the_three_tables::{closure#0}
   4: <coverage_tables::parity_rows_match_the_three_tables::{closure#0} as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    parity_rows_match_the_three_tables
    the_parsers_find_the_rows_that_exist_today
    wire_rows_match_the_responses_and_errors_tables

test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

error: test failed, to rerun pass `-p axum-autodoc --test coverage_tables`

### test-none
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- wire_rows_match_the_responses_and_errors_tables stdout ----

thread 'wire_rows_match_the_responses_and_errors_tables' (32333) panicked at axum-autodoc/tests/coverage_tables.rs:104:5:
tests/wire_truth.rs and the Responses and Errors tables of docs/guide/inference.md differ
in the tables, with no wire row: ["&'static [u8; N]", "()", "CookieJar", "PrivateCookieJar<K>", "SignedCookieJar<K>", "T: DocOutput", "TypedHeader<H>", "extra"]
in the wire rows, in no table: []
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: coverage_tables::wire_rows_match_the_responses_and_errors_tables
   3: coverage_tables::wire_rows_match_the_responses_and_errors_tables::{closure#0}
   4: <coverage_tables::wire_rows_match_the_responses_and_errors_tables::{closure#0} as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    parity_rows_match_the_three_tables
    the_parsers_find_the_rows_that_exist_today
    wire_rows_match_the_responses_and_errors_tables

test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

error: test failed, to rerun pass `-p axum-autodoc --test coverage_tables`

### test-disabled
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- wire_rows_match_the_responses_and_errors_tables stdout ----

thread 'wire_rows_match_the_responses_and_errors_tables' (13417) panicked at axum-autodoc/tests/coverage_tables.rs:104:5:
tests/wire_truth.rs and the Responses and Errors tables of docs/guide/inference.md differ
in the tables, with no wire row: ["&'static [u8; N]", "()", "CookieJar", "PrivateCookieJar<K>", "SignedCookieJar<K>", "T: DocOutput", "TypedHeader<H>", "extra"]
in the wire rows, in no table: []
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: coverage_tables::wire_rows_match_the_responses_and_errors_tables
   3: coverage_tables::wire_rows_match_the_responses_and_errors_tables::{closure#0}
   4: <coverage_tables::wire_rows_match_the_responses_and_errors_tables::{closure#0} as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    parity_rows_match_the_three_tables
    the_parsers_find_the_rows_that_exist_today
    wire_rows_match_the_responses_and_errors_tables

test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

error: test failed, to rerun pass `-p axum-autodoc --test coverage_tables`
