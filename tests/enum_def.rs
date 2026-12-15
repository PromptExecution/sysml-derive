//! `#[derive(SysmlEnum)]` on fieldless enums, validated against the real grammar.

use sysml_derive::SysmlEnum;
use ufo_types::sysml::validate_sysml_v2;

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Effect {
    Allow,
    RequireAdultConfirmation,
    Exclude,
}

#[test]
fn fieldless_enum_emits_enum_def_in_declaration_order() {
    assert_eq!(
        Effect::sysml_enum_def(),
        "enum def Effect {\n    enum Allow;\n    enum RequireAdultConfirmation;\n    enum Exclude;\n}\n"
    );
}

#[test]
fn enum_def_is_valid_sysml_v2() {
    let result = validate_sysml_v2(Effect::sysml_enum_def());
    assert!(
        result.disposition.is_satisfied(),
        "{:?}\n{}",
        result.disposition,
        Effect::sysml_enum_def()
    );
}
