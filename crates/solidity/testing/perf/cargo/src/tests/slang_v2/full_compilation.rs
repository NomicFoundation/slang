//! Builds a complete [`CompilationUnit`] through the public v2 API, the way
//! consumers do: parsing, IR building, and semantic analysis, all behind
//! `CompilationUnit::create()`.

use slang_solidity_v2::compilation::{CompilationUnit, Configuration};
use slang_solidity_v2_common::diagnostics::DiagnosticSeverity;

use crate::dataset::SolidityProject;
use crate::tests::slang_v2::common::{
    ProjectImportResolver, parse_evm_target, parse_version, sources,
};

pub type Input = &'static SolidityProject;
pub type Output = CompilationUnit;

pub fn setup(project: &str) -> Input {
    crate::tests::setup::setup(project)
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(project: Input) -> Output {
    let unit = CompilationUnit::create(Configuration {
        language_version: parse_version(project),
        evm_target: parse_evm_target(project),
        sources: sources(project),
        resolver: ProjectImportResolver { project },
    });

    // Only errors mean the pipeline went wrong. These are real-world sources,
    // and some of them earn a warning: `ens_registrar_controller` holds a file
    // with no `pragma solidity`, for one.
    assert_ne!(
        unit.diagnostics().highest_severity(),
        Some(DiagnosticSeverity::Error),
        "compilation produced errors: {:#?}",
        unit.diagnostics()
    );

    unit
}

pub fn test(project: Input) -> Output {
    run(project)
}

/// Counts the ABIs computed for the unit's contracts, interfaces, and libraries.
pub fn count_abis(output: &Output) -> usize {
    output.compute_abi().len()
}

/// Counts the references the binder resolved across every file of the unit.
pub fn count_resolved_references(output: &Output) -> usize {
    output.all_references().count()
}
