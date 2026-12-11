#![allow(clippy::needless_pass_by_value)]

pub mod config;
pub mod dataset;
pub mod tests;

mod __dependencies_used_in_benches__ {
    use divan as _;
    use gungraun as _;
    use infra_utils as _;
    use rayon as _;
}

#[cfg(test)]
mod unit_tests {
    // Whitness project to test that the crates are working properly.
    // It can be any that can be parsed by all of the libraries being tested.
    const PROJECT_TO_TEST: &str = "ui_pool_data_provider_v3";
    // Sum of the contracts, interfaces, and libraries in all of the files of the project.
    const CONTRACT_COUNT: usize = 25;
    // Subset of `CONTRACT_COUNT` made up of `contract` definitions that have a storage layout.
    // This includes both regular and transient storage layouts.
    // Interfaces and libraries are excluded.
    const STORAGE_LAYOUT_COUNT: usize = 4;
    // Sum of the identifiers in the project.
    const IDENTIFIER_COUNT: usize = 2829;
    // Sum of the references resolved by the binder.
    const RESOLVED_REFERENCES_COUNT: usize = 1443;
    // Sum of all of expressions that the AST provides a type for.
    const TYPED_EXPRESSIONS_COUNT: usize = 1911;
    // Number of source files in the project.
    const SOURCE_COUNT: usize = 25;
    // Sum, over every contract (not interfaces or libraries), of: its linearised bases, its
    // linearised functions that `resolve_virtual` resolves, its linearised state variables that have
    // a getter, its used errors and events, its creation and deployed bytecode dependencies, and 1 if
    // it is payable.
    const CONTRACT_QUERY_COUNT: usize = 33;
    // Sum of the references found from every definition in the project.
    const DEFINITION_REFERENCES_COUNT: usize = 1357;
    // Sum, over every file, of the files it depends on (including itself).
    const FILE_DEPENDENCY_COUNT: usize = 102;
    // Sum, over every source, of the language versions supported by Slang that its pragmas admit.
    const SUPPORTED_VERSIONS_COUNT: usize = 940;
    // Number of diagnostics produced by compiling the project.
    const DIAGNOSTIC_COUNT: usize = 0;
    // Sum of the lengths of the messages of those diagnostics.
    const DIAGNOSTIC_MESSAGE_BYTES: usize = 0;
    // Sum of the lengths of the JSON of every ABI.
    const ABI_JSON_BYTES: usize = 105_302;
    // Sum of the lengths of the JSON of every storage and transient storage layout.
    const STORAGE_LAYOUT_JSON_BYTES: usize = 108;

    mod slang {
        macro_rules! define_payload_test {
            ($test_phase:ident) => {
                #[test]
                fn $test_phase() {
                    let payload = crate::tests::slang::$test_phase::setup(super::PROJECT_TO_TEST);
                    crate::tests::slang::$test_phase::test(payload);
                }
            };
        }

        macro_rules! define_payload_test_and_assert_count_eq {
            ($test_phase:ident, $value:expr) => {
                #[test]
                fn $test_phase() {
                    let payload = crate::tests::slang::$test_phase::setup(super::PROJECT_TO_TEST);
                    let value = crate::tests::slang::$test_phase::test(payload);
                    assert_eq!(value, $value);
                }
            };
        }
        /*
         * __SLANG_INFRA_BENCHMARKS_LIST__ (keep in sync)
         */
        define_payload_test!(parser);
        define_payload_test_and_assert_count_eq!(cursor, super::CONTRACT_COUNT);
        define_payload_test_and_assert_count_eq!(query, super::CONTRACT_COUNT);
        define_payload_test!(bindings_build);
        define_payload_test_and_assert_count_eq!(bindings_resolve, super::IDENTIFIER_COUNT);
    }

    mod slang_v2 {
        macro_rules! define_payload_test_and_assert_count_eq {
            ($test_phase:ident, $post_processing:ident, $value:expr) => {
                paste::paste! {
                    #[test]
                    fn [<$test_phase _ $post_processing>]() {
                        let payload =
                            crate::tests::slang_v2::$test_phase::setup(super::PROJECT_TO_TEST);
                        let processed = crate::tests::slang_v2::$test_phase::test(payload);
                        let value =
                            crate::tests::slang_v2::$test_phase::$post_processing(&processed);
                        assert_eq!(value, $value);
                    }
                }
            };
        }

        // __SLANG_V2_INFRA_BENCHMARKS_LIST__ (keep in sync)
        define_payload_test_and_assert_count_eq!(
            infer_language_versions,
            count_sources,
            super::SOURCE_COUNT
        );

        define_payload_test_and_assert_count_eq!(parser, count_contracts, super::CONTRACT_COUNT);

        define_payload_test_and_assert_count_eq!(
            ir_builder,
            count_contracts,
            super::CONTRACT_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            ir_builder,
            count_identifiers,
            super::IDENTIFIER_COUNT
        );

        define_payload_test_and_assert_count_eq!(semantic, count_contracts, super::CONTRACT_COUNT);
        define_payload_test_and_assert_count_eq!(
            semantic,
            count_resolved_references,
            super::RESOLVED_REFERENCES_COUNT
        );

        define_payload_test_and_assert_count_eq!(compute_abi, count_abis, super::CONTRACT_COUNT);

        define_payload_test_and_assert_count_eq!(
            compute_storage_layout,
            count_storage_layouts,
            super::STORAGE_LAYOUT_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            ast_visitor,
            count_identifiers,
            super::IDENTIFIER_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            ast_analysis,
            count_resolved_references,
            super::RESOLVED_REFERENCES_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            ast_analysis,
            count_typed_expressions,
            super::TYPED_EXPRESSIONS_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            full_compilation,
            count_abis,
            super::CONTRACT_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            full_compilation,
            count_resolved_references,
            super::RESOLVED_REFERENCES_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            contract_queries,
            count_answers,
            super::CONTRACT_QUERY_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            navigation,
            count_references,
            super::DEFINITION_REFERENCES_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            navigation,
            count_file_dependencies,
            super::FILE_DEPENDENCY_COUNT
        );

        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_supported_versions,
            super::SUPPORTED_VERSIONS_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_diagnostics,
            super::DIAGNOSTIC_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_diagnostic_message_bytes,
            super::DIAGNOSTIC_MESSAGE_BYTES
        );
        define_payload_test_and_assert_count_eq!(user_workflow, count_abis, super::CONTRACT_COUNT);
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_abi_json_bytes,
            super::ABI_JSON_BYTES
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_storage_layouts,
            super::STORAGE_LAYOUT_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_storage_layout_json_bytes,
            super::STORAGE_LAYOUT_JSON_BYTES
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_resolved_references,
            super::RESOLVED_REFERENCES_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_typed_expressions,
            super::TYPED_EXPRESSIONS_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_contract_queries,
            super::CONTRACT_QUERY_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_references,
            super::DEFINITION_REFERENCES_COUNT
        );
        define_payload_test_and_assert_count_eq!(
            user_workflow,
            count_file_dependencies,
            super::FILE_DEPENDENCY_COUNT
        );
    }

    mod solar {
        #[test]
        fn parser() {
            let payload = crate::tests::setup::setup(super::PROJECT_TO_TEST);
            let contract_count = crate::tests::solar::parser::test(payload);
            assert_eq!(contract_count, super::CONTRACT_COUNT);
        }
    }

    mod tree_sitter {
        #[test]
        fn parser() {
            let payload = crate::tests::setup::setup(super::PROJECT_TO_TEST);
            let contract_count = crate::tests::tree_sitter::parser::test(payload);
            assert_eq!(contract_count, super::CONTRACT_COUNT);
        }
    }
}
