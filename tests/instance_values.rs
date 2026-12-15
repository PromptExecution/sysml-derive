use serde::Deserialize;
use sysml_derive::{SysmlBlock, SysmlInstance};
use ufo_types::sysml::validate_sysml_v2;

#[derive(Deserialize, SysmlBlock, SysmlInstance)]
struct Limits {
    configured: bool,
    threshold: i32,
    ratio: f64,
    labels: Vec<String>,
}

#[derive(Deserialize, SysmlBlock, SysmlInstance)]
struct Settings {
    #[sysml(part)]
    limits: Option<Limits>,
    #[sysml(reference = "Limits")]
    selected_ids: Vec<String>,
}

#[allow(non_camel_case_types)]
#[derive(SysmlBlock, SysmlInstance)]
struct r#type {
    r#match: String,
}

#[derive(SysmlBlock, SysmlInstance)]
struct RawParent {
    #[sysml(part)]
    r#type: Vec<r#type>,
}

#[test]
fn raw_identifiers_in_instance_values_parse() {
    let parent = RawParent {
        r#type: vec![r#type {
            r#match: "value".into(),
        }],
    };
    let usage = parent.sysml_instance("parent").unwrap();
    assert!(usage.contains("part :>> 'type' [1];"));
    assert!(
        usage.contains("attribute :>> 'match' [1] = \"value\";"),
        "{usage}"
    );
    let model = [
        r#type::sysml_block_def(),
        RawParent::sysml_block_def(),
        &usage,
    ]
    .join("\n");
    let validation = validate_sysml_v2(&model);
    assert!(
        validation.disposition.is_satisfied(),
        "{:?}",
        validation.disposition
    );
}

#[test]
fn instance_values_parse_with_optional_parts_and_references() {
    let settings: Settings =
        serde_json::from_str(include_str!("fixtures/instance_values.json")).unwrap();
    let usage = settings.sysml_instance("settings").unwrap();
    assert!(usage.contains("ref part :>> selected_ids [2] = ('ref\\'1', 'ref-2');"));
    assert!(usage.contains(r#"attribute :>> labels [2] = ("first", "second\nline");"#));
    let model = [
        Limits::sysml_block_def(),
        Settings::sysml_block_def(),
        &usage,
    ]
    .join("\n");
    let validation = validate_sysml_v2(&model);
    assert!(
        validation.disposition.is_satisfied(),
        "{:?}",
        validation.disposition
    );
}

#[test]
fn instance_values_reject_nonfinite_numbers_and_invalid_names() {
    let mut settings: Settings =
        serde_json::from_str(include_str!("fixtures/instance_values.json")).unwrap();
    assert!(settings.sysml_instance("").is_err());
    settings.limits.as_mut().unwrap().ratio = f64::INFINITY;
    assert!(settings
        .sysml_instance("settings")
        .unwrap_err()
        .contains("ratio"));
}
