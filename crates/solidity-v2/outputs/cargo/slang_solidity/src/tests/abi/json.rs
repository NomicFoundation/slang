//! The JSON-ABI serialization, pinned as compact strings, so key order and `internalType` spelling
//! are covered along with the entries themselves.

use crate::abi::ContractAbi;
use crate::define_fixture;
use crate::tests::fixtures;

fn json(abi: &ContractAbi<'_>) -> String {
    serde_json::to_string(abi).expect("the ABI serializes")
}

#[test]
fn tuples_and_getters_serialize() {
    let unit = super::AbiWithTuples::build_compilation_unit();
    let abi = unit
        .find_contract_by_name("Test")
        .next()
        .expect("contract Test exists")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"components":[{"internalType":"uint256","name":"a","type":"uint256"},{"internalType":"uint256[]","name":"b","type":"uint256[]"},{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"internalType":"struct Test.T[]","name":"c","type":"tuple[]"}],"internalType":"struct Test.S","name":"","type":"tuple"},{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"internalType":"struct Test.T","name":"","type":"tuple"},{"internalType":"uint256","name":"x","type":"uint256"}],"name":"f","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[],"name":"g","outputs":[{"components":[{"internalType":"uint256","name":"a","type":"uint256"},{"internalType":"uint256[]","name":"b","type":"uint256[]"},{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"internalType":"struct Test.T[]","name":"c","type":"tuple[]"}],"internalType":"struct Test.S","name":"s","type":"tuple"},{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"internalType":"struct Test.T","name":"t","type":"tuple"},{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"pure","type":"function"},{"inputs":[],"name":"t","outputs":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[],"name":"t_components","outputs":[{"internalType":"uint256","name":"","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[],"name":"t_struct","outputs":[{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"uint256","name":"y","type":"uint256"}],"internalType":"struct Test.T","name":"","type":"tuple"}],"stateMutability":"view","type":"function"}]"#
    );
}

#[test]
fn library_serializes() {
    let unit = super::LibraryAbi::build_compilation_unit();
    let abi = fixtures::find_library(&unit, "L")
        .compute_abi()
        .expect("the ABI is computable");

    // `f` and `g` write state and `i` is internal: none of them is in the ABI.
    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"uint256","name":"x","type":"uint256"}],"name":"h","outputs":[{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"L.U","name":"u","type":"uint64"}],"name":"j","outputs":[],"stateMutability":"pure","type":"function"}]"#
    );
}

define_fixture!(
    InternalTypeSpellings,
    file: "main.sol", r#"
pragma solidity >=0.8.0;
interface IFoo { function f() external; }
type Wad is uint256;
enum E { A }
contract U {
    enum E { A, B }
    struct S { uint256 x; E e; }
    S public s;
    mapping(address => S) public m;
    function g(address payable p, IFoo i, E e, Wad w, S[] calldata arr) external pure returns (uint8) {}
}
contract F {
    function a(function(uint256) external cb) external pure {}
    function b(function(uint256) external view returns (bool) cb) external pure {}
    function c(function() external payable cb, E e, uint256[3] memory xs, string calldata s, bytes calldata bs) external pure {}
}
"#,
);

#[test]
fn internal_types_serialize() {
    let unit = InternalTypeSpellings::build_compilation_unit();

    // Kind prefixes, `address payable`, a user-defined value type by name, and a getter over a
    // struct flattened to its members and named after them.
    let user_defined = unit
        .find_contract_by_name("U")
        .next()
        .expect("contract U exists")
        .compute_abi()
        .expect("the ABI is computable");
    assert_eq!(
        json(&user_defined),
        r#"[{"inputs":[{"internalType":"address payable","name":"p","type":"address"},{"internalType":"contract IFoo","name":"i","type":"address"},{"internalType":"enum U.E","name":"e","type":"uint8"},{"internalType":"Wad","name":"w","type":"uint256"},{"components":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"enum U.E","name":"e","type":"uint8"}],"internalType":"struct U.S[]","name":"arr","type":"tuple[]"}],"name":"g","outputs":[{"internalType":"uint8","name":"","type":"uint8"}],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"address","name":"","type":"address"}],"name":"m","outputs":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"enum U.E","name":"e","type":"uint8"}],"stateMutability":"view","type":"function"},{"inputs":[],"name":"s","outputs":[{"internalType":"uint256","name":"x","type":"uint256"},{"internalType":"enum U.E","name":"e","type":"uint8"}],"stateMutability":"view","type":"function"}]"#
    );

    // Function types spell their parameters, mutability, visibility and returns; `nonpayable`
    // is implied.
    let function_types = unit
        .find_contract_by_name("F")
        .next()
        .expect("contract F exists")
        .compute_abi()
        .expect("the ABI is computable");
    assert_eq!(
        json(&function_types),
        r#"[{"inputs":[{"internalType":"function (uint256) external","name":"cb","type":"function"}],"name":"a","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"function (uint256) view external returns (bool)","name":"cb","type":"function"}],"name":"b","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"function () payable external","name":"cb","type":"function"},{"internalType":"enum E","name":"e","type":"uint8"},{"internalType":"uint256[3]","name":"xs","type":"uint256[3]"},{"internalType":"string","name":"s","type":"string"},{"internalType":"bytes","name":"bs","type":"bytes"}],"name":"c","outputs":[],"stateMutability":"pure","type":"function"}]"#
    );
}

define_fixture!(
    Overloads,
    file: "main.sol", r#"
pragma solidity >=0.8.0;
contract Overloaded {
    function safeTransferFrom(address from, address to, uint256 tokenId, bytes calldata data) external {}
    function safeTransferFrom(address from, address to, uint256 tokenId) external {}
    function transferFromAndCall(address from, address to, uint256 value) external returns (bool) {}
    function transferFromAndCall(address from, address to, uint256 value, bytes calldata data) external returns (bool) {}
}
"#,
);

/// Overloads are listed in ascending selector order, not declaration order: the three-parameter
/// `safeTransferFrom` (`0x42842e0e`) precedes the four-parameter one (`0xb88d4fde`), while the
/// four-parameter `transferFromAndCall` (`0xc1d34b89`) precedes the three-parameter one
/// (`0xd8fbe994`).
#[test]
fn overloads_follow_selector_order() {
    let unit = Overloads::build_compilation_unit();
    let abi = unit
        .find_contract_by_name("Overloaded")
        .next()
        .expect("contract Overloaded exists")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"address","name":"from","type":"address"},{"internalType":"address","name":"to","type":"address"},{"internalType":"uint256","name":"tokenId","type":"uint256"}],"name":"safeTransferFrom","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[{"internalType":"address","name":"from","type":"address"},{"internalType":"address","name":"to","type":"address"},{"internalType":"uint256","name":"tokenId","type":"uint256"},{"internalType":"bytes","name":"data","type":"bytes"}],"name":"safeTransferFrom","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[{"internalType":"address","name":"from","type":"address"},{"internalType":"address","name":"to","type":"address"},{"internalType":"uint256","name":"value","type":"uint256"},{"internalType":"bytes","name":"data","type":"bytes"}],"name":"transferFromAndCall","outputs":[{"internalType":"bool","name":"","type":"bool"}],"stateMutability":"nonpayable","type":"function"},{"inputs":[{"internalType":"address","name":"from","type":"address"},{"internalType":"address","name":"to","type":"address"},{"internalType":"uint256","name":"value","type":"uint256"}],"name":"transferFromAndCall","outputs":[{"internalType":"bool","name":"","type":"bool"}],"stateMutability":"nonpayable","type":"function"}]"#
    );
}

define_fixture!(
    GetterOverload,
    file: "main.sol", r#"
pragma solidity >=0.8.0;
contract Base { function balanceOf(address owner) public view virtual returns (uint256) {} }
contract Token is Base { mapping(address => mapping(address => uint256)) public balanceOf; }
"#,
);

/// A getter overloads an inherited function of the same name: `balanceOf(address)`
/// (`0x70a08231`) precedes the getter's `balanceOf(address,address)` (`0xf7888aec`).
#[test]
fn getters_are_ordered_among_overloads() {
    let unit = GetterOverload::build_compilation_unit();
    let abi = unit
        .find_contract_by_name("Token")
        .next()
        .expect("contract Token exists")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"address","name":"owner","type":"address"}],"name":"balanceOf","outputs":[{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"address","name":"","type":"address"},{"internalType":"address","name":"","type":"address"}],"name":"balanceOf","outputs":[{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"view","type":"function"}]"#
    );
}

/// A getter's inputs carry the mapping key names, an array index stays unnamed, and its output
/// carries the innermost value name unless struct members name the outputs.
#[test]
fn getters_carry_mapping_names() {
    let unit = super::NamedMappings::build_compilation_unit();
    let abi = unit
        .find_contract_by_name("Named")
        .next()
        .expect("contract Named exists")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"address","name":"funder","type":"address"}],"name":"addressToAmountFunded","outputs":[{"internalType":"uint256","name":"amountFunded","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"name":"arrays","outputs":[{"internalType":"uint256","name":"values","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"name":"arrays2","outputs":[{"internalType":"uint256","name":"values","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"}],"name":"bytesValue","outputs":[{"internalType":"bytes","name":"blob","type":"bytes"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"address","name":"owner","type":"address"},{"internalType":"uint256","name":"id","type":"uint256"}],"name":"nested","outputs":[{"internalType":"bool","name":"ok","type":"bool"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"","type":"uint256"},{"internalType":"uint256","name":"key","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"name":"outerArray","outputs":[{"internalType":"uint256","name":"values","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"","type":"uint256"}],"name":"plain","outputs":[{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"name":"structArrays","outputs":[{"internalType":"uint256","name":"x","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"}],"name":"structs","outputs":[{"internalType":"uint256","name":"x","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"key","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"},{"internalType":"uint256","name":"","type":"uint256"}],"name":"throughArray","outputs":[{"internalType":"uint256","name":"inner","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"","type":"uint256"}],"name":"unnamedKey","outputs":[{"internalType":"uint256","name":"value","type":"uint256"}],"stateMutability":"view","type":"function"}]"#
    );
}

define_fixture!(
    LibraryOverloads,
    file: "main.sol", r#"
pragma solidity >=0.8.0;
library L {
    enum E { A }
    function f2(E e) external pure {}
    function f2(E e, uint256 x) external pure {}
}
"#,
);

/// A library's overloads follow its library selectors: `f2(L.E)` (`0x50e32ca7`) precedes
/// `f2(L.E,uint256)` (`0xc02d3b40`), though the canonical `f2(uint8)` (`0xc6e24941`) would follow
/// `f2(uint8,uint256)` (`0xc3671c83`).
#[test]
fn library_overloads_follow_library_selector_order() {
    let unit = LibraryOverloads::build_compilation_unit();
    let abi = fixtures::find_library(&unit, "L")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"enum L.E","name":"e","type":"L.E"}],"name":"f2","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"enum L.E","name":"e","type":"L.E"},{"internalType":"uint256","name":"x","type":"uint256"}],"name":"f2","outputs":[],"stateMutability":"pure","type":"function"}]"#
    );
}

define_fixture!(
    LibraryTypeSpellings,
    file: "main.sol", r#"
pragma solidity >=0.8.0;
interface I { function f() external; }
contract C {}
type W is uint64;
enum G { A }
library L {
    enum E { A }
    struct S { E e; C c; uint256 x; }
    function a(C c, I i, E[] memory es, E[2] memory ef, G g, W w) external pure returns (E) {}
    function b(S memory s, S[] memory ss) external pure returns (S memory) {}
    function d(function(uint256) external returns (E) cb) external pure {}
    function e(S[2] memory sf) external pure {}
    error Err(E e, C c);
    event Ev(E indexed e, S s);
}
"#,
);

/// A library's functions spell enums, contracts and interfaces by name, through arrays and struct
/// members, and a fixed-size struct array is `tuple[N]`; its errors and events keep the canonical
/// `uint8` and `address`.
#[test]
fn library_functions_spell_types_by_name() {
    let unit = LibraryTypeSpellings::build_compilation_unit();
    let abi = fixtures::find_library(&unit, "L")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"enum L.E","name":"e","type":"uint8"},{"internalType":"contract C","name":"c","type":"address"}],"name":"Err","type":"error"},{"anonymous":false,"inputs":[{"indexed":true,"internalType":"enum L.E","name":"e","type":"uint8"},{"components":[{"internalType":"enum L.E","name":"e","type":"uint8"},{"internalType":"contract C","name":"c","type":"address"},{"internalType":"uint256","name":"x","type":"uint256"}],"indexed":false,"internalType":"struct L.S","name":"s","type":"tuple"}],"name":"Ev","type":"event"},{"inputs":[{"internalType":"contract C","name":"c","type":"C"},{"internalType":"contract I","name":"i","type":"I"},{"internalType":"enum L.E[]","name":"es","type":"L.E[]"},{"internalType":"enum L.E[2]","name":"ef","type":"L.E[2]"},{"internalType":"enum G","name":"g","type":"G"},{"internalType":"W","name":"w","type":"uint64"}],"name":"a","outputs":[{"internalType":"enum L.E","name":"","type":"L.E"}],"stateMutability":"pure","type":"function"},{"inputs":[{"components":[{"internalType":"enum L.E","name":"e","type":"L.E"},{"internalType":"contract C","name":"c","type":"C"},{"internalType":"uint256","name":"x","type":"uint256"}],"internalType":"struct L.S","name":"s","type":"tuple"},{"components":[{"internalType":"enum L.E","name":"e","type":"L.E"},{"internalType":"contract C","name":"c","type":"C"},{"internalType":"uint256","name":"x","type":"uint256"}],"internalType":"struct L.S[]","name":"ss","type":"tuple[]"}],"name":"b","outputs":[{"components":[{"internalType":"enum L.E","name":"e","type":"L.E"},{"internalType":"contract C","name":"c","type":"C"},{"internalType":"uint256","name":"x","type":"uint256"}],"internalType":"struct L.S","name":"","type":"tuple"}],"stateMutability":"pure","type":"function"},{"inputs":[{"internalType":"function (uint256) external returns (enum L.E)","name":"cb","type":"function"}],"name":"d","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[{"components":[{"internalType":"enum L.E","name":"e","type":"L.E"},{"internalType":"contract C","name":"c","type":"C"},{"internalType":"uint256","name":"x","type":"uint256"}],"internalType":"struct L.S[2]","name":"sf","type":"tuple[2]"}],"name":"e","outputs":[],"stateMutability":"pure","type":"function"}]"#
    );
}

#[test]
fn derived_interface_serializes() {
    let unit = super::InterfaceHierarchy::build_compilation_unit();
    let abi = fixtures::find_interface(&unit, "IDerived")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[{"internalType":"address","name":"who","type":"address"}],"name":"Denied","type":"error"},{"anonymous":false,"inputs":[{"indexed":true,"internalType":"uint256","name":"amount","type":"uint256"}],"name":"Moved","type":"event"},{"anonymous":false,"inputs":[],"name":"Paused","type":"event"},{"stateMutability":"nonpayable","type":"fallback"},{"inputs":[],"name":"balance","outputs":[{"internalType":"uint256","name":"","type":"uint256"}],"stateMutability":"view","type":"function"},{"inputs":[{"internalType":"uint256","name":"amount","type":"uint256"}],"name":"move","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[],"name":"pause","outputs":[],"stateMutability":"nonpayable","type":"function"},{"stateMutability":"payable","type":"receive"}]"#
    );
}

#[test]
fn reached_errors_and_events_serialize() {
    let unit = super::ReachedErrorsAndEvents::build_compilation_unit();
    let abi = unit
        .find_contract_by_name("C")
        .next()
        .expect("contract C exists")
        .compute_abi()
        .expect("the ABI is computable");

    assert_eq!(
        json(&abi),
        r#"[{"inputs":[],"stateMutability":"nonpayable","type":"constructor"},{"inputs":[],"name":"InConstructor","type":"error"},{"inputs":[],"name":"InInternalLib","type":"error"},{"inputs":[],"name":"InModifier","type":"error"},{"inputs":[],"name":"Qualified","type":"error"},{"inputs":[],"name":"ViaPointer","type":"error"},{"inputs":[],"name":"ViaRequire","type":"error"},{"anonymous":false,"inputs":[],"name":"EvFree","type":"event"},{"anonymous":false,"inputs":[],"name":"QEv","type":"event"},{"inputs":[],"name":"a","outputs":[{"internalType":"bytes4","name":"","type":"bytes4"}],"stateMutability":"payable","type":"function"},{"inputs":[{"internalType":"bool","name":"c","type":"bool"}],"name":"b","outputs":[],"stateMutability":"pure","type":"function"},{"inputs":[],"name":"e","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[],"name":"f","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[],"name":"g","outputs":[],"stateMutability":"nonpayable","type":"function"},{"inputs":[],"name":"h","outputs":[],"stateMutability":"nonpayable","type":"function"}]"#
    );
}
