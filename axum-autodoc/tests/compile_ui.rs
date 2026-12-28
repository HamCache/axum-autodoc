#![cfg(not(autodoc_disabled))]

#[test]
fn handler_types_compile_as_documented() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/tuple_arity.rs");
    cases.pass("tests/ui/pass/response_types.rs");
    cases.pass("tests/ui/pass/error_types.rs");
    #[cfg(feature = "extra")]
    {
        cases.pass("tests/ui/pass/extra_response_types.rs");
        cases.pass("tests/ui/pass/extra_error_types.rs");
    }
    #[cfg(feature = "multipart")]
    cases.pass("tests/ui/pass/multipart_error_types.rs");
    #[cfg(feature = "validator")]
    cases.pass("tests/ui/pass/with_validator.rs");
}

#[cfg(all(
    feature = "macros",
    feature = "ts",
    feature = "extra",
    feature = "garde",
    feature = "jwt",
    feature = "multipart",
    feature = "sse",
    feature = "test-client",
    feature = "validator",
    feature = "ws"
))]
#[test]
fn uncovered_types_name_the_missing_trait() {
    trybuild::TestCases::new().compile_fail("tests/ui/fail/*.rs");
}
