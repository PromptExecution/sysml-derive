//! SysML v2 reserved words used as Rust identifiers must be quoted in output.

use sysml_derive::{SysmlBlock, SysmlEnum};
use ufo_types::sysml::validate_sysml_v2;

// A struct with a field named after a SysML reserved word ("part").
#[allow(dead_code)]
#[derive(SysmlBlock)]
struct PartHolder {
    part: String,
}

// A fieldless enum with variants named after reserved words.
#[allow(dead_code)]
#[derive(SysmlEnum)]
enum StatusKind {
    def,
    Ok,
}

#[test]
fn reserved_word_field_is_quoted_and_valid() {
    let text = PartHolder::sysml_block_def();
    // The field "part" must be quoted because it's a SysML reserved word.
    assert!(
        text.contains("attribute 'part'"),
        "field 'part' must be quoted: {text}"
    );
    let result = validate_sysml_v2(text);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}\n{}",
        result.disposition,
        text
    );
}

#[test]
fn reserved_word_enum_variants_are_quoted_and_valid() {
    let text = StatusKind::sysml_enum_def();
    assert!(
        text.contains("enum 'def';"),
        "variant 'def' must be quoted: {text}"
    );
    // "Ok" is not a SysML reserved word, so it should not be quoted.
    assert!(
        text.contains("enum Ok;"),
        "variant 'Ok' should not be quoted: {text}"
    );
    let result = validate_sysml_v2(text);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}\n{}",
        result.disposition,
        text
    );
}
