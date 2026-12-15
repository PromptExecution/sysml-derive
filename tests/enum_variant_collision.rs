//! Regression test: variant names must not collide with struct names or
//! with each other. Previously, `Decision { Deny(..) }` produced
//! `Decision_Deny` which could collide with a struct of the same name.

use sysml_derive::{SysmlBlock, SysmlEnum};
use ufo_types::sysml::validate_sysml_v2;

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Decision {
    Allow,
    Deny { reason: String },
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlBlock)]
struct Decision_Deny {
    code: u32,
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlEnum)]
enum A_B {
    C { x: u32 },
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlEnum)]
enum A {
    B_C { y: u32 },
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlEnum)]
enum r#part {
    r#def { v: u32 },
    B,
}

#[test]
fn variant_names_do_not_collide_with_struct_names() {
    let enum_def = Decision::sysml_enum_def();
    let block_def = Decision_Deny::sysml_block_def();

    // The variant part def must have a distinct name from the struct
    // Decision_Deny. The old naming scheme (Decision_Deny) would have
    // produced two definitions with the same name.
    assert!(
        !enum_def.contains("part def Decision_Deny :>"),
        "variant name collided with struct name: {}",
        enum_def
    );
    let model = [enum_def, block_def].join("\n");
    let result = validate_sysml_v2(&model);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}",
        result.disposition
    );
}

#[test]
fn variant_names_do_not_collide_with_each_other() {
    let enum_ab = A_B::sysml_enum_def();
    let enum_a = A::sysml_enum_def();

    // A_B variant C and A variant B_C must produce different part def names.
    // The old naming scheme (A_B_C for both) would have produced duplicates.
    assert!(
        !enum_ab.contains("part def A_B_C :>") || !enum_a.contains("part def A_B_C :>"),
        "variant names collided: both produced A_B_C"
    );
    let model = [enum_ab, enum_a].join("\n");
    let result = validate_sysml_v2(&model);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}",
        result.disposition
    );
}

#[test]
fn raw_ident_enum_variant_part_name_is_quoted_once() {
    let enum_def = r#part::sysml_enum_def();
    assert!(
        enum_def.contains("part def 'part::def' :> 'part'"),
        "variant part name should be quoted once: {}",
        enum_def
    );
    let model = format!("package P {{\n{enum_def}\n}}");
    let result = validate_sysml_v2(&model);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}",
        result.disposition
    );
}
