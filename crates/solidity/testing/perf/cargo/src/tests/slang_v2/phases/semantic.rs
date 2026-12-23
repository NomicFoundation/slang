//! The semantic phase: resolves the imports of the IR sources and runs the
//! semantic analysis over them, through [`phases::analyze`], the second phase
//! of `CompilationUnit::create()`.

use slang_solidity_v2::compilation::CompilationUnit;
use slang_solidity_v2::compilation::phases::{self, IrSources};
use slang_solidity_v2_common::diagnostics::DiagnosticSeverity;
use slang_solidity_v2_common::evm_targets::EvmTarget;

use crate::dataset::SolidityProject;
use crate::tests::slang_v2::common::{ProjectImportResolver, parse_evm_target};

pub struct Input {
    project: &'static SolidityProject,
    evm_target: EvmTarget,
    ir_sources: IrSources,
}

pub type Output = CompilationUnit;

pub fn setup(project: &str) -> Input {
    let parsing_input = super::parsing::setup(project);
    Input {
        project: parsing_input.project,
        evm_target: parse_evm_target(parsing_input.project),
        ir_sources: super::parsing::test(parsing_input),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let Input {
        project,
        evm_target,
        ir_sources,
    } = input;

    // Every import is resolved through this `ImportResolver`, inside the measurement. Users pass
    // their own, and theirs could have different costs, or affect later passes differently.
    // This one only looks the project's remappings and sources up in memory, by a linear scan per
    // import, its cost is part of the measurement too.
    phases::analyze(ir_sources, evm_target, ProjectImportResolver { project })
}

pub fn test(input: Input) -> Output {
    let unit = run(input);
    assert_ne!(
        unit.diagnostics().highest_severity(),
        Some(DiagnosticSeverity::Error),
        "compilation produced errors: {:#?}",
        unit.diagnostics()
    );

    unit
}

pub fn count_abis(output: &Output) -> usize {
    crate::tests::slang_v2::full_compilation::count_abis(output)
}

pub fn count_resolved_references(output: &Output) -> usize {
    crate::tests::slang_v2::full_compilation::count_resolved_references(output)
}
