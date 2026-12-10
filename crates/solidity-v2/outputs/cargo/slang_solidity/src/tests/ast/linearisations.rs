use super::fixtures;
use crate::ast::ContractBase;
use crate::define_fixture;

define_fixture!(
    Overrides,
    file: "main.sol", r#"
// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.8.29;

contract Base
{
    function in_base() internal pure {}
    function override_me() virtual external view {}
}

contract Middle is Base {
    function in_middle() external pure {}
    function override_me() virtual override public view {}
}

contract Inherited is Middle
{
    function override_me() override public pure {}
}
"#,
);

#[test]
fn test_contract_compute_linearised_bases() {
    let unit = fixtures::Counter::build_compilation_unit();

    let counter = unit
        .find_contract_by_name("Counter")
        .next()
        .expect("can find Counter contract");
    let bases = counter.linearised_bases();
    assert_eq!(bases.len(), 3);

    let ContractBase::Contract(counter) = &bases[0] else {
        panic!("Base is not a contract");
    };
    assert_eq!(counter.name().name(), "Counter");
    let ContractBase::Contract(activatable) = &bases[1] else {
        panic!("Base is not a contract");
    };
    assert_eq!(activatable.name().name(), "Activatable");
    let ContractBase::Contract(ownable) = &bases[2] else {
        panic!("Base is not a contract");
    };
    assert_eq!(ownable.name().name(), "Ownable");
}

define_fixture!(
    InterfaceDiamond,
    file: "main.sol", r#"
// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.8.29;

interface A {}
interface B is A {}
interface C is A {}
interface D is B, C {}
"#,
);

#[test]
fn test_interface_compute_linearised_bases() {
    let unit = InterfaceDiamond::build_compilation_unit();

    let linearised_names = |name: &str| -> Vec<String> {
        fixtures::find_interface(&unit, name)
            .linearised_bases()
            .iter()
            .map(|base| {
                let ContractBase::Interface(interface) = base else {
                    panic!("Base is not an interface");
                };
                interface.name().name().to_owned()
            })
            .collect()
    };
    assert_eq!(linearised_names("D"), ["D", "C", "B", "A"]);
    assert_eq!(linearised_names("B"), ["B", "A"]);
    assert_eq!(linearised_names("A"), ["A"]);
}

#[test]
fn test_interface_inheriting_a_contract_keeps_the_contract_base() {
    let unit = crate::tests::support::compile([(
        "main.sol".into(),
        "pragma solidity >=0.8.0;\ncontract C { function c() external {} }\ninterface I is C { function i() external; }\n",
    )]);

    let bases = fixtures::find_interface(&unit, "I").linearised_bases();
    assert_eq!(bases.len(), 2);

    let ContractBase::Interface(interface) = &bases[0] else {
        panic!("Base is not an interface");
    };
    assert_eq!(interface.name().name(), "I");
    let ContractBase::Contract(contract) = &bases[1] else {
        panic!("Base is not a contract");
    };
    assert_eq!(contract.name().name(), "C");
}

#[test]
fn test_contract_compute_linearised_state_variables() {
    let unit = fixtures::Counter::build_compilation_unit();

    let counter = unit
        .find_contract_by_name("Counter")
        .next()
        .expect("can find Counter contract");

    let state_variables = counter.linearised_state_variables();
    assert_eq!(state_variables.len(), 4);

    assert_eq!(state_variables[0].name().name(), "_owner");
    assert_eq!(state_variables[1].name().name(), "_state");
    assert_eq!(state_variables[2].name().name(), "count");
    assert_eq!(state_variables[3].name().name(), "_clickers");
}

#[test]
fn test_contract_compute_linearised_functions() {
    let unit = fixtures::Counter::build_compilation_unit();

    let counter = unit
        .find_contract_by_name("Counter")
        .next()
        .expect("can find Counter contract");

    let functions = counter.linearised_functions();
    assert_eq!(functions.len(), 5);

    assert!(
        functions[0]
            .name()
            .is_some_and(|name| name.name() == "click")
    );
    assert!(
        functions[1]
            .name()
            .is_some_and(|name| name.name() == "disable")
    );
    assert!(
        functions[2]
            .name()
            .is_some_and(|name| name.name() == "enable")
    );
    assert!(
        functions[3]
            .name()
            .is_some_and(|name| name.name() == "increment")
    );
    assert!(
        functions[4]
            .name()
            .is_some_and(|name| name.name() == "isEnabled")
    );
}

#[test]
fn test_contract_compute_linearised_functions_with_overrides() {
    let unit = Overrides::build_compilation_unit();

    let inherited = unit
        .find_contract_by_name("Inherited")
        .next()
        .expect("can find contract");
    let functions = inherited.linearised_functions();
    assert_eq!(functions.len(), 3);
    assert!(
        functions[0]
            .name()
            .is_some_and(|name| name.name() == "in_base")
    );
    assert!(
        functions[1]
            .name()
            .is_some_and(|name| name.name() == "in_middle")
    );
    assert!(
        functions[2]
            .name()
            .is_some_and(|name| name.name() == "override_me")
    );
}

define_fixture!(
    FallbackOverride,
    file: "main.sol", r#"
// SPDX-License-Identifier: UNLICENSED
pragma solidity >=0.8.29;

contract Base {
    fallback(bytes calldata input) external virtual returns (bytes memory) { return input; }
}

contract Derived is Base {
    fallback() external override {}
}
"#,
);

#[test]
fn test_linearised_functions_keep_one_fallback_whatever_its_signature() {
    let unit = FallbackOverride::build_compilation_unit();

    let derived = unit
        .find_contract_by_name("Derived")
        .next()
        .expect("can find contract");
    let functions = derived.linearised_functions();
    assert_eq!(functions.len(), 1);
    assert_eq!(
        functions[0].node_id(),
        derived.functions()[0].node_id(),
        "the derived fallback overrides the base's despite their signatures"
    );
}

#[test]
fn test_resolve_virtual_of_a_virtual_fallback_is_its_override() {
    let unit = FallbackOverride::build_compilation_unit();

    let base = unit
        .find_contract_by_name("Base")
        .next()
        .expect("can find contract");
    let derived = unit
        .find_contract_by_name("Derived")
        .next()
        .expect("can find contract");
    assert_eq!(
        derived
            .resolve_virtual(&base.functions()[0])
            .unwrap()
            .node_id(),
        derived.functions()[0].node_id(),
        "the derived fallback is what runs in code compiled into Derived"
    );
}
