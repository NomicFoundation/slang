//! The queries phase: everything a tool built on top of Slang does around a
//! [`CompilationUnit`], through the public v2 API: inferring the language
//! versions of its sources before building it, then querying the unit once it
//! is built. It ends by dropping the unit, with everything it holds.

pub mod ast_analysis;
pub mod ast_visitor;
pub mod compute_abi;
pub mod compute_storage_layout;
pub mod contract_queries;
pub mod navigation;

use std::hint::black_box;

use slang_solidity_v2::compilation::CompilationUnit;
use slang_solidity_v2::diagnostics::DiagnosticExtensions;
use slang_solidity_v2::utils::{VersionConstraint, infer_language_versions};

use crate::dataset::SolidityProject;

pub struct Input {
    pub project: &'static SolidityProject,
    pub unit: CompilationUnit,
}

/// What the queries computed: every value is derived from the results of the API calls, so that
/// none of them can be optimized away, and the unit tests check them.
#[derive(Default)]
pub struct Output {
    pub(crate) supported_versions: usize,
    pub(crate) diagnostics: usize,
    pub(crate) diagnostic_message_bytes: usize,
    pub(crate) abis: usize,
    pub(crate) abi_json_bytes: usize,
    pub(crate) storage_layouts: usize,
    pub(crate) storage_layout_json_bytes: usize,
    pub(crate) identifiers: usize,
    pub(crate) resolved_identifiers: usize,
    pub(crate) typed_expressions: usize,
    pub(crate) contract_queries: usize,
    pub(crate) references: usize,
    pub(crate) file_dependencies: usize,
}

pub fn setup(project: &str) -> Input {
    Input {
        project: crate::tests::setup::setup(project),
        unit: super::semantic::test(super::semantic::setup(project)),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let mut summary = Output::default();
    let Input { project, unit } = input;

    // Find out which language versions the sources admit, to pick the one to build
    // the unit with.
    summary.supported_versions = infer_versions(project)
        .iter()
        .map(|constraint| constraint.supported_versions().count())
        .sum();

    // Read the diagnostics.
    for diagnostic in unit.diagnostics().iter() {
        black_box((
            diagnostic.severity(),
            diagnostic.code(),
            diagnostic.file_id(),
            diagnostic.text_range(),
        ));
        summary.diagnostics += 1;
        summary.diagnostic_message_bytes += diagnostic.message().len();
    }

    // Export the ABI of every contract, interface, and library as JSON.
    let abis = compute_abi::run(unit);
    summary.abis = abis.abi_json.len();
    summary.abi_json_bytes = abis.abi_json.iter().map(String::len).sum();
    let unit = abis.unit;

    // Export the storage and transient storage layouts of every contract as JSON.
    let layouts = compute_storage_layout::run(unit);
    let layouts_json = layouts
        .storage_layout_json
        .iter()
        .chain(&layouts.transient_storage_layout_json);
    for json in layouts_json {
        summary.storage_layouts += 1;
        summary.storage_layout_json_bytes += json.len();
    }
    let unit = layouts.unit;

    // Walk the AST of every file.
    let walk = ast_visitor::run(unit);
    summary.identifiers = walk.identifier_count;
    let unit = walk.unit;

    // Walk the AST of every file, resolving identifiers and typing expressions.
    let analysis = ast_analysis::run(unit);
    summary.resolved_identifiers = analysis.resolved_references_count;
    summary.typed_expressions = analysis.typed_expressions_count;
    let unit = analysis.unit;

    // Query the model of every contract.
    let queries = contract_queries::run(unit);
    summary.contract_queries = queries.answers_count;
    let unit = queries.unit;

    // Navigate the code.
    let navigation = navigation::run(unit);
    summary.references = navigation.references_count;
    summary.file_dependencies = navigation.file_dependencies_count;
    let unit = navigation.unit;

    // The user is done with the compilation unit, and everything it holds.
    drop(unit);

    summary
}

fn infer_versions(project: &SolidityProject) -> Vec<VersionConstraint> {
    project
        .sources
        .values()
        .map(String::as_str)
        .map(infer_language_versions)
        .collect()
}

pub fn test(input: Input) -> Output {
    run(input)
}

pub fn count_supported_versions(output: &Output) -> usize {
    output.supported_versions
}

pub fn count_diagnostics(output: &Output) -> usize {
    output.diagnostics
}

pub fn count_diagnostic_message_bytes(output: &Output) -> usize {
    output.diagnostic_message_bytes
}

pub fn count_abis(output: &Output) -> usize {
    output.abis
}

pub fn count_abi_json_bytes(output: &Output) -> usize {
    output.abi_json_bytes
}

pub fn count_storage_layouts(output: &Output) -> usize {
    output.storage_layouts
}

pub fn count_storage_layout_json_bytes(output: &Output) -> usize {
    output.storage_layout_json_bytes
}

pub fn count_identifiers(output: &Output) -> usize {
    output.identifiers
}

pub fn count_resolved_references(output: &Output) -> usize {
    output.resolved_identifiers
}

pub fn count_typed_expressions(output: &Output) -> usize {
    output.typed_expressions
}

pub fn count_contract_queries(output: &Output) -> usize {
    output.contract_queries
}

pub fn count_references(output: &Output) -> usize {
    output.references
}

pub fn count_file_dependencies(output: &Output) -> usize {
    output.file_dependencies
}
