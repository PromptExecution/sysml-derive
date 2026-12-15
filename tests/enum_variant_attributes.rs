//! Compile-fail tests: `#[sysml(...)]` on enum variants should be rejected.

#[test]
fn enum_variant_sysml_attributes_are_rejected() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/fixtures/enum_variant_attr_fieldless.rs");
    t.compile_fail("tests/fixtures/enum_variant_attr_data.rs");
}
