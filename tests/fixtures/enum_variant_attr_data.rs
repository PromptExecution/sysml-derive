use sysml_derive::SysmlEnum;

#[derive(SysmlEnum)]
enum E {
    #[sysml(specialises = "Typo")]
    A { v: u32 },
    B,
}

fn main() {}
