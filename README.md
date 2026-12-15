# sysml-derive

`#[derive(SysmlBlock)]` walks a named Rust struct and emits a SysML v2 `part def`.
The generated implementation preserves Rust generics and where clauses.

```rust
use sysml_derive::SysmlBlock;

#[derive(SysmlBlock)]
struct Controller {
    enabled: bool,
    label: String,
}

let scope = ["ScalarValues::Boolean", "ScalarValues::String"];
let text = Controller::sysml_block_def_checked(&scope).unwrap();
```

`sysml_type_references()` lists sorted unique dependencies. The checked emitter
returns every missing name, including library and domain references. Its caller
supplies the inventory resolved from the selected model and pinned libraries;
a list of invented names is not evidence of semantic validity. Parser acceptance,
type/metaclass compatibility and native server retention require their own checks.
The legacy unchecked `sysml_block_def()` remains available for callers performing
that validation elsewhere.

Rust primitives map to ScalarValues names. String maps to ScalarValues::String;
Vec values use `[*]`, Option values use `[0..1]`. The existing DateTime-to-String
approximation also works inside either wrapper. It does not preserve timestamp
semantics unless a caller supplies and resolves an explicit modeled type.

Use `#[sysml(type = "Domain::Timestamp")]` on a field to select a domain symbol.
For an outer Vec or Option, the mapping describes the contained value type.
For example a `Vec<Vec<u8>>` field mapped to `Domain::ByteSequence` becomes
`Domain::ByteSequence[*]`: each inner collection is a declared domain value.
This is an authored mapping requiring a corresponding definition, not an
automatically inferred lossless conversion. Without a mapping, unsupported
generics, nested collections, associated types and references fail at compile time.
The original Rust source remains the evidence for those shapes.

## Part relationships

```rust
use sysml_derive::SysmlBlock;

#[derive(SysmlBlock)]
struct Skill;

#[derive(SysmlBlock)]
#[sysml(specializes = "Skill")]
struct SkillGroup {
    #[sysml(part)]
    primary: Skill,
    #[sysml(part)]
    extra: Vec<Skill>,
    #[sysml(part)]
    fallback: Option<Skill>,
    #[sysml(reference = "Skill")]
    prerequisite_id: Option<String>,
}
```

`part` declares composition with one, zero or more, or zero or one values.
`reference` declares a non-composite `ref part` and takes the target model
symbol. The Rust field stores an ID and determines the multiplicity. The
definition contains no ID binding. `specializes` declares the superclass and
also adds it to the checked emitter's required symbols.

The derive sees the fields' Rust syntax, so mark composition explicitly.
Unannotated fields keep their existing attribute behavior. Use `type` with
`part` when a Rust path or alias differs from the SysML type name.

## Enums

`#[derive(SysmlEnum)]` generates the constant `sysml_enum_def()` method. A
fieldless enum becomes an `enum def`, with members in Rust declaration order.
An enum with payloads becomes an abstract `part def` and a specialization
named `Enum_Variant` for each variant, including unit variants. This preserves
the distinct types and fields of each alternative. Named fields use their Rust
names. Tuple fields are named `value_0`, `value_1`, and so on. Payload fields use
the same type, multiplicity and relationship rules as block fields. Serde
renames affect the wire format and leave the generated SysML names unchanged.

## Concrete policies

Add `#[derive(SysmlBlock, SysmlInstance)]` to a named or unit struct and call
`value.sysml_instance("name")` to emit one part usage. Its members redefine
declared fields with concrete scalar or fieldless-enum values. Composed fields
recursively emit their values and require `SysmlInstance` on their types.
Collections emit an exact count and preserve the Rust iteration order in the
text. An absent optional member has multiplicity zero. A reference ID is used
as the SysML usage name it binds to. The caller supplies that usage in scope.
Payload-enum definitions are supported by `SysmlEnum`. Instance values of
payload enums and custom attribute datatypes require a separate mapping.

The [consent-policy example](examples/consent_policy.rs) deserializes JSON into
the `ufo_types::consent::Policy` type and validates it using the upstream
framework before emission. Rendering-only views preserve its fields, including
custom consent levels; publication dates are rendered as strings. Policy scope
and consent level are emitted as SysML `enum def`s with variant values rather
than free strings, so new upstream variants become compile errors. It emits the
definitions and values together in a single file. Note that consent coverage
rules (grace periods, opt-outs, effective dates) are NOT modelled in the SysML
output.

```sh
cargo run -p sysml-derive --example consent_policy -- --check
```

The command regenerates the model in memory, parses it and fails if the checked-in
file differs byte for byte. Use `--write` to update the file. The same comparison
runs with `cargo test -p sysml-derive --example consent_policy` and in GitHub
Actions.

The grammar gate uses `ufo_types::sysml::validate_sysml_v2`, backed by
[`sysml-v2-parser`](https://github.com/elan8/sysml-v2-parser), to check
the generated files for syntax. The pinned `ufo-types` revision supplies both
SysML validation and the serializable consent framework. Deserialization and
`Policy::validate` check the policy shape and framework invariants. Semantic checks such as reference resolution and constraint
evaluation belong to a SysML model repository or validator.

Run `cargo test --workspace`, `cargo clippy --workspace --all-targets`, and
`cargo fmt --check`. Multi-record mapping/resolution cases are committed JSON
fixtures; integration tests compile generic derives and parse their actual text.
