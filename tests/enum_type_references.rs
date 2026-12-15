//! Data-carrying enums expose type references and a checked emitter like structs.

use sysml_derive::SysmlEnum;

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum SimpleEffect {
    Allow,
    Deny,
}

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Status {
    Ok,
    Error { code: u16, message: String },
}

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Command {
    Start,
    Stop(String),
    Pause(Option<u64>),
}

#[test]
fn fieldless_enum_has_no_type_references() {
    let refs: &[&str] = SimpleEffect::sysml_type_references();
    assert!(refs.is_empty());
}

#[test]
fn fieldless_enum_checked_emits_immediately() {
    let result = SimpleEffect::sysml_enum_def_checked(&[]);
    assert_eq!(result.unwrap(), SimpleEffect::sysml_enum_def());
}

#[test]
fn data_enum_reports_concrete_type_references() {
    let refs = Status::sysml_type_references();
    assert!(refs.contains(&"ScalarValues::String"));
    assert!(refs.contains(&"ScalarValues::Natural"));
    assert_eq!(refs.len(), 2);
}

#[test]
fn data_enum_checked_emits_when_scope_is_complete() {
    let scope = Status::sysml_type_references().to_vec();
    let result = Status::sysml_enum_def_checked(&scope);
    assert_eq!(result.unwrap(), Status::sysml_enum_def());
}

#[test]
fn data_enum_checked_defers_when_scope_is_incomplete() {
    let missing = Status::sysml_enum_def_checked(&[]).unwrap_err();
    assert!(missing.contains(&"ScalarValues::String"));
    assert!(missing.contains(&"ScalarValues::Natural"));
}

#[test]
fn tuple_variant_types_are_tracked() {
    let refs = Command::sysml_type_references();
    assert!(refs.contains(&"ScalarValues::String"));
    assert!(refs.contains(&"ScalarValues::Natural"));
}

#[test]
fn generic_enum_parameters_are_not_concrete_types() {
    // Rust generics should not appear as SysML type references.
    #[allow(dead_code)]
    #[derive(SysmlEnum)]
    enum Generic<T> {
        Value(T),
        None,
    }
    let refs = Generic::<String>::sysml_type_references();
    // T is generic, not a concrete SysML type name.
    assert!(!refs.contains(&"T"));
    assert!(!refs.iter().any(|r| *r == "Generic"));
}
