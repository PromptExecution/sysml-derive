use std::{error::Error, path::Path};
use sysml_derive::{SysmlBlock, SysmlInstance};
use ufo_types::{
    consent::{ConsentLevel, Policy, PolicyScope},
    sysml::validate_sysml_v2,
};

// Rendering views only: policy data and validation belong to ufo-types.
#[derive(SysmlBlock, SysmlInstance)]
struct VersionView {
    major: u64,
    minor: u64,
    patch: u64,
}

#[derive(SysmlBlock, SysmlInstance)]
struct PolicyVersionView {
    #[sysml(part)]
    version: VersionView,
    reviewed: bool,
    published: String,
    privacy_improving: bool,
    meaning: String,
    change_log: String,
}

#[derive(SysmlBlock, SysmlInstance)]
struct RegionView {
    region: String,
    level: String,
    custom_level: Option<String>,
    notice: Option<String>,
}

#[derive(SysmlBlock, SysmlInstance)]
struct PolicyView {
    scope: String,
    id: String,
    kind: String,
    #[sysml(part)]
    versions: Vec<PolicyVersionView>,
    #[sysml(part)]
    regions: Vec<RegionView>,
}

impl From<&Policy> for PolicyView {
    fn from(policy: &Policy) -> Self {
        Self {
            scope: match policy.scope {
                PolicyScope::IndividualOnly => "individual_only",
                PolicyScope::GroupAllowed => "group_allowed",
            }
            .into(),
            id: policy.id.clone(),
            kind: policy.kind.clone(),
            versions: policy
                .versions
                .iter()
                .map(|v| PolicyVersionView {
                    version: VersionView {
                        major: v.version.major,
                        minor: v.version.minor,
                        patch: v.version.patch,
                    },
                    reviewed: v.reviewed,
                    published: v.published.to_string(),
                    privacy_improving: v.privacy_improving,
                    meaning: v.meaning.clone(),
                    change_log: v.change_log.clone(),
                })
                .collect(),
            regions: policy
                .regions
                .iter()
                .map(|r| {
                    let (level, custom_level) = match &r.level {
                        ConsentLevel::GuardianRequired => ("guardian_required", None),
                        ConsentLevel::OptIn => ("opt_in", None),
                        ConsentLevel::Other(value) => ("other", Some(value.clone())),
                    };
                    RegionView {
                        region: r.region.clone(),
                        level: level.into(),
                        custom_level,
                        notice: r.notice.clone(),
                    }
                })
                .collect(),
        }
    }
}

const FIXTURE: &str = include_str!("consent_policy.json");

fn model(json: &str) -> Result<String, Box<dyn Error>> {
    let policy: Policy = serde_json::from_str(json)?;
    policy.validate()?;
    let instance = PolicyView::from(&policy).sysml_instance("currentPolicy")?;
    Ok([
        VersionView::sysml_block_def(),
        PolicyVersionView::sysml_block_def(),
        RegionView::sysml_block_def(),
        PolicyView::sysml_block_def(),
        &instance,
    ]
    .join("\n"))
}

fn validate(text: &str) -> Result<(), Box<dyn Error>> {
    let result = validate_sysml_v2(text);
    if result.disposition.is_satisfied() {
        Ok(())
    } else {
        Err(format!("invalid SysML: {:?}", result.disposition).into())
    }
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
    validate(&generated)?;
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
    validate(&generated).unwrap();
}

#[test]
fn rejects_invalid_input_and_detects_drift() {
    assert!(model(&FIXTURE.replace("guardian_required", "unknown")).is_err());
    assert!(model(&FIXTURE.replace("\"reviewed\": true", "\"reviewed\": false")).is_err());
    assert!(model(&FIXTURE.replace("\"kind\":", "\"unknown\": 1, \"kind\":")).is_err());
    let generated = model(FIXTURE).unwrap();
    assert!(check(
        &generated,
        &generated.replace("Ask a parent.", "Ask your guardian.")
    )
    .is_err());
}

#[test]
fn preserves_custom_levels_and_empty_regions() {
    let mut policy: Policy = serde_json::from_str(FIXTURE).unwrap();
    policy.regions[0].level = ConsentLevel::Other("local rule".into());
    let custom = model(&serde_json::to_string(&policy).unwrap()).unwrap();
    assert!(custom.contains("attribute :>> custom_level [1] = \"local rule\";"));
    validate(&custom).unwrap();
    policy.regions.clear();
    let empty = model(&serde_json::to_string(&policy).unwrap()).unwrap();
    assert!(empty.contains("part :>> regions [0];"));
    validate(&empty).unwrap();
    assert!(model(FIXTURE)
        .unwrap()
        .contains("attribute :>> notice [0];"));
}
