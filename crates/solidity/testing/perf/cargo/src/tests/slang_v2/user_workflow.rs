//! Runs a whole user session through the public v2 API, from the sources to
//! every analysis a tool built on top of Slang would ask for.
//!
//! Most of its cost is building the
//! [`CompilationUnit`](slang_solidity_v2::compilation::CompilationUnit) (roughly three quarters
//! of it on the larger projects), so a regression in one of the cheaper queries has to be large
//! to move the total noticeably: the per-stage benchmarks, recorded on `main`, give that detail.

use std::hint::black_box;

use rayon::{ThreadPool, ThreadPoolBuilder};
use slang_solidity_v2::diagnostics::DiagnosticExtensions;

use crate::dataset::SolidityProject;

pub struct Input {
    project: &'static SolidityProject,
    pool: ThreadPool,
}

pub struct Output {
    /// Returned (rather than dropped in [`run`]) so that dropping it is not measured.
    _pool: ThreadPool,
    pub(crate) summary: Summary,
}

/// What the session computed: every value is derived from the results of the API calls, so that
/// none of them can be optimized away, and the unit tests check them.
#[derive(Default)]
pub struct Summary {
    pub(crate) supported_versions: usize,
    pub(crate) diagnostics: usize,
    pub(crate) diagnostic_message_bytes: usize,
    pub(crate) abis: usize,
    pub(crate) abi_json_bytes: usize,
    pub(crate) storage_layouts: usize,
    pub(crate) storage_layout_json_bytes: usize,
    pub(crate) resolved_identifiers: usize,
    pub(crate) typed_expressions: usize,
    pub(crate) contract_queries: usize,
    pub(crate) references: usize,
    pub(crate) file_dependencies: usize,
}

pub fn setup(project: &str) -> Input {
    Input {
        project: crate::tests::setup::setup(project),
        // A single-threaded pool that runs its work on the calling thread, without spawning any
        // other: under Valgrind, any extra thread makes the measurements depend on scheduling, and
        // glibc's allocator more expensive.
        pool: ThreadPoolBuilder::new()
            .num_threads(1)
            .use_current_thread()
            .build()
            .expect("`setup` runs at most once per thread"),
    }
}

// Kept out of line: if inlined into the gungraun wrapper, Callgrind mistakes returns into
// the wrapper for fresh entries, and toggles collection off mid-run.
#[inline(never)]
pub fn run(input: Input) -> Output {
    let Input { project, pool } = input;
    let summary = pool.install(|| session(project));
    Output {
        _pool: pool,
        summary,
    }
}

pub fn test(input: Input) -> Output {
    run(input)
}

fn session(project: &'static SolidityProject) -> Summary {
    let mut summary = Summary::default();

    // List the language versions each source admits.
    for constraint in super::infer_language_versions::run(project) {
        summary.supported_versions += constraint.supported_versions().count();
    }

    // Compile every source, failing on any error.
    let unit = super::full_compilation::run(project);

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
    let abis = super::compute_abi::run(unit);
    summary.abis = abis.abi_json.len();
    summary.abi_json_bytes = abis.abi_json.iter().map(String::len).sum();
    let unit = abis.unit;

    // Export the storage and transient storage layouts of every contract as JSON.
    let layouts = super::compute_storage_layout::run(unit);
    let layouts_json = layouts
        .storage_layout_json
        .iter()
        .chain(&layouts.transient_storage_layout_json);
    for json in layouts_json {
        summary.storage_layouts += 1;
        summary.storage_layout_json_bytes += json.len();
    }
    let unit = layouts.unit;

    // Walk the AST of every file, resolving identifiers and typing expressions.
    let analysis = super::ast_analysis::run(unit);
    summary.resolved_identifiers = analysis.resolved_references_count;
    summary.typed_expressions = analysis.typed_expressions_count;
    let unit = analysis.unit;

    // Query the model of every contract.
    let queries = super::contract_queries::run(unit);
    summary.contract_queries = queries.answers_count;
    let unit = queries.unit;

    // Navigate the code.
    let navigation = super::navigation::run(unit);
    summary.references = navigation.references_count;
    summary.file_dependencies = navigation.file_dependencies_count;
    let unit = navigation.unit;

    // The session ends by dropping the compilation unit, with everything it holds.
    drop(unit);

    summary
}

pub fn count_supported_versions(output: &Output) -> usize {
    output.summary.supported_versions
}

pub fn count_diagnostics(output: &Output) -> usize {
    output.summary.diagnostics
}

pub fn count_diagnostic_message_bytes(output: &Output) -> usize {
    output.summary.diagnostic_message_bytes
}

pub fn count_abis(output: &Output) -> usize {
    output.summary.abis
}

pub fn count_abi_json_bytes(output: &Output) -> usize {
    output.summary.abi_json_bytes
}

pub fn count_storage_layouts(output: &Output) -> usize {
    output.summary.storage_layouts
}

pub fn count_storage_layout_json_bytes(output: &Output) -> usize {
    output.summary.storage_layout_json_bytes
}

pub fn count_resolved_references(output: &Output) -> usize {
    output.summary.resolved_identifiers
}

pub fn count_typed_expressions(output: &Output) -> usize {
    output.summary.typed_expressions
}

pub fn count_contract_queries(output: &Output) -> usize {
    output.summary.contract_queries
}

pub fn count_references(output: &Output) -> usize {
    output.summary.references
}

pub fn count_file_dependencies(output: &Output) -> usize {
    output.summary.file_dependencies
}
