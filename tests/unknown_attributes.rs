use sysml_derive::SysmlBlock;

#[derive(SysmlBlock)]
struct GoodBlock {
    x: u32,
}

#[derive(SysmlBlock)]
#[sysml(specializes = "Base")]
struct SpecializedBlock {
    x: u32,
}

#[test]
fn good_block_compiles() {
    let def = GoodBlock::sysml_block_def();
    assert!(def.contains("part def GoodBlock"));
}

#[test]
fn specialized_block_compiles() {
    let def = SpecializedBlock::sysml_block_def();
    assert!(def.contains("part def SpecializedBlock :> Base"));
}

fn main() {}
