use sysml_derive::{SysmlBlock, SysmlInstance};

#[derive(SysmlBlock, SysmlInstance)]
struct PrecisionSettings {
    ratio: f64,
}

#[test]
fn rational_values_retain_exact_decimal_text() {
    let settings = PrecisionSettings { ratio: 0.1 };
    let usage = settings.sysml_instance("settings").unwrap();
    // 0.1 as f64 prints as "0.1" — no precision loss.
    assert!(usage.contains("attribute :>> ratio [1] = 0.1;"), "{usage}");
}

#[test]
fn rational_values_reject_nan() {
    let settings = PrecisionSettings { ratio: f64::NAN };
    let err = settings.sysml_instance("settings").unwrap_err();
    assert!(err.contains("ratio"), "{err}");
}

#[test]
fn rational_values_reject_infinity() {
    let settings = PrecisionSettings {
        ratio: f64::INFINITY,
    };
    let err = settings.sysml_instance("settings").unwrap_err();
    assert!(err.contains("ratio"), "{err}");
}

#[test]
fn rational_values_reject_negative_infinity() {
    let settings = PrecisionSettings {
        ratio: f64::NEG_INFINITY,
    };
    let err = settings.sysml_instance("settings").unwrap_err();
    assert!(err.contains("ratio"), "{err}");
}
