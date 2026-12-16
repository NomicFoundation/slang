#![allow(clippy::exit)]

use std::hint::black_box;

use gungraun::{library_benchmark, library_benchmark_group, main};
use solidity_testing_perf_cargo::config::benchmark_config_with_num_callers;
use solidity_testing_perf_cargo::tests;
use tests::slang_v2::phases::OnCurrentThread;

mod __dependencies_used_in_lib__ {
    use anyhow as _;
    use divan as _;
    use inflector as _;
    use infra_utils as _;
    use paste as _;
    use rayon as _;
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

/*
 * WARNING:
 * The reported `gungraun` benchmark ID is constructed from
 * `{file_name}::{group_name}::{function_name} <project>:(<arguments>)`.
 * Changing any of the above would change the resulting benchmark ID, and
 * disconnect it from previous results.
 *
 * __SLANG_V2_INFRA_BENCHMARKS_LIST__ (keep in sync)
 */

// Single source for the project list used by every phase benchmark below.
// Only 0.8.x-compatible projects belong here.
// Edit this macro (and only this macro) to add or remove a project.
// __SLANG_INFRA_PROJECT_LIST__ (keep in sync)
macro_rules! bench_projects {
    (
        #[library_benchmark(setup = $setup:ident)]
        $($rest:tt)*
    ) => {
        paste::paste! {
            #[library_benchmark(setup = [<$setup>])]
            #[bench::uniswap("uniswap")]
            #[bench::multicall3("multicall3")]
            #[bench::create_x("create_x")]
            #[bench::ui_pool_data_provider_v3("ui_pool_data_provider_v3")]
            #[bench::cooldogs("cooldogs")]
            #[bench::one_step_leverage_f("one_step_leverage_f")]
            #[bench::pointer_libraries("pointer_libraries")]
            #[bench::merkle_proof("merkle_proof")]
            #[bench::ens_registrar_controller("ens_registrar_controller")]
            $($rest)*
        }
    };
}

// The setup functions are named after their phase, so the generated benchmark ID reads
// `lowering_setup("uniswap")`. Each one runs on a single-threaded pool: see `OnCurrentThread`.

fn lowering_setup(project: &str) -> OnCurrentThread<tests::slang_v2::phases::lowering::Input> {
    OnCurrentThread::new().map(|()| tests::slang_v2::phases::lowering::setup(project))
}

fn semantic_setup(project: &str) -> OnCurrentThread<tests::slang_v2::phases::semantic::Input> {
    OnCurrentThread::new().map(|()| tests::slang_v2::phases::semantic::setup(project))
}

fn queries_setup(project: &str) -> OnCurrentThread<tests::slang_v2::phases::queries::Input> {
    OnCurrentThread::new().map(|()| tests::slang_v2::phases::queries::setup(project))
}

// Infers the language versions, then parses every source and lowers it to the IR.
bench_projects! {
    #[library_benchmark(setup = lowering_setup)]
    fn lowering(
        input: OnCurrentThread<tests::slang_v2::phases::lowering::Input>,
    ) -> OnCurrentThread<tests::slang_v2::phases::lowering::Output> {
        black_box(black_box(input).map(tests::slang_v2::phases::lowering::run))
    }
}

// Resolves the imports, and runs the semantic analysis.
bench_projects! {
    #[library_benchmark(setup = semantic_setup)]
    fn semantic(
        input: OnCurrentThread<tests::slang_v2::phases::semantic::Input>,
    ) -> OnCurrentThread<tests::slang_v2::phases::semantic::Output> {
        black_box(black_box(input).map(tests::slang_v2::phases::semantic::run))
    }
}

// Everything a tool asks of the compilation unit, then dropping it.
bench_projects! {
    #[library_benchmark(setup = queries_setup)]
    fn queries(
        input: OnCurrentThread<tests::slang_v2::phases::queries::Input>,
    ) -> OnCurrentThread<tests::slang_v2::phases::queries::Output> {
        black_box(black_box(input).map(tests::slang_v2::phases::queries::run))
    }
}

library_benchmark_group!(
    name = phases;
    // __SLANG_V2_INFRA_BENCHMARKS_LIST__ (keep in sync)
    benchmarks = lowering, semantic, queries,
);

main!(
    // We use the maximum possible value of `num-callers` to ensure DHAT values
    // are sensible
    config = benchmark_config_with_num_callers(500);
    setup = tests::setup::prefetch_inputs();
    library_benchmark_groups = phases,
);
