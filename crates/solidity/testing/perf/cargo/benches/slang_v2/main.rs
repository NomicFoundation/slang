#![allow(clippy::exit)]

use std::hint::black_box;

use gungraun::{library_benchmark, library_benchmark_group, main};
use solidity_testing_perf_cargo::config::benchmark_config_with_num_callers;
use solidity_testing_perf_cargo::tests;
// Local aliases for the setup functions, so the generated benchmark ID reads
// `parser_setup("uniswap")` instead of `tests :: slang_v2 :: parser :: setup("uniswap")`.
use tests::slang_v2::ast_analysis::setup as ast_analysis_setup;
use tests::slang_v2::ast_visitor::setup as ast_visitor_setup;
use tests::slang_v2::compute_abi::setup as compute_abi_setup;
use tests::slang_v2::compute_storage_layout::setup as compute_storage_layout_setup;
use tests::slang_v2::contract_queries::setup as contract_queries_setup;
use tests::slang_v2::infer_language_versions::setup as infer_language_versions_setup;
use tests::slang_v2::ir_builder::setup as ir_builder_setup;
use tests::slang_v2::navigation::setup as navigation_setup;
use tests::slang_v2::parser::setup as parser_setup;
use tests::slang_v2::semantic::setup as semantic_setup;
use tests::slang_v2::user_workflow::setup as user_workflow_setup;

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
    use slang_solidity_v2_semantic as _;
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

// Single source for the project list used by every stage benchmark below.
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

bench_projects! {
    #[library_benchmark(setup = infer_language_versions_setup)]
    fn infer_language_versions(
        input: tests::slang_v2::infer_language_versions::Input,
    ) -> tests::slang_v2::infer_language_versions::Output {
        black_box(tests::slang_v2::infer_language_versions::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = parser_setup)]
    fn parser(input: tests::slang_v2::parser::Input) -> tests::slang_v2::parser::Output {
        black_box(tests::slang_v2::parser::run(black_box(input)))
    }
}

// Note: the input CST source units are consumed (dropped) during IR building.
// This is the intended use case: the CST is replaced by the IR representation.
bench_projects! {
    #[library_benchmark(setup = ir_builder_setup)]
    fn ir_builder(
        input: tests::slang_v2::ir_builder::Input,
    ) -> tests::slang_v2::ir_builder::Output {
        black_box(tests::slang_v2::ir_builder::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = semantic_setup)]
    fn semantic(
        input: tests::slang_v2::semantic::Input,
    ) -> tests::slang_v2::semantic::Output {
        black_box(tests::slang_v2::semantic::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = compute_abi_setup)]
    fn compute_abi(
        input: tests::slang_v2::compute_abi::Input,
    ) -> tests::slang_v2::compute_abi::Output {
        black_box(tests::slang_v2::compute_abi::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = compute_storage_layout_setup)]
    fn compute_storage_layout(
        input: tests::slang_v2::compute_storage_layout::Input,
    ) -> tests::slang_v2::compute_storage_layout::Output {
        black_box(tests::slang_v2::compute_storage_layout::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = ast_visitor_setup)]
    fn ast_visitor(
        input: tests::slang_v2::ast_visitor::Input,
    ) -> tests::slang_v2::ast_visitor::Output {
        black_box(tests::slang_v2::ast_visitor::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = ast_analysis_setup)]
    fn ast_analysis(
        input: tests::slang_v2::ast_analysis::Input,
    ) -> tests::slang_v2::ast_analysis::Output {
        black_box(tests::slang_v2::ast_analysis::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = contract_queries_setup)]
    fn contract_queries(
        input: tests::slang_v2::contract_queries::Input,
    ) -> tests::slang_v2::contract_queries::Output {
        black_box(tests::slang_v2::contract_queries::run(
            black_box(input),
        ))
    }
}

bench_projects! {
    #[library_benchmark(setup = navigation_setup)]
    fn navigation(
        input: tests::slang_v2::navigation::Input,
    ) -> tests::slang_v2::navigation::Output {
        black_box(tests::slang_v2::navigation::run(
            black_box(input),
        ))
    }
}

// PRs measure and alert on this benchmark alone, selected by its ID.
// __SLANG_V2_PR_BENCHMARK__ (keep in sync)
bench_projects! {
    #[library_benchmark(setup = user_workflow_setup)]
    fn user_workflow(
        input: tests::slang_v2::user_workflow::Input,
    ) -> tests::slang_v2::user_workflow::Output {
        black_box(tests::slang_v2::user_workflow::run(
            black_box(input),
        ))
    }
}

library_benchmark_group!(
    name = pipeline;
    // __SLANG_V2_INFRA_BENCHMARKS_LIST__ (keep in sync)
    benchmarks = parser, ir_builder, semantic, compute_abi, compute_storage_layout, ast_visitor, ast_analysis, infer_language_versions, contract_queries, navigation, user_workflow,
);

main!(
    // We use the maximum possible value of `num-callers` to ensure DHAT values
    // are sensible
    config = benchmark_config_with_num_callers(500);
    setup = tests::setup::prefetch_inputs();
    library_benchmark_groups = pipeline,
);
