use sysml_derive::SysmlBlock;
use ufo_types::sysml::validate_sysml_v2;

#[allow(dead_code)]
#[derive(SysmlBlock)]
struct Collections {
    #[sysml(type = "Node")]
    items: std::collections::HashSet<u8>,
    #[sysml(type = "Node")]
    sorted: std::collections::BTreeSet<u8>,
    #[sysml(type = "Node")]
    queue: std::collections::VecDeque<u8>,
    #[sysml(type = "Node")]
    fixed: [u8; 3],
}

#[test]
fn set_types_emit_unbounded_multiplicity() {
    let def = Collections::sysml_block_def();
    assert!(def.contains("attribute items : Node[*];"));
    assert!(def.contains("attribute sorted : Node[*];"));
    assert!(def.contains("attribute queue : Node[*];"));
}

#[test]
fn array_type_emits_fixed_multiplicity() {
    let def = Collections::sysml_block_def();
    assert!(def.contains("attribute fixed : Node[3];"));
}

#[test]
fn collection_multiplicities_are_valid_sysml() {
    let result = validate_sysml_v2(Collections::sysml_block_def());
    assert!(
        result.disposition.is_satisfied(),
        "{:?}",
        result.disposition
    );
}
