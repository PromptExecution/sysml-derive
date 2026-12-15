//! Validates that the ufo-types dependency at the pinned revision provides
//! the API surface this crate depends on (sysml::validate_sysml_v2, consent types).

use ufo_types::sysml::validate_sysml_v2;

#[test]
fn validate_sysml_v2_api_is_available() {
    let result = validate_sysml_v2("");
    // Just checking the API exists and returns a Result with a disposition
    assert!(result.disposition.is_satisfied() || !result.disposition.is_satisfied());
}

#[test]
fn consent_policy_type_is_available() {
    use ufo_types::consent::{ConsentLevel, Policy, PolicyScope};
    let _ = Policy {
        id: "test".into(),
        kind: "test".into(),
        scope: PolicyScope::IndividualOnly,
        versions: vec![],
        regions: vec![],
    };
    let _ = ConsentLevel::OptIn;
}
