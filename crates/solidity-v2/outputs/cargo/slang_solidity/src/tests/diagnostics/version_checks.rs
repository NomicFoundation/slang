//! Tests for the diagnostics keyed on the language version and the EVM
//! target: the built-in deprecation warnings and the transient reference
//! type error.

use slang_solidity_v2_common::evm_targets::EvmTarget;

use crate::compilation::{CompilationUnit, Configuration};
use crate::diagnostics::{DiagnosticExtensions, DiagnosticSeverity};
use crate::tests::support::TestImportResolver;
use crate::utils::LanguageVersion;

fn compile(
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    contents: &'static str,
) -> CompilationUnit {
    CompilationUnit::create(Configuration {
        language_version,
        evm_target,
        sources: [("main.sol".into(), contents)],
        resolver: TestImportResolver,
    })
}

/// The codes of every diagnostic of `unit`, with its severity.
fn codes(unit: &CompilationUnit) -> Vec<(DiagnosticSeverity, &'static str)> {
    unit.diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.severity(), diagnostic.code()))
        .collect()
}

const SELFDESTRUCT: &str = r"
    pragma solidity *;
    contract C {
        function f(address payable a) public { selfdestruct(a); }
    }
";

#[test]
fn selfdestruct_warns_from_0_8_18() {
    let unit = compile(LanguageVersion::V0_8_18, EvmTarget::Paris, SELFDESTRUCT);
    assert_eq!(
        vec![(
            DiagnosticSeverity::Warning,
            "semantic/deprecated-selfdestruct"
        )],
        codes(&unit)
    );
    // The pre-0.8.24 wording does not mention the EIP-6780 behavior change.
    assert!(
        !unit
            .diagnostics()
            .iter()
            .next()
            .unwrap()
            .message()
            .contains("EIP-6780"),
        "expected the pre-Cancun wording"
    );
}

#[test]
fn selfdestruct_wording_explains_eip6780_from_0_8_24() {
    let unit = compile(LanguageVersion::V0_8_24, EvmTarget::Shanghai, SELFDESTRUCT);
    assert_eq!(
        vec![(
            DiagnosticSeverity::Warning,
            "semantic/deprecated-selfdestruct"
        )],
        codes(&unit)
    );
    assert!(
        unit.diagnostics()
            .iter()
            .next()
            .unwrap()
            .message()
            .contains("EIP-6780"),
        "expected the EIP-6780 wording"
    );
}

#[test]
fn selfdestruct_is_silent_before_0_8_18() {
    let unit = compile(LanguageVersion::V0_8_17, EvmTarget::London, SELFDESTRUCT);
    assert_eq!(Vec::<(DiagnosticSeverity, &str)>::new(), codes(&unit));
}

const DIFFICULTY: &str = r"
    pragma solidity *;
    contract C {
        function f() public view returns (uint256) { return block.difficulty; }
    }
";

#[test]
fn difficulty_warns_on_paris_from_0_8_18() {
    let unit = compile(LanguageVersion::V0_8_18, EvmTarget::Paris, DIFFICULTY);
    assert_eq!(
        vec![(
            DiagnosticSeverity::Warning,
            "semantic/difficulty-deprecated-by-prevrandao"
        )],
        codes(&unit)
    );
}

#[test]
fn difficulty_is_silent_below_paris() {
    let unit = compile(LanguageVersion::V0_8_18, EvmTarget::London, DIFFICULTY);
    assert_eq!(Vec::<(DiagnosticSeverity, &str)>::new(), codes(&unit));
}

#[test]
fn difficulty_is_silent_before_0_8_18() {
    let unit = compile(LanguageVersion::V0_8_17, EvmTarget::Paris, DIFFICULTY);
    assert_eq!(Vec::<(DiagnosticSeverity, &str)>::new(), codes(&unit));
}

const PREVRANDAO: &str = r"
    pragma solidity *;
    contract C {
        function f() public view returns (uint256) { return block.prevrandao; }
    }
";

#[test]
fn prevrandao_warns_below_paris() {
    let unit = compile(LanguageVersion::V0_8_18, EvmTarget::London, PREVRANDAO);
    assert_eq!(
        vec![(
            DiagnosticSeverity::Warning,
            "semantic/prevrandao-not-supported"
        )],
        codes(&unit)
    );
}

#[test]
fn unavailable_prevrandao_gets_no_extra_warning() {
    // Below 0.8.18 the member does not exist: the availability error is the
    // whole story, without the pre-Paris behavior warning on top.
    let unit = compile(LanguageVersion::V0_8_17, EvmTarget::London, PREVRANDAO);
    assert_eq!(
        vec![(
            DiagnosticSeverity::Error,
            "resolution/incompatible-built-in-version"
        )],
        codes(&unit)
    );
}

#[test]
fn prevrandao_is_silent_on_paris() {
    let unit = compile(LanguageVersion::V0_8_18, EvmTarget::Paris, PREVRANDAO);
    assert_eq!(Vec::<(DiagnosticSeverity, &str)>::new(), codes(&unit));
}

#[test]
fn transient_reference_type_is_rejected() {
    let unit = compile(
        LanguageVersion::LATEST,
        EvmTarget::LATEST,
        r"
        pragma solidity *;
        contract C { uint256[] transient ts; }
        ",
    );
    assert_eq!(
        vec![(
            DiagnosticSeverity::Error,
            "type-system/transient-reference-type"
        )],
        codes(&unit)
    );
}

#[test]
fn transient_value_type_is_accepted() {
    let unit = compile(
        LanguageVersion::LATEST,
        EvmTarget::LATEST,
        r"
        pragma solidity *;
        contract C { uint256 transient t; }
        ",
    );
    assert_eq!(Vec::<(DiagnosticSeverity, &str)>::new(), codes(&unit));
}
