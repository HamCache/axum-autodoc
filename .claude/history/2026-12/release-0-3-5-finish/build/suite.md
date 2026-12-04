| check | exit | seconds | result |
| --- | --- | --- | --- |
| fmt | 0 | 0.7 |  |
| clippy | 0 | 0.5 | Finished `dev` profile [unoptimized] target(s) in 0.34s |
| clippy-matrix | 0 | 64.0 | clippy matrix: 14 of 14 clean |
| test-all | 0 | 280.1 | test result: ok. 878 passed; 0 failed; 44 ignored (61 test binaries summed) |
| test-none | 0 | 86.5 | test result: ok. 476 passed; 0 failed; 0 ignored (59 test binaries summed) |
| test-disabled | 0 | 122.3 | test result: ok. 307 passed; 0 failed; 0 ignored (60 test binaries summed) |
| test-matrix | signal SIGTERM | 266.2 | killed by SIGTERM, not by this script |
| doc | 0 | 2.5 | Generated /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-finish/target/doc/axum_autodoc/index.html and 1 o |

suite: red (test-matrix)

### test-matrix
[0mtest [0m[1mtests/ui/api_impl_opaque_without_body.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/api_on_method_without_api_impl.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/api_twice.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/doc_error_misplaced_option.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/doc_error_variant_without_status.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/impl_into_response_without_body.rs[0m ... [0m[32mok
[0mtest [0m[1mtests/ui/status_out_of_range.rs[0m ... [0m[32mok
[0m

.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s


running 94 tests
....................................................................................... 87/94
.......
test result: ok. 94 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

all doctests ran in 3.46s; merged doctests compilation took 3.26s

running 4 tests
....
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

all doctests ran in 0.80s; merged doctests compilation took 0.79s
