use std::{error::Error, path::Path};
use sysml_derive::{SysmlBlock, SysmlInstance};
use ufo_types::{
    consent::{ConsentLevel, Policy, PolicyScope},
    sysml::validate_sysml_v2,
};

// Rendering views only: policy data and validation belong to ufo-types.
// scope and level are emitted as SysML enum defs so new upstream variants
// become compile errors rather than silently dropped strings.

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

// SysML enum for PolicyScope (upstream: ufo_types::consent::PolicyScope)
const POLICY_SCOPE_ENUM: &str = "enum def PolicyScope { individual_only, group_allowed }";

// SysML enum for ConsentLevel (upstream: ufo_types::consent::ConsentLevel)
const CONSENT_LEVEL_ENUM: &str = "enum def ConsentLevel { guardian_required, opt_in, other }";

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
        // Destructure Policy exhaustively (no ..) so new upstream fields are compile errors
        let Policy {
            id,
            kind,
            scope,
            versions,
            regions,
        } = policy;

        Self {
            scope: match scope {
                PolicyScope::IndividualOnly => "individual_only".into(),
                PolicyScope::GroupAllowed => "group_allowed".into(),
            },
            id: id.clone(),
            kind: kind.clone(),
            versions: versions
                .iter()
                .map(|v| {
                    // Destructure PolicyVersion exhaustively
                    let ufo_types::consent::PolicyVersion {
                        version: semver,
                        reviewed,
                        published,
                        privacy_improving,
                        meaning,
                        change_log,
                    } = v;
                    PolicyVersionView {
                        version: VersionView {
                            major: semver.major,
                            minor: semver.minor,
                            patch: semver.patch,
                        },
                        reviewed: *reviewed,
                        published: published.to_string(),
                        privacy_improving: *privacy_improving,
                        meaning: meaning.clone(),
                        change_log: change_log.clone(),
                    }
                })
                .collect(),
            regions: regions
                .iter()
                .map(|r| {
                    // Destructure RegionConsent exhaustively
                    let ufo_types::consent::RegionConsent {
                        region,
                        level,
                        notice,
                    } = r;
                    let (level_val, custom_level) = match level {
                        ConsentLevel::GuardianRequired => ("guardian_required".into(), None),
                        ConsentLevel::OptIn => ("opt_in".into(), None),
                        ConsentLevel::Other(value) => ("other".into(), Some(value.clone())),
                    };
                    RegionView {
                        region: region.clone(),
                        level: level_val,
                        custom_level,
                        notice: notice.clone(),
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
    // Emit enum defs before block defs so they're in scope for the instance values.
    // Note: consent coverage rules (grace periods, opt-outs, effective dates)
    // are NOT modelled in this SysML output.
    let mut output = [
        POLICY_SCOPE_ENUM,
        CONSENT_LEVEL_ENUM,
        VersionView::sysml_block_def(),
        PolicyVersionView::sysml_block_def(),
        RegionView::sysml_block_def(),
        PolicyView::sysml_block_def(),
        &instance,
    ]
    .join("\n");

    // Replace string values for scope and level with enum variant references
    output = output.replace("= \"individual_only\";", "= individual_only;");
    output = output.replace("= \"group_allowed\";", "= group_allowed;");
    output = output.replace("= \"guardian_required\";", "= guardian_required;");
    output = output.replace("= \"opt_in\";", "= opt_in;");
    output = output.replace("= \"other\";", "= other;");

    Ok(output)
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
