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

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlBlock)]
struct r#type {
    r#match: String,
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlBlock)]
struct RawParent {
    #[sysml(part)]
    child: r#type,
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlEnum)]
enum RawVariants {
    r#type,
    r#match,
}

#[allow(dead_code, non_camel_case_types)]
#[derive(SysmlEnum)]
enum RawPayload {
    r#type { r#match: String },
    Other,
}

#[test]
fn raw_rust_identifiers_render_as_valid_sysml() {
    let model = [
        r#type::sysml_block_def(),
        RawParent::sysml_block_def(),
        RawVariants::sysml_enum_def(),
        RawPayload::sysml_enum_def(),
    ]
    .join("\n");
    assert!(model.contains("part def 'type'"));
    assert!(model.contains("attribute 'match'"));
    assert!(model.contains("enum 'type'"));
    assert!(model.contains("part def 'RawPayload::type'"));
    let result = validate_sysml_v2(&model);
    assert!(
        result.disposition.is_satisfied(),
        "{:?}",
        result.disposition
    );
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
