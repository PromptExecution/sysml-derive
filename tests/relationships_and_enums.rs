use sysml_derive::{SysmlBlock, SysmlEnum};
use ufo_types::sysml::validate_sysml_v2;

#[allow(dead_code)]
#[derive(SysmlBlock)]
struct Node {
    name: String,
}

#[allow(dead_code)]
#[derive(SysmlBlock)]
#[sysml(specializes = "Node")]
struct Graph {
    #[sysml(part)]
    root: Node,
    #[sysml(part)]
    children: Vec<Node>,
    #[sysml(part)]
    fallback: Option<Node>,
    #[sysml(reference = "Node")]
    favorite_id: Option<String>,
}

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Effect {
    Allow,
    RequireConfirmation,
}

#[allow(dead_code)]
#[derive(SysmlEnum)]
enum Decision {
    Allow,
    Deny { reason: String },
    Redirect(String, Option<u8>),
}

#[test]
fn relationships_and_enums_match_golden_and_parse() {
    let model = [
        Node::sysml_block_def(),
        Graph::sysml_block_def(),
        Effect::sysml_enum_def(),
        Decision::sysml_enum_def(),
    ]
    .join("\n");

    assert_eq!(
        model,
        include_str!("fixtures/relationships_and_enums.sysml")
    );
    assert_eq!(Graph::sysml_type_references(), &["Node"]);
    assert!(Graph::sysml_block_def_checked(&["Node"]).is_ok());
    let validation = validate_sysml_v2(&model);
    assert!(
        validation.disposition.is_satisfied(),
        "{:?}",
        validation.disposition
    );
}
