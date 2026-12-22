//! Wall-clock benchmarks for the Slang v2 pipeline, driven by [`divan`].
//!
//! These complement the `slang_v2` suite, which measures the same pipeline with
//! `gungraun`/Valgrind.

use divan::counter::{BytesCount, ItemsCount};
use divan::{Bencher, black_box};
use solidity_testing_perf_cargo::dataset::SolidityProject;
use solidity_testing_perf_cargo::tests;

mod __dependencies_used_in_lib__ {
    use anyhow as _;
    use gungraun as _;
    use inflector as _;
    use infra_utils as _;
    use paste as _;
    use semver as _;
    use serde as _;
    use serde_json as _;
    use slang_solidity as _;
    use slang_solidity_v2 as _;
    use slang_solidity_v2_common as _;
    use slang_solidity_v2_cst as _;
    use slang_solidity_v2_ir as _;
    use slang_solidity_v2_parser as _;
    use solar_parse as _;
    use solidity_testing_utils as _;
    use streaming_iterator as _;
    use tree_sitter as _;
    use tree_sitter_solidity as _;
}

fn main() {
    divan::main();
}

// Single source for the project list used by every benchmark below.
// Only 0.8.x-compatible projects belong here.
// Edit this constant (and only this constant) to add or remove a project.
// __SLANG_INFRA_PROJECT_LIST__ (keep in sync)
const PROJECTS: [&str; 9] = [
    "uniswap",
    "multicall3",
    "create_x",
    "ui_pool_data_provider_v3",
    "cooldogs",
    "one_step_leverage_f",
    "pointer_libraries",
    "merkle_proof",
    "ens_registrar_controller",
];

/// Time budget per (benchmark, project) pair, in seconds.
const MAX_TIME_SECS: u64 = 10;

/// Builds a whole [`slang_solidity_v2::compilation::CompilationUnit`]: parsing,
/// IR building, and semantic analysis.
#[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS, sample_size = 1)]
fn full_compilation(bencher: Bencher<'_, '_>, project_name: &str) {
    let project = tests::slang_v2::full_compilation::setup(project_name);

    with_throughput_counters(bencher, project)
        .bench(|| black_box(tests::slang_v2::full_compilation::run(black_box(project))));
}

/// The five phases of the gungraun `slang_v2` suite, timed. Unlike there, they
/// run on the global pool, so [`parsing`](phases::parsing) shows the per-file
/// parallelism users get.
mod phases {
    use divan::{Bencher, black_box};

    use super::{MAX_TIME_SECS, PROJECTS, with_throughput_counters};
    use crate::tests;
    use crate::tests::slang_v2::phases::{
        parsing as parsing_phase, queries as queries_phase, semantic as semantic_phase,
        teardown as teardown_phase, version_inference as version_inference_phase,
    };

    /// Infers the language versions of every source.
    #[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS)]
    fn version_inference(bencher: Bencher<'_, '_>, project_name: &str) {
        let project = tests::setup::setup(project_name);
        let input = version_inference_phase::setup(project_name);

        with_throughput_counters(bencher, project)
            .bench(|| black_box(version_inference_phase::run(black_box(input))));
    }

    /// Parses every source and builds its IR, in parallel over the files.
    #[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS, sample_size = 1)]
    fn parsing(bencher: Bencher<'_, '_>, project_name: &str) {
        let input = parsing_phase::setup(project_name);

        with_throughput_counters(bencher, input.project)
            .bench(|| black_box(parsing_phase::run(black_box(input))));
    }

    /// Resolves the imports of the IR sources, and runs the semantic
    /// analysis over them.
    ///
    /// Each sample builds its own input, which is too large to keep many of.
    #[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS, sample_size = 1)]
    fn semantic(bencher: Bencher<'_, '_>, project_name: &str) {
        let project = tests::setup::setup(project_name);

        with_throughput_counters(bencher, project)
            .with_inputs(|| semantic_phase::setup(project_name))
            .bench_values(|input| black_box(semantic_phase::run(black_box(input))));
    }

    /// Everything a tool asks of the compilation unit. The unit comes back in the
    /// output, which divan drops outside the timing.
    ///
    /// Each sample builds its own input, which is too large to keep many of.
    #[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS, sample_size = 1)]
    fn queries(bencher: Bencher<'_, '_>, project_name: &str) {
        let project = tests::setup::setup(project_name);

        with_throughput_counters(bencher, project)
            .with_inputs(|| queries_phase::setup(project_name))
            .bench_values(|input| black_box(queries_phase::run(black_box(input))));
    }

    /// Drops the compilation unit, with everything it holds.
    ///
    /// Each sample builds its own input, which is too large to keep many of.
    #[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS, sample_size = 1)]
    fn teardown(bencher: Bencher<'_, '_>, project_name: &str) {
        let project = tests::setup::setup(project_name);

        with_throughput_counters(bencher, project)
            .with_inputs(|| teardown_phase::setup(project_name))
            .bench_values(|input| teardown_phase::run(black_box(input)));
    }
}

/// Visits every AST node of an already-built unit, without querying any of
/// them.
#[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS)]
fn ast_visitor(bencher: Bencher<'_, '_>, project_name: &str) {
    let tests::slang_v2::phases::queries::Input { project, unit } =
        tests::slang_v2::phases::queries::setup(project_name);

    with_throughput_counters(bencher, project).bench(|| {
        black_box(tests::slang_v2::phases::queries::ast_visitor::walk(
            black_box(&unit),
        ))
    });
}

/// Visits every AST node of an already-built unit, resolving each identifier
/// and typing each expression on the way.
#[divan::bench(args = PROJECTS, max_time = MAX_TIME_SECS)]
fn ast_analysis(bencher: Bencher<'_, '_>, project_name: &str) {
    let tests::slang_v2::phases::queries::Input { project, unit } =
        tests::slang_v2::phases::queries::setup(project_name);

    with_throughput_counters(bencher, project).bench(|| {
        black_box(tests::slang_v2::phases::queries::ast_analysis::walk(
            black_box(&unit),
        ))
    });
}

/// How the pipeline scales with the size of the thread pool it is given.
///
/// The benchmarks above take every core; these pin one project to pools of
/// increasing size, so a stage that fails to scale — or that starts costing more
/// than it saves — shows up instead of being averaged away.
mod thread_scaling {
    use divan::{Bencher, black_box};

    use super::{MAX_TIME_SECS, with_repeated_throughput_counters, with_throughput_counters};
    use crate::tests;

    /// One of the larger multi-file projects; a single-file one would have
    /// nothing to spread.
    // __SLANG_INFRA_PROJECT_LIST__ (keep in sync)
    const PROJECT: &str = "uniswap";

    /// `1` is the serial baseline the other rows should be read against.
    const THREAD_COUNTS: [usize; 5] = [1, 2, 4, 8, 16];

    /// Deliberately the same public entry point as the benchmark above, not a
    /// stand-in: one that re-implements the pipeline can drift from it silently,
    /// and then reports a speedup nobody gets.
    #[divan::bench(args = THREAD_COUNTS, max_time = MAX_TIME_SECS, sample_size = 1)]
    fn full_compilation(bencher: Bencher<'_, '_>, threads: usize) {
        let project = tests::slang_v2::full_compilation::setup(PROJECT);
        let pool = build_pool(threads);

        with_throughput_counters(bencher, project).bench(|| {
            pool.install(|| black_box(tests::slang_v2::full_compilation::run(black_box(project))))
        });
    }

    /// Every thread of the pool walks the whole AST of the same unit at once,
    /// the way a consumer that lowers each contract on its own thread reads it.
    #[divan::bench(args = THREAD_COUNTS, max_time = MAX_TIME_SECS)]
    fn ast_visitor(bencher: Bencher<'_, '_>, threads: usize) {
        let tests::slang_v2::phases::queries::Input { project, unit } =
            tests::slang_v2::phases::queries::setup(PROJECT);
        let pool = build_pool(threads);

        with_repeated_throughput_counters(bencher, project, threads).bench(|| {
            pool.broadcast(|_| {
                black_box(tests::slang_v2::phases::queries::ast_visitor::walk(
                    black_box(&unit),
                ))
            })
        });
    }

    /// Same as `ast_visitor` above, but every thread also resolves each
    /// identifier and types each expression it walks over.
    #[divan::bench(args = THREAD_COUNTS, max_time = MAX_TIME_SECS)]
    fn ast_analysis(bencher: Bencher<'_, '_>, threads: usize) {
        let tests::slang_v2::phases::queries::Input { project, unit } =
            tests::slang_v2::phases::queries::setup(PROJECT);
        let pool = build_pool(threads);

        with_repeated_throughput_counters(bencher, project, threads).bench(|| {
            pool.broadcast(|_| {
                black_box(tests::slang_v2::phases::queries::ast_analysis::walk(
                    black_box(&unit),
                ))
            })
        });
    }

    fn build_pool(threads: usize) -> rayon::ThreadPool {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("thread pool builds")
    }
}

/// Reports bytes and files processed per second, so that results remain
/// comparable across projects of very different sizes.
fn with_throughput_counters<'a, 'b>(
    bencher: Bencher<'a, 'b>,
    project: &SolidityProject,
) -> Bencher<'a, 'b> {
    with_repeated_throughput_counters(bencher, project, 1)
}

/// Same as `with_throughput_counters` above, for a benchmark that processes
/// the project `repetitions` times in each iteration.
fn with_repeated_throughput_counters<'a, 'b>(
    bencher: Bencher<'a, 'b>,
    project: &SolidityProject,
    repetitions: usize,
) -> Bencher<'a, 'b> {
    let total_bytes: usize = project.sources.values().map(String::len).sum();

    bencher
        .counter(BytesCount::new(total_bytes * repetitions))
        .counter(ItemsCount::new(project.sources.len() * repetitions))
}
