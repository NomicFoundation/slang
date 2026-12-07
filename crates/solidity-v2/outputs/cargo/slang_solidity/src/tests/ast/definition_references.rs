use super::fixtures;
use crate::ast::{ContractMember, Definition};
use crate::compilation::CompilationUnit;
use crate::tests::support;

#[test]
fn test_definition_references() {
    let unit = fixtures::Counter::build_compilation_unit();

    let ownable = unit
        .find_contract_by_name("Ownable")
        .next()
        .expect("can find Ownable contract");

    // find the `onlyOwner` modifier defined in the `Ownable` contract
    let only_owner = ownable
        .members()
        .iter()
        .find_map(|member| {
            let ContractMember::ModifierDefinition(modifier) = member else {
                return None;
            };
            (modifier.name().name() == "onlyOwner").then_some(modifier)
        })
        .expect("can find onlyOwner modifier");

    let references = only_owner.references();
    assert_eq!(references.len(), 3);
    assert!(references.iter().all(|reference| !reference.is_rejected()));
    assert!(references.iter().all(|reference| {
        reference
            .resolve_to_definition()
            .and_then(|definition| {
                if let Definition::Modifier(modifier) = definition {
                    Some(modifier)
                } else {
                    None
                }
            })
            .is_some_and(|modifier| modifier.name().name() == "onlyOwner")
    }));
}

/// Two references whose positions reject what they name, each reported.
const REJECTED_REFERENCES: &str = r#"
pragma solidity *;
struct S {
    uint256 a;
}
contract A {
    uint256 internal x;
}
contract B is S {
    function f() public view {
        A.x;
    }
}
"#;

fn compile_rejected_references() -> CompilationUnit {
    let unit = support::compile([("input.sol".into(), REJECTED_REFERENCES)]);
    assert_eq!(unit.diagnostics().iter().count(), 2);
    unit
}

/// The name of each reference to the definition `name`, and whether it is rejected.
fn references_by_name(unit: &CompilationUnit, name: &str) -> Vec<(String, bool)> {
    let definition = unit
        .all_definitions()
        .find(|definition| definition.identifier().name() == name)
        .expect("definition is found");
    definition
        .references()
        .iter()
        .map(|reference| (reference.name().to_owned(), reference.is_rejected()))
        .collect()
}

#[test]
fn test_definition_references_include_wrong_kind_reference() {
    let unit = compile_rejected_references();

    // `S` is a struct, which cannot be a base, but its use there still counts.
    assert_eq!(references_by_name(&unit, "S"), [("S".to_owned(), true)]);
}

#[test]
fn test_definition_references_include_unreachable_member() {
    let unit = compile_rejected_references();

    // `x` is internal, so `A.x` cannot reach it from `B`, but the use still counts.
    assert_eq!(references_by_name(&unit, "x"), [("x".to_owned(), true)]);
}

#[test]
fn test_rejected_reference_resolves_through_import_alias() {
    let unit = support::compile([
        (
            "main.sol".into(),
            r#"
pragma solidity *;
import {S as T} from "lib.sol";
contract C is T {}
"#,
        ),
        (
            "lib.sol".into(),
            r#"
pragma solidity *;
struct S {
    uint256 a;
}
"#,
        ),
    ]);
    assert_eq!(unit.diagnostics().iter().count(), 1);

    // The base `T` names the alias, and through it the struct.
    let alias = unit
        .all_definitions()
        .find(|definition| matches!(definition, Definition::ImportedSymbol(_)))
        .expect("alias is found");
    let references = alias.references();
    let [reference] = references.as_slice() else {
        panic!("the alias has one reference");
    };
    assert_eq!(reference.name(), "T");
    assert!(reference.is_rejected());
    assert!(matches!(
        reference.resolve_to_immediate_definition(),
        Some(Definition::ImportedSymbol(_))
    ));
    assert!(matches!(
        reference.resolve_to_definition(),
        Some(Definition::Struct(struct_definition)) if struct_definition.name().name() == "S"
    ));
}
