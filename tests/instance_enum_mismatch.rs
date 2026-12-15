use sysml_derive::{SysmlBlock, SysmlEnum, SysmlInstance};

#[derive(SysmlEnum)]
enum Effect {
    Allow,
    Deny,
}

#[derive(SysmlEnum)]
enum Outcome {
    Success,
    Failure,
}

#[derive(SysmlBlock, SysmlInstance)]
struct Policy {
    #[sysml(type = "Domain::Outcome")]
    decision: Effect,
}

#[derive(SysmlBlock, SysmlInstance)]
struct CorrectPolicy {
    #[sysml(type = "Domain::Effect")]
    decision: Effect,
}

impl Effect {
    fn sysml_enum_value(&self) -> &str {
        match self {
            Effect::Allow => "Effect::Allow",
            Effect::Deny => "Effect::Deny",
        }
    }
}

impl Outcome {
    fn sysml_enum_value(&self) -> &str {
        match self {
            Outcome::Success => "Outcome::Success",
            Outcome::Failure => "Outcome::Failure",
        }
    }
}

#[test]
fn enum_value_mismatch_is_detected() {
    let policy = Policy {
        decision: Effect::Allow,
    };
    let result = policy.sysml_instance("policy");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(
        error.contains("decision"),
        "error should mention field: {error}"
    );
    assert!(
        error.contains("Domain::Outcome"),
        "error should mention declared type: {error}"
    );
    assert!(
        error.contains("Effect::Allow"),
        "error should mention the literal: {error}"
    );
}

#[test]
fn matching_enum_value_is_allowed() {
    let policy = CorrectPolicy {
        decision: Effect::Allow,
    };
    let result = policy.sysml_instance("policy");
    assert!(result.is_ok());
    let usage = result.unwrap();
    assert!(
        usage.contains("Effect::Allow"),
        "should emit the enum value: {usage}"
    );
}
