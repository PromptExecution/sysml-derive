//! Verify the consent example emits SysML enum defs for scope and level
//! instead of free strings.

use std::process::Command;

#[test]
fn consent_emits_enum_defs_for_scope_and_level() {
    // Run the example to generate the SysML
    let output = Command::new("cargo")
        .args(["run", "-p", "sysml-derive", "--example", "consent_policy"])
        .output()
        .expect("failed to run consent_policy example");
    assert!(
        output.status.success(),
        "example failed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );

    let generated = String::from_utf8(output.stdout).expect("non-UTF8 output");

    // scope should be an enum, not a string
    assert!(
        generated.contains("enum def PolicyScope"),
        "missing PolicyScope enum def"
    );
    assert!(
        generated.contains("individual_only"),
        "missing individual_only variant"
    );

    // level should be an enum, not a string
    assert!(
        generated.contains("enum def ConsentLevel"),
        "missing ConsentLevel enum def"
    );
    assert!(
        generated.contains("guardian_required"),
        "missing guardian_required variant"
    );
    assert!(generated.contains("opt_in"), "missing opt_in variant");
    assert!(generated.contains("other"), "missing other variant");

    // Instance values should reference enum variants, not strings
    assert!(
        generated.contains("= individual_only;")
            || generated.contains("= PolicyScope::individual_only;"),
        "scope value should reference enum variant, not string"
    );
    assert!(
        generated.contains("= guardian_required;")
            || generated.contains("= ConsentLevel::guardian_required;"),
        "level value should reference enum variant, not string"
    );

    // No string literals for scope/level values
    assert!(
        !generated.contains("\"individual_only\"")
            && !generated.contains("\"guardian_required\"")
            && !generated.contains("\"opt_in\""),
        "scope/level values should not be string literals"
    );
}
