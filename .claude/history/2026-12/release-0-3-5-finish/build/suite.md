| check | exit | seconds | result |
| --- | --- | --- | --- |
| fmt | 0 | 0.6 |  |
| clippy | 101 | 0.6 | error: could not compile `axum-autodoc` (test "features") due to 2 previous errors |
| msrv | 0 | 0.4 | Finished `dev` profile [unoptimized] target(s) in 0.37s |
| clippy-matrix | 1 | 24.6 | clippy failed: AXUM_AUTODOC_ENABLED=true --all-features |
| test-all | 0 | 100.9 | test result: ok. 888 passed; 0 failed; 46 ignored (61 test binaries summed) |
| test-none | 0 | 28.1 | test result: ok. 481 passed; 0 failed; 0 ignored (59 test binaries summed) |
| test-disabled | 0 | 38.4 | test result: ok. 307 passed; 0 failed; 0 ignored (60 test binaries summed) |
| test-matrix | 0 | 317.4 | test result: ok. 7005 passed; 0 failed; 138 ignored (829 test binaries summed) |
| doc | 0 | 1.3 | Generated /home/user/axum-autodoc/.claude/worktrees/team-release-0-3-5-finish/target/doc/axum_autodoc/index.html and 1 o |

suite: red (clippy, clippy-matrix)

### clippy
    |
189 |       let argument = body
    |  ____________________^
190 | |         .split("Scalar.createApiReference('#app', ")
191 | |         .nth(1)
192 | |         .and_then(|rest| rest.split("</script>").next())
193 | |         .and_then(|rest| rest.strip_suffix(')'))
194 | |         .expect("the page calls Scalar.createApiReference");
    | |___________________________________________________________^
    |
    = note: if this value is `None`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#expect_used
    = note: `-D clippy::expect-used` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::expect_used)]`

error: used `expect()` on a `Result` value
   --> axum-autodoc/tests/features.rs:195:5
    |
195 |     serde_json::from_str(argument).expect("the argument is JSON")
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: if this value is an `Err`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#expect_used

error: could not compile `axum-autodoc` (test "features") due to 2 previous errors

### clippy-matrix
189 |       let argument = body
    |  ____________________^
190 | |         .split("Scalar.createApiReference('#app', ")
191 | |         .nth(1)
192 | |         .and_then(|rest| rest.split("</script>").next())
193 | |         .and_then(|rest| rest.strip_suffix(')'))
194 | |         .expect("the page calls Scalar.createApiReference");
    | |___________________________________________________________^
    |
    = note: if this value is `None`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#expect_used
    = note: `-D clippy::expect-used` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::expect_used)]`

error: used `expect()` on a `Result` value
   --> axum-autodoc/tests/features.rs:195:5
    |
195 |     serde_json::from_str(argument).expect("the argument is JSON")
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: if this value is an `Err`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#expect_used

error: could not compile `axum-autodoc` (test "features") due to 2 previous errors
clippy failed: AXUM_AUTODOC_ENABLED=true --all-features
