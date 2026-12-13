use serde::Deserialize;
use std::{error::Error, path::Path};
use sysml_derive::{SysmlBlock, SysmlEnum, SysmlInstance};

#[derive(Deserialize, SysmlEnum)]
#[serde(rename_all = "snake_case")]
enum ConsentLevel {
    GuardianRequired,
    OptIn,
}

#[derive(Deserialize, SysmlBlock, SysmlInstance)]
#[serde(deny_unknown_fields)]
struct RegionConsent {
    region: String,
    level: ConsentLevel,
    notice: Option<String>,
}

#[derive(Deserialize, SysmlBlock, SysmlInstance)]
#[serde(deny_unknown_fields)]
struct ConsentPolicy {
    revision: u32,
    #[sysml(part)]
    regions: Vec<RegionConsent>,
}

const FIXTURE: &str = include_str!("consent_policy.json");

fn model(json: &str) -> Result<String, Box<dyn Error>> {
    let policy: ConsentPolicy = serde_json::from_str(json)?;
    let instance = policy.sysml_instance("currentPolicy")?;
    Ok([
        ConsentLevel::sysml_enum_def(),
        RegionConsent::sysml_block_def(),
        ConsentPolicy::sysml_block_def(),
        &instance,
    ]
    .join("\n"))
}

fn check(actual: &str, expected: &str) -> Result<(), Box<dyn Error>> {
    if actual == expected {
        Ok(())
    } else {
        Err("examples/consent_policy.sysml differs; regenerate with --write".into())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let generated = model(FIXTURE)?;
    sysml_v2_parser::parse(&generated)?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/consent_policy.sysml");
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => print!("{generated}"),
        [mode] if mode == "--check" => check(&generated, &std::fs::read_to_string(path)?)?,
        [mode] if mode == "--write" => std::fs::write(path, generated)?,
        _ => return Err("usage: consent_policy [--check | --write]".into()),
    }
    Ok(())
}

#[test]
fn consent_policy_matches_golden_and_parses() {
    let generated = model(FIXTURE).unwrap();
    check(&generated, include_str!("consent_policy.sysml")).unwrap();
    sysml_v2_parser::parse(&generated).unwrap();
}

#[test]
fn rejects_unknown_level_and_detects_drift() {
    assert!(model(&FIXTURE.replace("guardian_required", "unknown")).is_err());
    let generated = model(FIXTURE).unwrap();
    let stale = generated.replace("Ask a parent.", "Ask your guardian.");
    assert!(check(&generated, &stale).is_err());
}

#[test]
fn empty_collection_and_absent_notice_have_zero_multiplicity() {
    let empty = model(r#"{"revision":1,"regions":[]}"#).unwrap();
    assert!(empty.contains("part :>> regions [0];"));
    sysml_v2_parser::parse(&empty).unwrap();
    let example = model(FIXTURE).unwrap();
    assert!(example.contains("attribute :>> notice [0];"));
}
