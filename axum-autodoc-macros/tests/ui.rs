#[test]
fn api_on_a_method_without_api_impl_names_the_fix() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
