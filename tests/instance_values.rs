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
