#![allow(clippy::exit)]

// Validation of #2484: a comment only, so both arms build the same benchmark.
use std::hint::black_box;

use gungraun::{library_benchmark, library_benchmark_group, main};
use solidity_testing_perf_cargo::config::benchmark_config_with_num_callers;
use solidity_testing_perf_cargo::tests;
use tests::slang_v2::phases::use_current_thread_as_global_pool;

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
// `parsing_setup("uniswap")`. Each one first makes the benchmark's thread the only one of
// rayon's global pool: see `use_current_thread_as_global_pool`.

fn version_inference_setup(project: &str) -> tests::slang_v2::phases::version_inference::Input {
    use_current_thread_as_global_pool();
    tests::slang_v2::phases::version_inference::setup(project)
}

fn parsing_setup(project: &str) -> tests::slang_v2::phases::parsing::Input {
    use_current_thread_as_global_pool();
    tests::slang_v2::phases::parsing::setup(project)
}

fn semantic_setup(project: &str) -> tests::slang_v2::phases::semantic::Input {
    use_current_thread_as_global_pool();
    tests::slang_v2::phases::semantic::setup(project)
}

fn queries_setup(project: &str) -> tests::slang_v2::phases::queries::Input {
    use_current_thread_as_global_pool();
    tests::slang_v2::phases::queries::setup(project)
}

fn teardown_setup(project: &str) -> tests::slang_v2::phases::teardown::Input {
    use_current_thread_as_global_pool();
    tests::slang_v2::phases::teardown::setup(project)
}

// Infers the language versions of every source.
bench_projects! {
    #[library_benchmark(setup = version_inference_setup)]
    fn version_inference(
        input: tests::slang_v2::phases::version_inference::Input,
    ) -> tests::slang_v2::phases::version_inference::Output {
        black_box(tests::slang_v2::phases::version_inference::run(black_box(input)))
    }
}

// Parses every source and builds its IR.
bench_projects! {
    #[library_benchmark(setup = parsing_setup)]
    fn parsing(
        input: tests::slang_v2::phases::parsing::Input,
    ) -> tests::slang_v2::phases::parsing::Output {
        black_box(tests::slang_v2::phases::parsing::run(black_box(input)))
    }
}

// Resolves the imports, and runs the semantic analysis.
bench_projects! {
    #[library_benchmark(setup = semantic_setup)]
    fn semantic(
        input: tests::slang_v2::phases::semantic::Input,
    ) -> tests::slang_v2::phases::semantic::Output {
        black_box(tests::slang_v2::phases::semantic::run(black_box(input)))
    }
}

// Everything a tool asks of the compilation unit, which it hands back without dropping it.
bench_projects! {
    #[library_benchmark(setup = queries_setup)]
    fn queries(
        input: tests::slang_v2::phases::queries::Input,
    ) -> tests::slang_v2::phases::queries::Output {
        black_box(tests::slang_v2::phases::queries::run(black_box(input)))
    }
}

// Drops the compilation unit, with everything it holds.
bench_projects! {
    #[library_benchmark(setup = teardown_setup)]
    fn teardown(input: tests::slang_v2::phases::teardown::Input) {
        tests::slang_v2::phases::teardown::run(black_box(input));
    }
}

library_benchmark_group!(
    name = phases;
    // __SLANG_V2_INFRA_BENCHMARKS_LIST__ (keep in sync)
    benchmarks = version_inference, parsing, semantic, queries, teardown,
);

main!(
    // We use the maximum possible value of `num-callers` to ensure DHAT values
    // are sensible
    config = benchmark_config_with_num_callers(500);
    setup = tests::setup::prefetch_inputs();
    library_benchmark_groups = phases,
);
