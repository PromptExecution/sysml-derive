use sysml_derive::SysmlEnum;

#[derive(SysmlEnum)]
enum E {
    #[sysml(specialises = "Typo")]
    A,
    B,
}

fn main() {}
