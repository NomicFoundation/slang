// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

use anyhow::Result;

use crate::diagnostics_output::runner::run;

mod compilation {
    use super::*;

    mod missing_imported_file {
        use super::*;

        #[test]
        fn among_other_imports() -> Result<()> {
            run("compilation/missing_imported_file", "among_other_imports")
        }

        #[test]
        fn escapes_root() -> Result<()> {
            run("compilation/missing_imported_file", "escapes_root")
        }

        #[test]
        fn named_import_as_library() -> Result<()> {
            run(
                "compilation/missing_imported_file",
                "named_import_as_library",
            )
        }

        #[test]
        fn namespace_as_base() -> Result<()> {
            run("compilation/missing_imported_file", "namespace_as_base")
        }

        #[test]
        fn namespace_as_library() -> Result<()> {
            run("compilation/missing_imported_file", "namespace_as_library")
        }

        #[test]
        fn qualified_through_alias() -> Result<()> {
            run(
                "compilation/missing_imported_file",
                "qualified_through_alias",
            )
        }

        #[test]
        fn simple() -> Result<()> {
            run("compilation/missing_imported_file", "simple")
        }
    }
}

mod resolution {
    use super::*;

    mod ambiguous_reference {
        use super::*;

        #[test]
        fn attached_function_clash() -> Result<()> {
            run("resolution/ambiguous_reference", "attached_function_clash")
        }

        #[test]
        fn bare_call_ambiguous_with_calldata_argument() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "bare_call_ambiguous_with_calldata_argument",
            )
        }

        #[test]
        fn bare_call_memory_argument_with_calldata_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "bare_call_memory_argument_with_calldata_override",
            )
        }

        #[test]
        fn bare_call_through_location_changing_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "bare_call_through_location_changing_override",
            )
        }

        #[test]
        fn call_through_return_type_changing_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "call_through_return_type_changing_override",
            )
        }

        #[test]
        fn external_overloads_on_array_element_type() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "external_overloads_on_array_element_type",
            )
        }

        #[test]
        fn member_call_not_unique() -> Result<()> {
            run("resolution/ambiguous_reference", "member_call_not_unique")
        }

        #[test]
        fn member_call_through_location_changing_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "member_call_through_location_changing_override",
            )
        }

        #[test]
        fn member_not_unique() -> Result<()> {
            run("resolution/ambiguous_reference", "member_not_unique")
        }

        #[test]
        fn member_via_contract_name() -> Result<()> {
            run("resolution/ambiguous_reference", "member_via_contract_name")
        }

        #[test]
        fn overloaded_call() -> Result<()> {
            run("resolution/ambiguous_reference", "overloaded_call")
        }

        #[test]
        fn overloaded_call_invalid_utf8_string_literal() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_call_invalid_utf8_string_literal",
            )
        }

        #[test]
        fn overloaded_call_named_arguments() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_call_named_arguments",
            )
        }

        #[test]
        fn overloaded_call_parenthesised() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_call_parenthesised",
            )
        }

        #[test]
        fn overloaded_event() -> Result<()> {
            run("resolution/ambiguous_reference", "overloaded_event")
        }

        #[test]
        fn overloaded_event_selector() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_event_selector",
            )
        }

        #[test]
        fn overloaded_function_as_base_contract() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_base_contract",
            )
        }

        #[test]
        fn overloaded_function_as_modifier() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_modifier",
            )
        }

        #[test]
        fn overloaded_function_as_revert_error() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_revert_error",
            )
        }

        #[test]
        fn overloaded_function_as_type_name() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_type_name",
            )
        }

        #[test]
        fn overloaded_function_as_type_qualifier() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_type_qualifier",
            )
        }

        #[test]
        fn overloaded_function_as_value() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_as_value",
            )
        }

        #[test]
        fn overloaded_function_in_emit_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_in_emit_path",
            )
        }

        #[test]
        fn overloaded_function_in_modifier_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_in_modifier_path",
            )
        }

        #[test]
        fn overloaded_function_in_override_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_in_override_path",
            )
        }

        #[test]
        fn overloaded_function_in_revert_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_in_revert_path",
            )
        }

        #[test]
        fn overloaded_function_in_using_directive() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_in_using_directive",
            )
        }

        #[test]
        fn overloaded_function_selector() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overloaded_function_selector",
            )
        }

        #[test]
        fn overridden_modifier_as_type_name() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overridden_modifier_as_type_name",
            )
        }

        #[test]
        fn overridden_modifier_as_type_qualifier() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overridden_modifier_as_type_qualifier",
            )
        }

        #[test]
        fn overridden_modifier_in_emit_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overridden_modifier_in_emit_path",
            )
        }

        #[test]
        fn overridden_modifier_in_override_path() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "overridden_modifier_in_override_path",
            )
        }

        #[test]
        fn own_overload_via_contract_name() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "own_overload_via_contract_name",
            )
        }

        #[test]
        fn public_getter_and_attached_function() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "public_getter_and_attached_function",
            )
        }

        #[test]
        fn public_variable_shadows_base_function() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "public_variable_shadows_base_function",
            )
        }

        #[test]
        fn qualified_call_through_location_changing_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "qualified_call_through_location_changing_override",
            )
        }

        #[test]
        fn value_call_through_location_changing_override() -> Result<()> {
            run(
                "resolution/ambiguous_reference",
                "value_call_through_location_changing_override",
            )
        }
    }

    mod ambiguous_yul_reference {
        use super::*;

        #[test]
        fn overloaded_reference() -> Result<()> {
            run("resolution/ambiguous_yul_reference", "overloaded_reference")
        }
    }

    mod built_in_redeclaration {
        use super::*;

        #[test]
        fn basefee_not_yet_reserved_on_last_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "basefee_not_yet_reserved_on_last_pre_fork_target",
            )
        }

        #[test]
        fn basefee_not_yet_reserved_on_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "basefee_not_yet_reserved_on_pre_fork_target",
            )
        }

        #[test]
        fn basefee_not_yet_reserved_until_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "basefee_not_yet_reserved_until_fork",
            )
        }

        #[test]
        fn basefee_reserved_on_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "basefee_reserved_on_own_fork",
            )
        }

        #[test]
        fn call_to_available_built_in_shadowed_by_solidity_variable() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "call_to_available_built_in_shadowed_by_solidity_variable",
            )
        }

        #[test]
        fn call_to_yul_function_named_after_unavailable_built_in() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "call_to_yul_function_named_after_unavailable_built_in",
            )
        }

        #[test]
        fn call_to_yul_variable_named_after_unavailable_built_in() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "call_to_yul_variable_named_after_unavailable_built_in",
            )
        }

        #[test]
        fn chainid_built_in_on_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "chainid_built_in_on_own_fork",
            )
        }

        #[test]
        fn clz_not_reserved_before_own_version() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "clz_not_reserved_before_own_version",
            )
        }

        #[test]
        fn clz_not_yet_reserved_on_last_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "clz_not_yet_reserved_on_last_pre_fork_target",
            )
        }

        #[test]
        fn clz_not_yet_reserved_on_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "clz_not_yet_reserved_on_pre_fork_target",
            )
        }

        #[test]
        fn clz_not_yet_reserved_until_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "clz_not_yet_reserved_until_fork",
            )
        }

        #[test]
        fn create2_built_in_on_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "create2_built_in_on_own_fork",
            )
        }

        #[test]
        fn create2_reserved_before_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "create2_reserved_before_own_fork",
            )
        }

        #[test]
        fn create2_reserved_on_last_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "create2_reserved_on_last_pre_fork_target",
            )
        }

        #[test]
        fn not_reserved_before_own_version() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_reserved_before_own_version",
            )
        }

        #[test]
        fn not_yet_reserved_on_last_pre_cancun_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_yet_reserved_on_last_pre_cancun_target",
            )
        }

        #[test]
        fn not_yet_reserved_on_pre_cancun_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_yet_reserved_on_pre_cancun_target",
            )
        }

        #[test]
        fn not_yet_reserved_swapn_dupn_exchange() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_yet_reserved_swapn_dupn_exchange",
            )
        }

        #[test]
        fn not_yet_reserved_until_amsterdam() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_yet_reserved_until_amsterdam",
            )
        }

        #[test]
        fn not_yet_reserved_until_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "not_yet_reserved_until_fork",
            )
        }

        #[test]
        fn prevrandao_not_yet_reserved_on_last_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "prevrandao_not_yet_reserved_on_last_pre_fork_target",
            )
        }

        #[test]
        fn prevrandao_not_yet_reserved_on_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "prevrandao_not_yet_reserved_on_pre_fork_target",
            )
        }

        #[test]
        fn prevrandao_not_yet_reserved_until_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "prevrandao_not_yet_reserved_until_fork",
            )
        }

        #[test]
        fn prevrandao_reserved_on_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "prevrandao_reserved_on_own_fork",
            )
        }

        #[test]
        fn reference_to_unavailable_built_in_name() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "reference_to_unavailable_built_in_name",
            )
        }

        #[test]
        fn reserved_after_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "reserved_after_own_fork",
            )
        }

        #[test]
        fn reserved_before_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "reserved_before_own_fork",
            )
        }

        #[test]
        fn reserved_on_amsterdam_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "reserved_on_amsterdam_target",
            )
        }

        #[test]
        fn staticcall_built_in_on_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "staticcall_built_in_on_own_fork",
            )
        }

        #[test]
        fn staticcall_reserved_before_own_fork() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "staticcall_reserved_before_own_fork",
            )
        }

        #[test]
        fn staticcall_reserved_on_last_pre_fork_target() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "staticcall_reserved_on_last_pre_fork_target",
            )
        }

        #[test]
        fn supersedes_external_shadowing() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "supersedes_external_shadowing",
            )
        }

        #[test]
        fn undeclared_unavailable_built_in_reference() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "undeclared_unavailable_built_in_reference",
            )
        }

        #[test]
        fn yul_function() -> Result<()> {
            run("resolution/built_in_redeclaration", "yul_function")
        }

        #[test]
        fn yul_function_parameter() -> Result<()> {
            run(
                "resolution/built_in_redeclaration",
                "yul_function_parameter",
            )
        }

        #[test]
        fn yul_function_return() -> Result<()> {
            run("resolution/built_in_redeclaration", "yul_function_return")
        }

        #[test]
        fn yul_variable() -> Result<()> {
            run("resolution/built_in_redeclaration", "yul_variable")
        }
    }

    mod contract_not_base {
        use super::*;

        #[test]
        fn contract_base() -> Result<()> {
            run("resolution/contract_not_base", "contract_base")
        }

        #[test]
        fn interface_base() -> Result<()> {
            run("resolution/contract_not_base", "interface_base")
        }

        #[test]
        fn own_contract() -> Result<()> {
            run("resolution/contract_not_base", "own_contract")
        }

        #[test]
        fn unrelated_contract() -> Result<()> {
            run("resolution/contract_not_base", "unrelated_contract")
        }

        #[test]
        fn unrelated_interface() -> Result<()> {
            run("resolution/contract_not_base", "unrelated_interface")
        }
    }

    mod duplicate_event_definition {
        use super::*;

        #[test]
        fn contract_members() -> Result<()> {
            run("resolution/duplicate_event_definition", "contract_members")
        }

        #[test]
        fn distinguishable_events() -> Result<()> {
            run(
                "resolution/duplicate_event_definition",
                "distinguishable_events",
            )
        }

        #[test]
        fn free_events() -> Result<()> {
            run("resolution/duplicate_event_definition", "free_events")
        }

        #[test]
        fn inherited() -> Result<()> {
            run("resolution/duplicate_event_definition", "inherited")
        }

        #[test]
        fn library_and_interface() -> Result<()> {
            run(
                "resolution/duplicate_event_definition",
                "library_and_interface",
            )
        }

        #[test]
        fn multiple_files() -> Result<()> {
            run("resolution/duplicate_event_definition", "multiple_files")
        }

        #[test]
        fn redeclared_and_duplicated() -> Result<()> {
            run(
                "resolution/duplicate_event_definition",
                "redeclared_and_duplicated",
            )
        }
    }

    mod duplicate_function_definition {
        use super::*;

        #[test]
        fn circular_imports() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "circular_imports",
            )
        }

        #[test]
        fn contract_members() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "contract_members",
            )
        }

        #[test]
        fn distinguishable_overloads() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "distinguishable_overloads",
            )
        }

        #[test]
        fn free_functions() -> Result<()> {
            run("resolution/duplicate_function_definition", "free_functions")
        }

        #[test]
        fn library_and_interface() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "library_and_interface",
            )
        }

        #[test]
        fn multiple() -> Result<()> {
            run("resolution/duplicate_function_definition", "multiple")
        }

        #[test]
        fn qualified_import() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "qualified_import",
            )
        }

        #[test]
        fn via_default_import() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "via_default_import",
            )
        }

        #[test]
        fn via_import_alias() -> Result<()> {
            run(
                "resolution/duplicate_function_definition",
                "via_import_alias",
            )
        }
    }

    mod external_declaration_shadowing {
        use super::*;

        #[test]
        fn yul_for_loop_variable_shadows_built_in() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_for_loop_variable_shadows_built_in",
            )
        }

        #[test]
        fn yul_shadow_constant() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_shadow_constant",
            )
        }

        #[test]
        fn yul_shadow_contract_name() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_shadow_contract_name",
            )
        }

        #[test]
        fn yul_shadow_function_name() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_shadow_function_name",
            )
        }

        #[test]
        fn yul_shadow_function_parameter() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_shadow_function_parameter",
            )
        }

        #[test]
        fn yul_shadow_import_alias() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_shadow_import_alias",
            )
        }

        #[test]
        fn yul_variable_shadows_blobhash() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_blobhash",
            )
        }

        #[test]
        fn yul_variable_shadows_blobhash_cancun() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_blobhash_cancun",
            )
        }

        #[test]
        fn yul_variable_shadows_built_in() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_built_in",
            )
        }

        #[test]
        fn yul_variable_shadows_default_import() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_default_import",
            )
        }

        #[test]
        fn yul_variable_shadows_erc7201() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_erc7201",
            )
        }

        #[test]
        fn yul_variable_shadows_external_function() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_external_function",
            )
        }

        #[test]
        fn yul_variable_shadows_inherited_member() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_inherited_member",
            )
        }

        #[test]
        fn yul_variable_shadows_removed_global() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_shadows_removed_global",
            )
        }

        #[test]
        fn yul_variable_vs_solidity_local() -> Result<()> {
            run(
                "resolution/external_declaration_shadowing",
                "yul_variable_vs_solidity_local",
            )
        }
    }

    mod identifier_not_error {
        use super::*;

        #[test]
        fn event() -> Result<()> {
            run("resolution/identifier_not_error", "event")
        }

        #[test]
        fn function() -> Result<()> {
            run("resolution/identifier_not_error", "function")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/identifier_not_error", "state_variable")
        }
    }

    mod identifier_not_event {
        use super::*;

        #[test]
        fn error() -> Result<()> {
            run("resolution/identifier_not_event", "error")
        }

        #[test]
        fn function() -> Result<()> {
            run("resolution/identifier_not_event", "function")
        }

        #[test]
        fn overloaded_function() -> Result<()> {
            run("resolution/identifier_not_event", "overloaded_function")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/identifier_not_event", "state_variable")
        }
    }

    mod identifier_not_found {
        use super::*;

        #[test]
        fn built_in_in_using_directive() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "built_in_in_using_directive",
            )
        }

        #[test]
        fn enum_member_without_enum() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "enum_member_without_enum",
            )
        }

        #[test]
        fn external_function_called_internally() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "external_function_called_internally",
            )
        }

        #[test]
        fn external_library_function_called_internally() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "external_library_function_called_internally",
            )
        }

        #[test]
        fn inherited_event_in_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "inherited_event_in_function",
            )
        }

        #[test]
        fn library_function_without_library() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "library_function_without_library",
            )
        }

        #[test]
        fn member_of_this_in_free_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "member_of_this_in_free_function",
            )
        }

        #[test]
        fn private_inherited_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "private_inherited_function",
            )
        }

        #[test]
        fn qualified_type_missing_head() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "qualified_type_missing_head",
            )
        }

        #[test]
        fn redeclared_member_type() -> Result<()> {
            run("resolution/identifier_not_found", "redeclared_member_type")
        }

        #[test]
        fn redeclared_type() -> Result<()> {
            run("resolution/identifier_not_found", "redeclared_type")
        }

        #[test]
        fn redeclared_type_as_qualifier() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "redeclared_type_as_qualifier",
            )
        }

        #[test]
        fn redeclared_type_in_emit_path() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "redeclared_type_in_emit_path",
            )
        }

        #[test]
        fn removed_log_built_in() -> Result<()> {
            run("resolution/identifier_not_found", "removed_log_built_in")
        }

        #[test]
        fn struct_of_another_contract_without_qualifier() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "struct_of_another_contract_without_qualifier",
            )
        }

        #[test]
        fn super_in_free_function() -> Result<()> {
            run("resolution/identifier_not_found", "super_in_free_function")
        }

        #[test]
        fn super_in_interface() -> Result<()> {
            run("resolution/identifier_not_found", "super_in_interface")
        }

        #[test]
        fn super_in_library() -> Result<()> {
            run("resolution/identifier_not_found", "super_in_library")
        }

        #[test]
        fn this_in_free_function() -> Result<()> {
            run("resolution/identifier_not_found", "this_in_free_function")
        }

        #[test]
        fn undeclared_abi_decode_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_abi_decode_type",
            )
        }

        #[test]
        fn undeclared_array_base_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_array_base_type",
            )
        }

        #[test]
        fn undeclared_array_length() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_array_length")
        }

        #[test]
        fn undeclared_array_length_in_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_array_length_in_function",
            )
        }

        #[test]
        fn undeclared_array_literal_element() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_array_literal_element",
            )
        }

        #[test]
        fn undeclared_assignment_target() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_assignment_target",
            )
        }

        #[test]
        fn undeclared_base_constructor_argument() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_base_constructor_argument",
            )
        }

        #[test]
        fn undeclared_base_in_constructor() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_base_in_constructor",
            )
        }

        #[test]
        fn undeclared_catch_parameter_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_catch_parameter_type",
            )
        }

        #[test]
        fn undeclared_constant_value() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_constant_value",
            )
        }

        #[test]
        fn undeclared_error() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_error")
        }

        #[test]
        fn undeclared_error_parameter_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_error_parameter_type",
            )
        }

        #[test]
        fn undeclared_event() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_event")
        }

        #[test]
        fn undeclared_event_parameter_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_event_parameter_type",
            )
        }

        #[test]
        fn undeclared_file_level_constant_value() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_file_level_constant_value",
            )
        }

        #[test]
        fn undeclared_function_call() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_function_call",
            )
        }

        #[test]
        fn undeclared_function_type_parameter() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_function_type_parameter",
            )
        }

        #[test]
        fn undeclared_in_free_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_in_free_function",
            )
        }

        #[test]
        fn undeclared_local_variable_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_local_variable_type",
            )
        }

        #[test]
        fn undeclared_mapping_key_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_mapping_key_type",
            )
        }

        #[test]
        fn undeclared_mapping_value_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_mapping_value_type",
            )
        }

        #[test]
        fn undeclared_member_access_operand() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_member_access_operand",
            )
        }

        #[test]
        fn undeclared_modifier() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_modifier")
        }

        #[test]
        fn undeclared_modifier_argument() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_modifier_argument",
            )
        }

        #[test]
        fn undeclared_name_in_constant_array_length() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_name_in_constant_array_length",
            )
        }

        #[test]
        fn undeclared_named_argument_value() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_named_argument_value",
            )
        }

        #[test]
        fn undeclared_new_array_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_new_array_type",
            )
        }

        #[test]
        fn undeclared_new_expression_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_new_expression_type",
            )
        }

        #[test]
        fn undeclared_override_base() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_override_base",
            )
        }

        #[test]
        fn undeclared_override_base_among_others() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_override_base_among_others",
            )
        }

        #[test]
        fn undeclared_parameter_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_parameter_type",
            )
        }

        #[test]
        fn undeclared_return_type() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_return_type")
        }

        #[test]
        fn undeclared_state_variable_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_state_variable_type",
            )
        }

        #[test]
        fn undeclared_storage_layout_base() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_storage_layout_base",
            )
        }

        #[test]
        fn undeclared_struct_member_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_struct_member_type",
            )
        }

        #[test]
        fn undeclared_try_call_target() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_try_call_target",
            )
        }

        #[test]
        fn undeclared_type_expression_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_type_expression_type",
            )
        }

        #[test]
        fn undeclared_using_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_using_function",
            )
        }

        #[test]
        fn undeclared_using_function_qualifier() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_using_function_qualifier",
            )
        }

        #[test]
        fn undeclared_using_library() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_using_library",
            )
        }

        #[test]
        fn undeclared_using_target_type() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "undeclared_using_target_type",
            )
        }

        #[test]
        fn undeclared_variable() -> Result<()> {
            run("resolution/identifier_not_found", "undeclared_variable")
        }

        #[test]
        fn unresolved_base() -> Result<()> {
            run("resolution/identifier_not_found", "unresolved_base")
        }

        #[test]
        fn use_before_declaration() -> Result<()> {
            run("resolution/identifier_not_found", "use_before_declaration")
        }

        #[test]
        fn use_in_own_multi_declaration() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "use_in_own_multi_declaration",
            )
        }

        #[test]
        fn use_out_of_block_scope() -> Result<()> {
            run("resolution/identifier_not_found", "use_out_of_block_scope")
        }

        #[test]
        fn yul_enclosing_function_parameter_in_nested_yul_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "yul_enclosing_function_parameter_in_nested_yul_function",
            )
        }

        #[test]
        fn yul_enclosing_function_variable_in_nested_yul_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "yul_enclosing_function_variable_in_nested_yul_function",
            )
        }

        #[test]
        fn yul_later_outer_variable_in_yul_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "yul_later_outer_variable_in_yul_function",
            )
        }

        #[test]
        fn yul_outer_variable_in_yul_function() -> Result<()> {
            run(
                "resolution/identifier_not_found",
                "yul_outer_variable_in_yul_function",
            )
        }
    }

    mod identifier_not_modifier {
        use super::*;

        #[test]
        fn base_contract() -> Result<()> {
            run("resolution/identifier_not_modifier", "base_contract")
        }

        #[test]
        fn event() -> Result<()> {
            run("resolution/identifier_not_modifier", "event")
        }

        #[test]
        fn function() -> Result<()> {
            run("resolution/identifier_not_modifier", "function")
        }

        #[test]
        fn library() -> Result<()> {
            run("resolution/identifier_not_modifier", "library")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/identifier_not_modifier", "state_variable")
        }
    }

    mod identifier_not_modifier_or_base {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("resolution/identifier_not_modifier_or_base", "function")
        }

        #[test]
        fn library() -> Result<()> {
            run("resolution/identifier_not_modifier_or_base", "library")
        }
    }

    mod identifier_not_namespace {
        use super::*;

        #[test]
        fn constant_qualifier_in_type_name() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "constant_qualifier_in_type_name",
            )
        }

        #[test]
        fn enum_member_qualifier_in_type_name() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "enum_member_qualifier_in_type_name",
            )
        }

        #[test]
        fn local_shadows_error_qualifier() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "local_shadows_error_qualifier",
            )
        }

        #[test]
        fn local_shadows_event_qualifier() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "local_shadows_event_qualifier",
            )
        }

        #[test]
        fn state_variable_qualifier_in_modifier_invocation() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "state_variable_qualifier_in_modifier_invocation",
            )
        }

        #[test]
        fn struct_qualifier_in_base() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "struct_qualifier_in_base",
            )
        }

        #[test]
        fn struct_qualifier_in_type_name() -> Result<()> {
            run(
                "resolution/identifier_not_namespace",
                "struct_qualifier_in_type_name",
            )
        }
    }

    mod identifier_not_type_name {
        use super::*;

        #[test]
        fn error() -> Result<()> {
            run("resolution/identifier_not_type_name", "error")
        }

        #[test]
        fn error_parameter_named_like_type() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "error_parameter_named_like_type",
            )
        }

        #[test]
        fn event() -> Result<()> {
            run("resolution/identifier_not_type_name", "event")
        }

        #[test]
        fn event_parameter_named_like_type() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "event_parameter_named_like_type",
            )
        }

        #[test]
        fn function() -> Result<()> {
            run("resolution/identifier_not_type_name", "function")
        }

        #[test]
        fn library_in_type_expression() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "library_in_type_expression",
            )
        }

        #[test]
        fn library_state_variable() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "library_state_variable",
            )
        }

        #[test]
        fn local_variable_shadows_struct() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "local_variable_shadows_struct",
            )
        }

        #[test]
        fn modifier() -> Result<()> {
            run("resolution/identifier_not_type_name", "modifier")
        }

        #[test]
        fn new_library() -> Result<()> {
            run("resolution/identifier_not_type_name", "new_library")
        }

        #[test]
        fn parameter_shadows_struct() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "parameter_shadows_struct",
            )
        }

        #[test]
        fn qualified_state_variable() -> Result<()> {
            run(
                "resolution/identifier_not_type_name",
                "qualified_state_variable",
            )
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/identifier_not_type_name", "state_variable")
        }
    }

    mod identifier_redeclaration {
        use super::*;

        #[test]
        fn aliased_import_overload_set() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "aliased_import_overload_set",
            )
        }

        #[test]
        fn constant_redefinition() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "constant_redefinition",
            )
        }

        #[test]
        fn constant_shadows_private_base() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "constant_shadows_private_base",
            )
        }

        #[test]
        fn constant_vs_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "constant_vs_function",
            )
        }

        #[test]
        fn cross_file_constant() -> Result<()> {
            run("resolution/identifier_redeclaration", "cross_file_constant")
        }

        #[test]
        fn default_import_struct_vs_contract() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "default_import_struct_vs_contract",
            )
        }

        #[test]
        fn default_import_vs_contract() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "default_import_vs_contract",
            )
        }

        #[test]
        fn duplicate_imported_symbol() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "duplicate_imported_symbol",
            )
        }

        #[test]
        fn duplicate_symbol_via_default_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "duplicate_symbol_via_default_import",
            )
        }

        #[test]
        fn enum_member() -> Result<()> {
            run("resolution/identifier_redeclaration", "enum_member")
        }

        #[test]
        fn error_no_overloading() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "error_no_overloading",
            )
        }

        #[test]
        fn error_vs_function() -> Result<()> {
            run("resolution/identifier_redeclaration", "error_vs_function")
        }

        #[test]
        fn event_and_function_in_emit() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "event_and_function_in_emit",
            )
        }

        #[test]
        fn free_function_vs_contract() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "free_function_vs_contract",
            )
        }

        #[test]
        fn function_and_constant_in_using_directive() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "function_and_constant_in_using_directive",
            )
        }

        #[test]
        fn function_and_event_as_qualifier() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "function_and_event_as_qualifier",
            )
        }

        #[test]
        fn function_event_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "function_event_clash",
            )
        }

        #[test]
        fn function_parameter() -> Result<()> {
            run("resolution/identifier_redeclaration", "function_parameter")
        }

        #[test]
        fn idempotent_default_imports() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "idempotent_default_imports",
            )
        }

        #[test]
        fn idempotent_transitive_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "idempotent_transitive_import",
            )
        }

        #[test]
        fn imported_symbol_alias() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "imported_symbol_alias",
            )
        }

        #[test]
        fn inherited_constant() -> Result<()> {
            run("resolution/identifier_redeclaration", "inherited_constant")
        }

        #[test]
        fn inherited_cross_kind() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_cross_kind",
            )
        }

        #[test]
        fn inherited_diamond_redeclared() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_diamond_redeclared",
            )
        }

        #[test]
        fn inherited_diamond_sibling() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_diamond_sibling",
            )
        }

        #[test]
        fn inherited_error() -> Result<()> {
            run("resolution/identifier_redeclaration", "inherited_error")
        }

        #[test]
        fn inherited_event_function_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_event_function_clash",
            )
        }

        #[test]
        fn inherited_event_overload() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_event_overload",
            )
        }

        #[test]
        fn inherited_function_error_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_function_error_clash",
            )
        }

        #[test]
        fn inherited_function_modifier_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_function_modifier_clash",
            )
        }

        #[test]
        fn inherited_function_overload() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_function_overload",
            )
        }

        #[test]
        fn inherited_function_override() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_function_override",
            )
        }

        #[test]
        fn inherited_grandparent() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_grandparent",
            )
        }

        #[test]
        fn inherited_in_interfaces() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_in_interfaces",
            )
        }

        #[test]
        fn inherited_modifier_function_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_modifier_function_clash",
            )
        }

        #[test]
        fn inherited_modifier_variable_clash() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_modifier_variable_clash",
            )
        }

        #[test]
        fn inherited_private_member() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_private_member",
            )
        }

        #[test]
        fn inherited_state_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_state_variable",
            )
        }

        #[test]
        fn inherited_struct() -> Result<()> {
            run("resolution/identifier_redeclaration", "inherited_struct")
        }

        #[test]
        fn inherited_via_interface() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "inherited_via_interface",
            )
        }

        #[test]
        fn library_members() -> Result<()> {
            run("resolution/identifier_redeclaration", "library_members")
        }

        #[test]
        fn local_function_overloads_default_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "local_function_overloads_default_import",
            )
        }

        #[test]
        fn local_function_overloads_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "local_function_overloads_import",
            )
        }

        #[test]
        fn local_variable() -> Result<()> {
            run("resolution/identifier_redeclaration", "local_variable")
        }

        #[test]
        fn local_variable_disjoint_scope() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "local_variable_disjoint_scope",
            )
        }

        #[test]
        fn modifier_overload() -> Result<()> {
            run("resolution/identifier_redeclaration", "modifier_overload")
        }

        #[test]
        fn overloaded_and_idempotent_imports() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "overloaded_and_idempotent_imports",
            )
        }

        #[test]
        fn parameter_vs_return_parameter() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "parameter_vs_return_parameter",
            )
        }

        #[test]
        fn path_import_alias_vs_contract() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "path_import_alias_vs_contract",
            )
        }

        #[test]
        fn path_import_alias_vs_default_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "path_import_alias_vs_default_import",
            )
        }

        #[test]
        fn public_state_variable_and_inherited_overload() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "public_state_variable_and_inherited_overload",
            )
        }

        #[test]
        fn return_parameter() -> Result<()> {
            run("resolution/identifier_redeclaration", "return_parameter")
        }

        #[test]
        fn single_directive_duplicate_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "single_directive_duplicate_import",
            )
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/identifier_redeclaration", "state_variable")
        }

        #[test]
        fn struct_member() -> Result<()> {
            run("resolution/identifier_redeclaration", "struct_member")
        }

        #[test]
        fn top_level() -> Result<()> {
            run("resolution/identifier_redeclaration", "top_level")
        }

        #[test]
        fn transient_state_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "transient_state_variable",
            )
        }

        #[test]
        fn transitive_default_import() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "transitive_default_import",
            )
        }

        #[test]
        fn try_return_variable() -> Result<()> {
            run("resolution/identifier_redeclaration", "try_return_variable")
        }

        #[test]
        fn user_defined_value_type() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "user_defined_value_type",
            )
        }

        #[test]
        fn variable_vs_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "variable_vs_function",
            )
        }

        #[test]
        fn yul_for_loop_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_for_loop_variable",
            )
        }

        #[test]
        fn yul_function() -> Result<()> {
            run("resolution/identifier_redeclaration", "yul_function")
        }

        #[test]
        fn yul_function_parameter() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_parameter",
            )
        }

        #[test]
        fn yul_function_parameter_shadows_built_in() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_parameter_shadows_built_in",
            )
        }

        #[test]
        fn yul_function_parameter_shadows_local() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_parameter_shadows_local",
            )
        }

        #[test]
        fn yul_function_parameter_shadows_parameter() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_parameter_shadows_parameter",
            )
        }

        #[test]
        fn yul_function_parameter_vs_return() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_parameter_vs_return",
            )
        }

        #[test]
        fn yul_function_return_shadows_built_in() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_return_shadows_built_in",
            )
        }

        #[test]
        fn yul_function_return_shadows_local() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_return_shadows_local",
            )
        }

        #[test]
        fn yul_function_return_vs_outer_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_return_vs_outer_variable",
            )
        }

        #[test]
        fn yul_function_shadows_built_in() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_shadows_built_in",
            )
        }

        #[test]
        fn yul_function_shadows_function_with_state_access() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_shadows_function_with_state_access",
            )
        }

        #[test]
        fn yul_function_shadows_solidity() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_shadows_solidity",
            )
        }

        #[test]
        fn yul_function_signature_shadows_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_signature_shadows_function",
            )
        }

        #[test]
        fn yul_function_signature_shadows_state_var() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_signature_shadows_state_var",
            )
        }

        #[test]
        fn yul_function_vs_subscope_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_vs_subscope_function",
            )
        }

        #[test]
        fn yul_function_vs_subscope_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_function_vs_subscope_variable",
            )
        }

        #[test]
        fn yul_multi_variable_declaration() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_multi_variable_declaration",
            )
        }

        #[test]
        fn yul_nested_function_redefinition() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_nested_function_redefinition",
            )
        }

        #[test]
        fn yul_variable() -> Result<()> {
            run("resolution/identifier_redeclaration", "yul_variable")
        }

        #[test]
        fn yul_variable_nested_block() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_variable_nested_block",
            )
        }

        #[test]
        fn yul_variable_shadows_state_variable() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_variable_shadows_state_variable",
            )
        }

        #[test]
        fn yul_variable_vs_enclosing_yul_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_variable_vs_enclosing_yul_function",
            )
        }

        #[test]
        fn yul_variable_vs_yul_function() -> Result<()> {
            run(
                "resolution/identifier_redeclaration",
                "yul_variable_vs_yul_function",
            )
        }
    }

    mod imported_declaration_not_found {
        use super::*;

        #[test]
        fn aliased_symbol() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "aliased_symbol",
            )
        }

        #[test]
        fn chained_deconstruction() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "chained_deconstruction",
            )
        }

        #[test]
        fn dead_end_chain() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "dead_end_chain",
            )
        }

        #[test]
        fn missing_symbol() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "missing_symbol",
            )
        }

        #[test]
        fn mutual_imports() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "mutual_imports",
            )
        }

        #[test]
        fn unresolved_file() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "unresolved_file",
            )
        }

        #[test]
        fn via_default_import() -> Result<()> {
            run(
                "resolution/imported_declaration_not_found",
                "via_default_import",
            )
        }
    }

    mod incompatible_built_in_target {
        use super::*;

        #[test]
        fn address_codehash_pre_constantinople() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "address_codehash_pre_constantinople",
            )
        }

        #[test]
        fn address_staticcall_pre_byzantium() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "address_staticcall_pre_byzantium",
            )
        }

        #[test]
        fn blobhash() -> Result<()> {
            run("resolution/incompatible_built_in_target", "blobhash")
        }

        #[test]
        fn blobhash_pre_cancun() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "blobhash_pre_cancun",
            )
        }

        #[test]
        fn block_chainid_pre_istanbul() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "block_chainid_pre_istanbul",
            )
        }

        #[test]
        fn block_difficulty() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "block_difficulty",
            )
        }

        #[test]
        fn block_prevrandao() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "block_prevrandao",
            )
        }

        #[test]
        fn block_prevrandao_pre_paris() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "block_prevrandao_pre_paris",
            )
        }

        #[test]
        fn block_slotnum() -> Result<()> {
            run("resolution/incompatible_built_in_target", "block_slotnum")
        }

        #[test]
        fn block_slotnum_on_amsterdam() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "block_slotnum_on_amsterdam",
            )
        }

        #[test]
        fn yul_difficulty_post_paris() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_difficulty_post_paris",
            )
        }

        #[test]
        fn yul_difficulty_pre_paris() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_difficulty_pre_paris",
            )
        }

        #[test]
        fn yul_returndatasize_pre_byzantium() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_returndatasize_pre_byzantium",
            )
        }

        #[test]
        fn yul_returndatasize_shadowed_by_overloads_pre_byzantium() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_returndatasize_shadowed_by_overloads_pre_byzantium",
            )
        }

        #[test]
        fn yul_returndatasize_shadowed_pre_byzantium() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_returndatasize_shadowed_pre_byzantium",
            )
        }

        #[test]
        fn yul_slotnum() -> Result<()> {
            run("resolution/incompatible_built_in_target", "yul_slotnum")
        }

        #[test]
        fn yul_slotnum_on_amsterdam() -> Result<()> {
            run(
                "resolution/incompatible_built_in_target",
                "yul_slotnum_on_amsterdam",
            )
        }
    }

    mod incompatible_built_in_version {
        use super::*;

        #[test]
        fn event_selector() -> Result<()> {
            run("resolution/incompatible_built_in_version", "event_selector")
        }

        #[test]
        fn now() -> Result<()> {
            run("resolution/incompatible_built_in_version", "now")
        }

        #[test]
        fn sha3() -> Result<()> {
            run("resolution/incompatible_built_in_version", "sha3")
        }

        #[test]
        fn suicide() -> Result<()> {
            run("resolution/incompatible_built_in_version", "suicide")
        }
    }

    mod member_not_found {
        use super::*;

        #[test]
        fn address_on_base_function() -> Result<()> {
            run("resolution/member_not_found", "address_on_base_function")
        }

        #[test]
        fn address_on_bound_library_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "address_on_bound_library_function",
            )
        }

        #[test]
        fn address_on_function_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "address_on_function_of_unrelated_contract",
            )
        }

        #[test]
        fn address_on_internal_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "address_on_internal_function",
            )
        }

        #[test]
        fn address_on_library_function() -> Result<()> {
            run("resolution/member_not_found", "address_on_library_function")
        }

        #[test]
        fn attached_array_with_narrower_elements() -> Result<()> {
            run(
                "resolution/member_not_found",
                "attached_array_with_narrower_elements",
            )
        }

        #[test]
        fn attached_function_via_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "attached_function_via_contract_name",
            )
        }

        #[test]
        fn attached_memory_array_to_storage_parameter() -> Result<()> {
            run(
                "resolution/member_not_found",
                "attached_memory_array_to_storage_parameter",
            )
        }

        #[test]
        fn attached_struct_array_across_locations() -> Result<()> {
            run(
                "resolution/member_not_found",
                "attached_struct_array_across_locations",
            )
        }

        #[test]
        fn bound_calldata_parameter_on_memory_receiver() -> Result<()> {
            run(
                "resolution/member_not_found",
                "bound_calldata_parameter_on_memory_receiver",
            )
        }

        #[test]
        fn bound_storage_parameter_on_memory_receiver() -> Result<()> {
            run(
                "resolution/member_not_found",
                "bound_storage_parameter_on_memory_receiver",
            )
        }

        #[test]
        fn concat_on_bytes_value() -> Result<()> {
            run("resolution/member_not_found", "concat_on_bytes_value")
        }

        #[test]
        fn constant_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "constant_of_unrelated_contract",
            )
        }

        #[test]
        fn constant_of_unrelated_contract_in_storage_layout() -> Result<()> {
            run(
                "resolution/member_not_found",
                "constant_of_unrelated_contract_in_storage_layout",
            )
        }

        #[test]
        fn constant_via_super() -> Result<()> {
            run("resolution/member_not_found", "constant_via_super")
        }

        #[test]
        fn creation_code_on_abstract_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "creation_code_on_abstract_contract",
            )
        }

        #[test]
        fn event_of_unrelated_contract() -> Result<()> {
            run("resolution/member_not_found", "event_of_unrelated_contract")
        }

        #[test]
        fn event_of_unrelated_interface() -> Result<()> {
            run(
                "resolution/member_not_found",
                "event_of_unrelated_interface",
            )
        }

        #[test]
        fn event_via_super() -> Result<()> {
            run("resolution/member_not_found", "event_via_super")
        }

        #[test]
        fn external_function_via_super() -> Result<()> {
            run("resolution/member_not_found", "external_function_via_super")
        }

        #[test]
        fn external_function_via_this_in_library() -> Result<()> {
            run(
                "resolution/member_not_found",
                "external_function_via_this_in_library",
            )
        }

        #[test]
        fn inherited_function_via_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "inherited_function_via_contract_name",
            )
        }

        #[test]
        fn inherited_function_via_interface_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "inherited_function_via_interface_name",
            )
        }

        #[test]
        fn inherited_internal_function_via_this() -> Result<()> {
            run(
                "resolution/member_not_found",
                "inherited_internal_function_via_this",
            )
        }

        #[test]
        fn interface_id_on_concrete_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "interface_id_on_concrete_contract",
            )
        }

        #[test]
        fn internal_function_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "internal_function_of_unrelated_contract",
            )
        }

        #[test]
        fn internal_function_on_contract_instance() -> Result<()> {
            run(
                "resolution/member_not_found",
                "internal_function_on_contract_instance",
            )
        }

        #[test]
        fn internal_function_via_this() -> Result<()> {
            run("resolution/member_not_found", "internal_function_via_this")
        }

        #[test]
        fn internal_state_variable_via_this() -> Result<()> {
            run(
                "resolution/member_not_found",
                "internal_state_variable_via_this",
            )
        }

        #[test]
        fn length_on_calldata_slice() -> Result<()> {
            run("resolution/member_not_found", "length_on_calldata_slice")
        }

        #[test]
        fn member_not_found_via_super() -> Result<()> {
            run("resolution/member_not_found", "member_not_found_via_super")
        }

        #[test]
        fn member_on_error_declaration() -> Result<()> {
            run("resolution/member_not_found", "member_on_error_declaration")
        }

        #[test]
        fn member_on_function_value() -> Result<()> {
            run("resolution/member_not_found", "member_on_function_value")
        }

        #[test]
        fn member_on_uncalled_getter() -> Result<()> {
            run("resolution/member_not_found", "member_on_uncalled_getter")
        }

        #[test]
        fn memory_argument_to_storage_parameter_of_public_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "memory_argument_to_storage_parameter_of_public_function",
            )
        }

        #[test]
        fn min_on_contract_meta_type() -> Result<()> {
            run("resolution/member_not_found", "min_on_contract_meta_type")
        }

        #[test]
        fn missing_function_in_library() -> Result<()> {
            run("resolution/member_not_found", "missing_function_in_library")
        }

        #[test]
        fn missing_member() -> Result<()> {
            run("resolution/member_not_found", "missing_member")
        }

        #[test]
        fn missing_member_in_module() -> Result<()> {
            run("resolution/member_not_found", "missing_member_in_module")
        }

        #[test]
        fn modifier_via_base_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "modifier_via_base_contract_name",
            )
        }

        #[test]
        fn modifier_via_own_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "modifier_via_own_contract_name",
            )
        }

        #[test]
        fn name_on_integer_meta_type() -> Result<()> {
            run("resolution/member_not_found", "name_on_integer_meta_type")
        }

        #[test]
        fn no_overload_accepts() -> Result<()> {
            run("resolution/member_not_found", "no_overload_accepts")
        }

        #[test]
        fn operator_only_attached_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "operator_only_attached_function",
            )
        }

        #[test]
        fn parameter_on_error_instantiation() -> Result<()> {
            run(
                "resolution/member_not_found",
                "parameter_on_error_instantiation",
            )
        }

        #[test]
        fn pop_on_calldata_slice() -> Result<()> {
            run("resolution/member_not_found", "pop_on_calldata_slice")
        }

        #[test]
        fn pop_on_fixed_size_array() -> Result<()> {
            run("resolution/member_not_found", "pop_on_fixed_size_array")
        }

        #[test]
        fn pop_on_memory_array() -> Result<()> {
            run("resolution/member_not_found", "pop_on_memory_array")
        }

        #[test]
        fn pop_on_string() -> Result<()> {
            run("resolution/member_not_found", "pop_on_string")
        }

        #[test]
        fn pop_on_value_type() -> Result<()> {
            run("resolution/member_not_found", "pop_on_value_type")
        }

        #[test]
        fn private_constant_via_own_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_constant_via_own_contract_name",
            )
        }

        #[test]
        fn private_function_via_base_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_function_via_base_contract_name",
            )
        }

        #[test]
        fn private_function_via_own_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_function_via_own_contract_name",
            )
        }

        #[test]
        fn private_function_via_own_library_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_function_via_own_library_name",
            )
        }

        #[test]
        fn private_function_via_this() -> Result<()> {
            run("resolution/member_not_found", "private_function_via_this")
        }

        #[test]
        fn private_function_via_this_in_library() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_function_via_this_in_library",
            )
        }

        #[test]
        fn private_state_variable_via_base_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "private_state_variable_via_base_contract_name",
            )
        }

        #[test]
        fn public_function_via_this_in_library() -> Result<()> {
            run(
                "resolution/member_not_found",
                "public_function_via_this_in_library",
            )
        }

        #[test]
        fn public_getter_and_attached_function_no_match() -> Result<()> {
            run(
                "resolution/member_not_found",
                "public_getter_and_attached_function_no_match",
            )
        }

        #[test]
        fn public_state_variable_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "public_state_variable_of_unrelated_contract",
            )
        }

        #[test]
        fn public_state_variable_via_super() -> Result<()> {
            run(
                "resolution/member_not_found",
                "public_state_variable_via_super",
            )
        }

        #[test]
        fn push_on_memory_array() -> Result<()> {
            run("resolution/member_not_found", "push_on_memory_array")
        }

        #[test]
        fn runtime_code_on_abstract_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "runtime_code_on_abstract_contract",
            )
        }

        #[test]
        fn selector_on_array_literal_base_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_array_literal_base_function",
            )
        }

        #[test]
        fn selector_on_conditional_base_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_conditional_base_function",
            )
        }

        #[test]
        fn selector_on_conditional_library_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_conditional_library_function",
            )
        }

        #[test]
        fn selector_on_error_instantiation() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_error_instantiation",
            )
        }

        #[test]
        fn selector_on_error_instantiation_with_named_arguments() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_error_instantiation_with_named_arguments",
            )
        }

        #[test]
        fn selector_on_event_invocation() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_event_invocation",
            )
        }

        #[test]
        fn selector_on_free_function() -> Result<()> {
            run("resolution/member_not_found", "selector_on_free_function")
        }

        #[test]
        fn selector_on_function_field() -> Result<()> {
            run("resolution/member_not_found", "selector_on_function_field")
        }

        #[test]
        fn selector_on_internal_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_internal_function",
            )
        }

        #[test]
        fn selector_on_own_function_via_contract_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_own_function_via_contract_name",
            )
        }

        #[test]
        fn selector_on_public_function_by_name() -> Result<()> {
            run(
                "resolution/member_not_found",
                "selector_on_public_function_by_name",
            )
        }

        #[test]
        fn state_variable_of_contract_in_free_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "state_variable_of_contract_in_free_function",
            )
        }

        #[test]
        fn state_variable_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "state_variable_of_unrelated_contract",
            )
        }

        #[test]
        fn state_variable_via_super() -> Result<()> {
            run("resolution/member_not_found", "state_variable_via_super")
        }

        #[test]
        fn state_variable_without_getter() -> Result<()> {
            run(
                "resolution/member_not_found",
                "state_variable_without_getter",
            )
        }

        #[test]
        fn string_length() -> Result<()> {
            run("resolution/member_not_found", "string_length")
        }

        #[test]
        fn string_literal_length() -> Result<()> {
            run("resolution/member_not_found", "string_literal_length")
        }

        #[test]
        fn super_public_overload() -> Result<()> {
            run("resolution/member_not_found", "super_public_overload")
        }

        #[test]
        fn transfer_on_decoded_address() -> Result<()> {
            run("resolution/member_not_found", "transfer_on_decoded_address")
        }

        #[test]
        fn transfer_on_decoded_address_array_element() -> Result<()> {
            run(
                "resolution/member_not_found",
                "transfer_on_decoded_address_array_element",
            )
        }

        #[test]
        fn unimplemented_function_via_super() -> Result<()> {
            run(
                "resolution/member_not_found",
                "unimplemented_function_via_super",
            )
        }

        #[test]
        fn unimplemented_function_via_super_in_derived() -> Result<()> {
            run(
                "resolution/member_not_found",
                "unimplemented_function_via_super_in_derived",
            )
        }

        #[test]
        fn value_on_built_in_function() -> Result<()> {
            run("resolution/member_not_found", "value_on_built_in_function")
        }

        #[test]
        fn value_on_library_function() -> Result<()> {
            run("resolution/member_not_found", "value_on_library_function")
        }

        #[test]
        fn value_on_new_non_payable_contract() -> Result<()> {
            run(
                "resolution/member_not_found",
                "value_on_new_non_payable_contract",
            )
        }

        #[test]
        fn value_on_non_payable_function() -> Result<()> {
            run(
                "resolution/member_not_found",
                "value_on_non_payable_function",
            )
        }
    }

    mod modifier_not_in_contract_hierarchy {
        use super::*;

        #[test]
        fn base_modifier_qualified() -> Result<()> {
            run(
                "resolution/modifier_not_in_contract_hierarchy",
                "base_modifier_qualified",
            )
        }

        #[test]
        fn library_modifier() -> Result<()> {
            run(
                "resolution/modifier_not_in_contract_hierarchy",
                "library_modifier",
            )
        }

        #[test]
        fn library_own_modifier() -> Result<()> {
            run(
                "resolution/modifier_not_in_contract_hierarchy",
                "library_own_modifier",
            )
        }

        #[test]
        fn sibling_base() -> Result<()> {
            run(
                "resolution/modifier_not_in_contract_hierarchy",
                "sibling_base",
            )
        }

        #[test]
        fn unrelated_contract() -> Result<()> {
            run(
                "resolution/modifier_not_in_contract_hierarchy",
                "unrelated_contract",
            )
        }
    }

    mod namespace_member_not_found {
        use super::*;

        #[test]
        fn emit_event_of_contract_in_free_function() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "emit_event_of_contract_in_free_function",
            )
        }

        #[test]
        fn emit_event_of_unrelated_contract() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "emit_event_of_unrelated_contract",
            )
        }

        #[test]
        fn missing_error_in_nested_path() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "missing_error_in_nested_path",
            )
        }

        #[test]
        fn missing_error_on_interface_type() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "missing_error_on_interface_type",
            )
        }

        #[test]
        fn missing_event_in_module() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "missing_event_in_module",
            )
        }

        #[test]
        fn missing_event_on_contract_type() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "missing_event_on_contract_type",
            )
        }

        #[test]
        fn missing_event_on_library() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "missing_event_on_library",
            )
        }

        #[test]
        fn qualified_modifier_missing_member() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "qualified_modifier_missing_member",
            )
        }

        #[test]
        fn qualified_type_missing_member() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "qualified_type_missing_member",
            )
        }

        #[test]
        fn qualified_type_missing_member_through_alias() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "qualified_type_missing_member_through_alias",
            )
        }

        #[test]
        fn qualified_type_missing_nested_member() -> Result<()> {
            run(
                "resolution/namespace_member_not_found",
                "qualified_type_missing_nested_member",
            )
        }
    }

    mod no_matching_callable_declaration {
        use super::*;

        #[test]
        fn built_in_array_push_dynamic_into_fixed_array() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_dynamic_into_fixed_array",
            )
        }

        #[test]
        fn built_in_array_push_longer_fixed_array() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_longer_fixed_array",
            )
        }

        #[test]
        fn built_in_array_push_mapping_element() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_mapping_element",
            )
        }

        #[test]
        fn built_in_array_push_narrower_array_elements() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_narrower_array_elements",
            )
        }

        #[test]
        fn built_in_array_push_two_arguments() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_two_arguments",
            )
        }

        #[test]
        fn built_in_array_push_value() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_value",
            )
        }

        #[test]
        fn built_in_array_push_wider_array_elements() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_array_push_wider_array_elements",
            )
        }

        #[test]
        fn built_in_bytes_push_value() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_bytes_push_value",
            )
        }

        #[test]
        fn built_in_require_condition() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_require_condition",
            )
        }

        #[test]
        fn built_in_require_error() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_require_error",
            )
        }

        #[test]
        fn built_in_require_reason() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_require_reason",
            )
        }

        #[test]
        fn built_in_require_without_arguments() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_require_without_arguments",
            )
        }

        #[test]
        fn built_in_revert_reason() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_revert_reason",
            )
        }

        #[test]
        fn built_in_revert_two_arguments() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "built_in_revert_two_arguments",
            )
        }

        #[test]
        fn library_function_argument() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "library_function_argument",
            )
        }

        #[test]
        fn library_public_overload_called_internally() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "library_public_overload_called_internally",
            )
        }

        #[test]
        fn named_arguments_incompatible_types() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "named_arguments_incompatible_types",
            )
        }

        #[test]
        fn named_arguments_unknown_name() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "named_arguments_unknown_name",
            )
        }

        #[test]
        fn overloaded_event() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "overloaded_event",
            )
        }

        #[test]
        fn positional_arguments() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "positional_arguments",
            )
        }

        #[test]
        fn public_overload_called_internally() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "public_overload_called_internally",
            )
        }

        #[test]
        fn string_literal_to_calldata_internal() -> Result<()> {
            run(
                "resolution/no_matching_callable_declaration",
                "string_literal_to_calldata_internal",
            )
        }
    }

    mod override_not_a_contract {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("resolution/override_not_a_contract", "function")
        }

        #[test]
        fn struct_definition() -> Result<()> {
            run("resolution/override_not_a_contract", "struct_definition")
        }
    }

    mod using_clause_function_not_free_or_library {
        use super::*;

        #[test]
        fn contract_member_function() -> Result<()> {
            run(
                "resolution/using_clause_function_not_free_or_library",
                "contract_member_function",
            )
        }

        #[test]
        fn contract_member_function_called() -> Result<()> {
            run(
                "resolution/using_clause_function_not_free_or_library",
                "contract_member_function_called",
            )
        }

        #[test]
        fn free_and_library_function() -> Result<()> {
            run(
                "resolution/using_clause_function_not_free_or_library",
                "free_and_library_function",
            )
        }
    }

    mod using_clause_not_function {
        use super::*;

        #[test]
        fn contract_under_wildcard() -> Result<()> {
            run(
                "resolution/using_clause_not_function",
                "contract_under_wildcard",
            )
        }

        #[test]
        fn error() -> Result<()> {
            run("resolution/using_clause_not_function", "error")
        }

        #[test]
        fn event() -> Result<()> {
            run("resolution/using_clause_not_function", "event")
        }

        #[test]
        fn event_as_operator() -> Result<()> {
            run("resolution/using_clause_not_function", "event_as_operator")
        }

        #[test]
        fn imported_alias() -> Result<()> {
            run("resolution/using_clause_not_function", "imported_alias")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("resolution/using_clause_not_function", "state_variable")
        }
    }

    mod using_clause_not_library {
        use super::*;

        #[test]
        fn contract() -> Result<()> {
            run("resolution/using_clause_not_library", "contract")
        }

        #[test]
        fn contract_for_all_types() -> Result<()> {
            run(
                "resolution/using_clause_not_library",
                "contract_for_all_types",
            )
        }

        #[test]
        fn contract_for_undeclared_type() -> Result<()> {
            run(
                "resolution/using_clause_not_library",
                "contract_for_undeclared_type",
            )
        }

        #[test]
        fn function_without_braces() -> Result<()> {
            run(
                "resolution/using_clause_not_library",
                "function_without_braces",
            )
        }

        #[test]
        fn library() -> Result<()> {
            run("resolution/using_clause_not_library", "library")
        }

        #[test]
        fn library_forward_reference() -> Result<()> {
            run(
                "resolution/using_clause_not_library",
                "library_forward_reference",
            )
        }
    }
}

mod runner {
    use super::*;

    #[test]
    fn diagnostic_ending_inside_a_character() -> Result<()> {
        run("runner", "diagnostic_ending_inside_a_character")
    }

    #[test]
    fn diagnostic_without_source_span() -> Result<()> {
        run("runner", "diagnostic_without_source_span")
    }
}

mod semantic {
    use super::*;

    mod assembly_constants {
        use super::*;

        #[test]
        fn address_literal() -> Result<()> {
            run("semantic/assembly_constants", "address_literal")
        }

        #[test]
        fn alias_chain() -> Result<()> {
            run("semantic/assembly_constants", "alias_chain")
        }

        #[test]
        fn alias_chain_through_public() -> Result<()> {
            run("semantic/assembly_constants", "alias_chain_through_public")
        }

        #[test]
        fn alias_to_uninitialized() -> Result<()> {
            run("semantic/assembly_constants", "alias_to_uninitialized")
        }

        #[test]
        fn alias_to_unsupported() -> Result<()> {
            run("semantic/assembly_constants", "alias_to_unsupported")
        }

        #[test]
        fn assign_multi() -> Result<()> {
            run("semantic/assembly_constants", "assign_multi")
        }

        #[test]
        fn assign_to_constant() -> Result<()> {
            run("semantic/assembly_constants", "assign_to_constant")
        }

        #[test]
        fn assign_to_constant_slot() -> Result<()> {
            run("semantic/assembly_constants", "assign_to_constant_slot")
        }

        #[test]
        fn backward_computed_constant() -> Result<()> {
            run("semantic/assembly_constants", "backward_computed_constant")
        }

        #[test]
        fn bool_literal() -> Result<()> {
            run("semantic/assembly_constants", "bool_literal")
        }

        #[test]
        fn broken_chain() -> Result<()> {
            run("semantic/assembly_constants", "broken_chain")
        }

        #[test]
        fn bytes32_string_literal() -> Result<()> {
            run("semantic/assembly_constants", "bytes32_string_literal")
        }

        mod circular {
            use super::*;

            #[test]
            fn alias_assign() -> Result<()> {
                run("semantic/assembly_constants/circular", "alias_assign")
            }

            #[test]
            fn alias_read() -> Result<()> {
                run("semantic/assembly_constants/circular", "alias_read")
            }

            #[test]
            fn alias_slot() -> Result<()> {
                run("semantic/assembly_constants/circular", "alias_slot")
            }
        }

        #[test]
        fn comparison_of_literals() -> Result<()> {
            run("semantic/assembly_constants", "comparison_of_literals")
        }

        #[test]
        fn constant_plus_constant() -> Result<()> {
            run("semantic/assembly_constants", "constant_plus_constant")
        }

        #[test]
        fn dynamic_bytes_constant() -> Result<()> {
            run("semantic/assembly_constants", "dynamic_bytes_constant")
        }

        #[test]
        fn enum_constant() -> Result<()> {
            run("semantic/assembly_constants", "enum_constant")
        }

        #[test]
        fn ether_unit() -> Result<()> {
            run("semantic/assembly_constants", "ether_unit")
        }

        #[test]
        fn forward_computed_constant() -> Result<()> {
            run("semantic/assembly_constants", "forward_computed_constant")
        }

        #[test]
        fn forward_root_only() -> Result<()> {
            run("semantic/assembly_constants", "forward_root_only")
        }

        #[test]
        fn forward_unsupported_value() -> Result<()> {
            run("semantic/assembly_constants", "forward_unsupported_value")
        }

        #[test]
        fn hex_literal() -> Result<()> {
            run("semantic/assembly_constants", "hex_literal")
        }

        #[test]
        fn imported_constant() -> Result<()> {
            run("semantic/assembly_constants", "imported_constant")
        }

        #[test]
        fn imported_forward_cycle() -> Result<()> {
            run("semantic/assembly_constants", "imported_forward_cycle")
        }

        #[test]
        fn length_suffix_on_number_constant() -> Result<()> {
            run(
                "semantic/assembly_constants",
                "length_suffix_on_number_constant",
            )
        }

        #[test]
        fn module_member_alias() -> Result<()> {
            run("semantic/assembly_constants", "module_member_alias")
        }

        #[test]
        fn negative_literal() -> Result<()> {
            run("semantic/assembly_constants", "negative_literal")
        }

        #[test]
        fn number_literal() -> Result<()> {
            run("semantic/assembly_constants", "number_literal")
        }

        #[test]
        fn offset_suffix_public_constant() -> Result<()> {
            run(
                "semantic/assembly_constants",
                "offset_suffix_public_constant",
            )
        }

        #[test]
        fn parenthesized_address_literal() -> Result<()> {
            run(
                "semantic/assembly_constants",
                "parenthesized_address_literal",
            )
        }

        #[test]
        fn parenthesized_literal() -> Result<()> {
            run("semantic/assembly_constants", "parenthesized_literal")
        }

        #[test]
        fn parenthesized_string_literal() -> Result<()> {
            run(
                "semantic/assembly_constants",
                "parenthesized_string_literal",
            )
        }

        #[test]
        fn public_constant_read() -> Result<()> {
            run("semantic/assembly_constants", "public_constant_read")
        }

        #[test]
        fn rational_arithmetic() -> Result<()> {
            run("semantic/assembly_constants", "rational_arithmetic")
        }

        #[test]
        fn shadowed_by_yul_local() -> Result<()> {
            run("semantic/assembly_constants", "shadowed_by_yul_local")
        }

        #[test]
        fn slot_suffix() -> Result<()> {
            run("semantic/assembly_constants", "slot_suffix")
        }

        #[test]
        fn string_constant() -> Result<()> {
            run("semantic/assembly_constants", "string_constant")
        }

        #[test]
        fn type_max() -> Result<()> {
            run("semantic/assembly_constants", "type_max")
        }

        #[test]
        fn typed_arithmetic() -> Result<()> {
            run("semantic/assembly_constants", "typed_arithmetic")
        }

        #[test]
        fn uninitialized_assignment() -> Result<()> {
            run("semantic/assembly_constants", "uninitialized_assignment")
        }
    }

    mod assembly_references {
        use super::*;

        #[test]
        fn assign_to_contract() -> Result<()> {
            run("semantic/assembly_references", "assign_to_contract")
        }

        #[test]
        fn assign_to_function() -> Result<()> {
            run("semantic/assembly_references", "assign_to_function")
        }

        #[test]
        fn assign_to_library() -> Result<()> {
            run("semantic/assembly_references", "assign_to_library")
        }

        #[test]
        fn blobhash_suffix() -> Result<()> {
            run("semantic/assembly_references", "blobhash_suffix")
        }

        #[test]
        fn blobhash_suffix_pre_cancun() -> Result<()> {
            run("semantic/assembly_references", "blobhash_suffix_pre_cancun")
        }

        #[test]
        fn calldata_array_read() -> Result<()> {
            run("semantic/assembly_references", "calldata_array_read")
        }

        #[test]
        fn calldata_array_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "calldata_array_slot_suffix")
        }

        #[test]
        fn calldata_bytes_read() -> Result<()> {
            run("semantic/assembly_references", "calldata_bytes_read")
        }

        #[test]
        fn calldata_bytes_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "calldata_bytes_slot_suffix")
        }

        #[test]
        fn calldata_offset_length_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_offset_length_assignment",
            )
        }

        #[test]
        fn calldata_offset_length_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_offset_length_read",
            )
        }

        #[test]
        fn calldata_slice_variable() -> Result<()> {
            run("semantic/assembly_references", "calldata_slice_variable")
        }

        #[test]
        fn calldata_slice_variable_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_slice_variable_read",
            )
        }

        #[test]
        fn calldata_slice_variable_slot_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_slice_variable_slot_suffix",
            )
        }

        #[test]
        fn calldata_string_read() -> Result<()> {
            run("semantic/assembly_references", "calldata_string_read")
        }

        #[test]
        fn calldata_string_slot_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_string_slot_suffix",
            )
        }

        #[test]
        fn calldata_struct_offset_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "calldata_struct_offset_suffix",
            )
        }

        #[test]
        fn calldata_struct_read() -> Result<()> {
            run("semantic/assembly_references", "calldata_struct_read")
        }

        #[test]
        fn contract_read() -> Result<()> {
            run("semantic/assembly_references", "contract_read")
        }

        #[test]
        fn contract_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "contract_slot_suffix")
        }

        #[test]
        fn contract_typed_local_read() -> Result<()> {
            run("semantic/assembly_references", "contract_typed_local_read")
        }

        #[test]
        fn enum_member_path() -> Result<()> {
            run("semantic/assembly_references", "enum_member_path")
        }

        #[test]
        fn enum_read() -> Result<()> {
            run("semantic/assembly_references", "enum_read")
        }

        #[test]
        fn erc7201_suffix() -> Result<()> {
            run("semantic/assembly_references", "erc7201_suffix")
        }

        #[test]
        fn event_read() -> Result<()> {
            run("semantic/assembly_references", "event_read")
        }

        #[test]
        fn external_function_parameter_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "external_function_parameter_read",
            )
        }

        #[test]
        fn external_function_pointer_offset_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "external_function_pointer_offset_suffix",
            )
        }

        #[test]
        fn external_function_pointer_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "external_function_pointer_read",
            )
        }

        #[test]
        fn external_function_pointer_selector_address() -> Result<()> {
            run(
                "semantic/assembly_references",
                "external_function_pointer_selector_address",
            )
        }

        #[test]
        fn extra_path_items() -> Result<()> {
            run("semantic/assembly_references", "extra_path_items")
        }

        #[test]
        fn extra_path_items_with_bad_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "extra_path_items_with_bad_suffix",
            )
        }

        #[test]
        fn free_function_read() -> Result<()> {
            run("semantic/assembly_references", "free_function_read")
        }

        #[test]
        fn function_read() -> Result<()> {
            run("semantic/assembly_references", "function_read")
        }

        #[test]
        fn function_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "function_slot_suffix")
        }

        #[test]
        fn global_function_suffix() -> Result<()> {
            run("semantic/assembly_references", "global_function_suffix")
        }

        #[test]
        fn global_function_suffix_call() -> Result<()> {
            run(
                "semantic/assembly_references",
                "global_function_suffix_call",
            )
        }

        #[test]
        fn immutable_assignment() -> Result<()> {
            run("semantic/assembly_references", "immutable_assignment")
        }

        #[test]
        fn immutable_read() -> Result<()> {
            run("semantic/assembly_references", "immutable_read")
        }

        #[test]
        fn immutable_slot_assignment() -> Result<()> {
            run("semantic/assembly_references", "immutable_slot_assignment")
        }

        #[test]
        fn immutable_slot_read() -> Result<()> {
            run("semantic/assembly_references", "immutable_slot_read")
        }

        #[test]
        fn import_alias_member_path() -> Result<()> {
            run("semantic/assembly_references", "import_alias_member_path")
        }

        #[test]
        fn import_alias_read() -> Result<()> {
            run("semantic/assembly_references", "import_alias_read")
        }

        #[test]
        fn imported_library_read() -> Result<()> {
            run("semantic/assembly_references", "imported_library_read")
        }

        #[test]
        fn interface_read() -> Result<()> {
            run("semantic/assembly_references", "interface_read")
        }

        #[test]
        fn internal_function_pointer_address_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "internal_function_pointer_address_suffix",
            )
        }

        #[test]
        fn internal_function_pointer_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "internal_function_pointer_read",
            )
        }

        #[test]
        fn internal_function_pointer_selector_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "internal_function_pointer_selector_suffix",
            )
        }

        #[test]
        fn library_read() -> Result<()> {
            run("semantic/assembly_references", "library_read")
        }

        #[test]
        fn library_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "library_slot_suffix")
        }

        #[test]
        fn local_value_read_and_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "local_value_read_and_assignment",
            )
        }

        #[test]
        fn magic_variable_suffix() -> Result<()> {
            run("semantic/assembly_references", "magic_variable_suffix")
        }

        #[test]
        fn magic_variable_suffix_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "magic_variable_suffix_assignment",
            )
        }

        #[test]
        fn mapping_pointer_read() -> Result<()> {
            run("semantic/assembly_references", "mapping_pointer_read")
        }

        #[test]
        fn mapping_slot_read() -> Result<()> {
            run("semantic/assembly_references", "mapping_slot_read")
        }

        #[test]
        fn memory_array_read() -> Result<()> {
            run("semantic/assembly_references", "memory_array_read")
        }

        #[test]
        fn memory_array_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "memory_array_slot_suffix")
        }

        #[test]
        fn memory_struct_read() -> Result<()> {
            run("semantic/assembly_references", "memory_struct_read")
        }

        #[test]
        fn modifier_read() -> Result<()> {
            run("semantic/assembly_references", "modifier_read")
        }

        #[test]
        fn overloaded_global_suffix() -> Result<()> {
            run("semantic/assembly_references", "overloaded_global_suffix")
        }

        #[test]
        fn removed_global_suffix() -> Result<()> {
            run("semantic/assembly_references", "removed_global_suffix")
        }

        #[test]
        fn return_parameter_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "return_parameter_assignment",
            )
        }

        #[test]
        fn shadowed_global_suffix() -> Result<()> {
            run("semantic/assembly_references", "shadowed_global_suffix")
        }

        #[test]
        fn state_variable_assignment() -> Result<()> {
            run("semantic/assembly_references", "state_variable_assignment")
        }

        #[test]
        fn state_variable_in_modifier() -> Result<()> {
            run("semantic/assembly_references", "state_variable_in_modifier")
        }

        #[test]
        fn state_variable_length_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "state_variable_length_suffix",
            )
        }

        #[test]
        fn state_variable_offset_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "state_variable_offset_assignment",
            )
        }

        #[test]
        fn state_variable_read() -> Result<()> {
            run("semantic/assembly_references", "state_variable_read")
        }

        #[test]
        fn state_variable_slot_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "state_variable_slot_assignment",
            )
        }

        #[test]
        fn state_variable_slot_offset_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "state_variable_slot_offset_read",
            )
        }

        #[test]
        fn static_calldata_array_length_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "static_calldata_array_length_suffix",
            )
        }

        #[test]
        fn static_calldata_array_read() -> Result<()> {
            run("semantic/assembly_references", "static_calldata_array_read")
        }

        #[test]
        fn storage_parameter_length_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_parameter_length_suffix",
            )
        }

        #[test]
        fn storage_parameter_read() -> Result<()> {
            run("semantic/assembly_references", "storage_parameter_read")
        }

        #[test]
        fn storage_parameter_slot_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_parameter_slot_read",
            )
        }

        #[test]
        fn storage_pointer_length_suffix() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_pointer_length_suffix",
            )
        }

        #[test]
        fn storage_pointer_offset_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_pointer_offset_assignment",
            )
        }

        #[test]
        fn storage_pointer_read() -> Result<()> {
            run("semantic/assembly_references", "storage_pointer_read")
        }

        #[test]
        fn storage_pointer_slot_assignment() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_pointer_slot_assignment",
            )
        }

        #[test]
        fn storage_pointer_slot_offset_read() -> Result<()> {
            run(
                "semantic/assembly_references",
                "storage_pointer_slot_offset_read",
            )
        }

        #[test]
        fn struct_read() -> Result<()> {
            run("semantic/assembly_references", "struct_read")
        }

        #[test]
        fn unresolved_type() -> Result<()> {
            run("semantic/assembly_references", "unresolved_type")
        }

        #[test]
        fn value_local_slot_suffix() -> Result<()> {
            run("semantic/assembly_references", "value_local_slot_suffix")
        }
    }

    mod base_constructor_call_without_parentheses {
        use super::*;

        #[test]
        fn constructor_with_parameters() -> Result<()> {
            run(
                "semantic/base_constructor_call_without_parentheses",
                "constructor_with_parameters",
            )
        }

        #[test]
        fn constructor_without_parameters() -> Result<()> {
            run(
                "semantic/base_constructor_call_without_parentheses",
                "constructor_without_parameters",
            )
        }

        #[test]
        fn interface() -> Result<()> {
            run(
                "semantic/base_constructor_call_without_parentheses",
                "interface",
            )
        }

        #[test]
        fn without_constructor() -> Result<()> {
            run(
                "semantic/base_constructor_call_without_parentheses",
                "without_constructor",
            )
        }
    }

    mod bytecode_cycles {
        use super::*;

        #[test]
        fn abstract_contract_reaching_cycle() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "abstract_contract_reaching_cycle",
            )
        }

        #[test]
        fn attached_function_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "attached_function_cycle")
        }

        #[test]
        fn attached_function_on_contract_value() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "attached_function_on_contract_value",
            )
        }

        #[test]
        fn base_constructor_and_derived_initializer() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "base_constructor_and_derived_initializer",
            )
        }

        #[test]
        fn base_constructor_arguments() -> Result<()> {
            run("semantic/bytecode_cycles", "base_constructor_arguments")
        }

        #[test]
        fn base_constructor_modifier_arguments() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "base_constructor_modifier_arguments",
            )
        }

        #[test]
        fn chain_reaching_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "chain_reaching_cycle")
        }

        #[test]
        fn constant_getter_override_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "constant_getter_override_cycle")
        }

        #[test]
        fn constant_value_attribution() -> Result<()> {
            run("semantic/bytecode_cycles", "constant_value_attribution")
        }

        #[test]
        fn creation_code_of_base() -> Result<()> {
            run("semantic/bytecode_cycles", "creation_code_of_base")
        }

        #[test]
        fn creation_code_of_self_and_base() -> Result<()> {
            run("semantic/bytecode_cycles", "creation_code_of_self_and_base")
        }

        #[test]
        fn diamond_super_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "diamond_super_cycle")
        }

        #[test]
        fn external_call_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "external_call_no_cycle")
        }

        #[test]
        fn free_function_call_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "free_function_call_cycle")
        }

        #[test]
        fn function_and_fallback_attribution() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "function_and_fallback_attribution",
            )
        }

        #[test]
        fn function_pointer_reference() -> Result<()> {
            run("semantic/bytecode_cycles", "function_pointer_reference")
        }

        #[test]
        fn getter_override_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "getter_override_no_cycle")
        }

        #[test]
        fn import_alias_constant_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "import_alias_constant_cycle")
        }

        #[test]
        fn import_alias_function_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "import_alias_function_cycle")
        }

        #[test]
        fn imported_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "imported_cycle")
        }

        #[test]
        fn inherited_entry_point_attribution() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "inherited_entry_point_attribution",
            )
        }

        #[test]
        fn inherited_public_constant_getter() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "inherited_public_constant_getter",
            )
        }

        #[test]
        fn inherited_shared_site() -> Result<()> {
            run("semantic/bytecode_cycles", "inherited_shared_site")
        }

        #[test]
        fn internal_library_call_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "internal_library_call_cycle")
        }

        #[test]
        fn library_creation_code_of_self() -> Result<()> {
            run("semantic/bytecode_cycles", "library_creation_code_of_self")
        }

        #[test]
        fn library_public_constant_getter() -> Result<()> {
            run("semantic/bytecode_cycles", "library_public_constant_getter")
        }

        #[test]
        fn member_access_constant_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "member_access_constant_cycle")
        }

        #[test]
        fn member_access_public_constant_cycle() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "member_access_public_constant_cycle",
            )
        }

        #[test]
        fn modifier_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "modifier_cycle")
        }

        #[test]
        fn modifier_invocation_arguments() -> Result<()> {
            run("semantic/bytecode_cycles", "modifier_invocation_arguments")
        }

        #[test]
        fn mutual_state_variables() -> Result<()> {
            run("semantic/bytecode_cycles", "mutual_state_variables")
        }

        #[test]
        fn new_in_constructor() -> Result<()> {
            run("semantic/bytecode_cycles", "new_in_constructor")
        }

        #[test]
        fn private_library_function_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "private_library_function_cycle")
        }

        #[test]
        fn public_constant_getter() -> Result<()> {
            run("semantic/bytecode_cycles", "public_constant_getter")
        }

        #[test]
        fn public_constant_getter_of_self() -> Result<()> {
            run("semantic/bytecode_cycles", "public_constant_getter_of_self")
        }

        #[test]
        fn public_library_call_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "public_library_call_no_cycle")
        }

        #[test]
        fn qualified_modifier_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "qualified_modifier_cycle")
        }

        #[test]
        fn qualified_modifier_override_no_cycle() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "qualified_modifier_override_no_cycle",
            )
        }

        #[test]
        fn receive_and_fallback_attribution() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "receive_and_fallback_attribution",
            )
        }

        #[test]
        fn referenced_constant_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "referenced_constant_cycle")
        }

        #[test]
        fn runtime_code_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "runtime_code_cycle")
        }

        #[test]
        fn selector_access_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "selector_access_no_cycle")
        }

        #[test]
        fn shared_dependency_attribution() -> Result<()> {
            run("semantic/bytecode_cycles", "shared_dependency_attribution")
        }

        #[test]
        fn super_call_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "super_call_cycle")
        }

        #[test]
        fn super_unimplemented_override_cycle() -> Result<()> {
            run(
                "semantic/bytecode_cycles",
                "super_unimplemented_override_cycle",
            )
        }

        #[test]
        fn three_contract_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "three_contract_cycle")
        }

        #[test]
        fn unreferenced_constant_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "unreferenced_constant_no_cycle")
        }

        #[test]
        fn unused_overload_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "unused_overload_no_cycle")
        }

        #[test]
        fn user_defined_operator_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "user_defined_operator_cycle")
        }

        #[test]
        fn validator_exhausted() -> Result<()> {
            run("semantic/bytecode_cycles", "validator_exhausted")
        }

        #[test]
        fn virtual_override_no_cycle() -> Result<()> {
            run("semantic/bytecode_cycles", "virtual_override_no_cycle")
        }
    }

    mod constant_cycles {
        use super::*;

        mod array_size {
            use super::*;

            #[test]
            fn cyclic() -> Result<()> {
                run("semantic/constant_cycles/array_size", "cyclic")
            }

            #[test]
            fn evaluation_depth_exceeded() -> Result<()> {
                run(
                    "semantic/constant_cycles/array_size",
                    "evaluation_depth_exceeded",
                )
            }
        }

        mod constants {
            use super::*;

            #[test]
            fn approach_declared_first_exceeds_depth_limit_a1_b1() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "approach_declared_first_exceeds_depth_limit_a1_b1",
                )
            }

            #[test]
            fn approach_declared_first_exceeds_depth_limit_b1_a1() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "approach_declared_first_exceeds_depth_limit_b1_a1",
                )
            }

            #[test]
            fn cycle_through_call_arguments() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "cycle_through_call_arguments",
                )
            }

            #[test]
            fn dependency_depth_boundary() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "dependency_depth_boundary",
                )
            }

            #[test]
            fn dependency_depth_exceeded() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "dependency_depth_exceeded",
                )
            }

            #[test]
            fn imported_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "imported_cycle")
            }

            #[test]
            fn indirect_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "indirect_cycle")
            }

            #[test]
            fn member_access_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "member_access_cycle")
            }

            #[test]
            fn module_member_access_cycle() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "module_member_access_cycle",
                )
            }

            #[test]
            fn parenthesized_member_access_cycle() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "parenthesized_member_access_cycle",
                )
            }

            #[test]
            fn public_mixed_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "public_mixed_cycle")
            }

            #[test]
            fn public_self_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "public_self_cycle")
            }

            #[test]
            fn qualified_self_reference_cycle() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "qualified_self_reference_cycle",
                )
            }

            #[test]
            fn shared_dependency_past_depth_limit() -> Result<()> {
                run(
                    "semantic/constant_cycles/constants",
                    "shared_dependency_past_depth_limit",
                )
            }

            #[test]
            fn standalone_cycle() -> Result<()> {
                run("semantic/constant_cycles/constants", "standalone_cycle")
            }
        }

        mod storage_base_slot {
            use super::*;

            #[test]
            fn cyclic() -> Result<()> {
                run("semantic/constant_cycles/storage_base_slot", "cyclic")
            }

            #[test]
            fn evaluation_depth_exceeded() -> Result<()> {
                run(
                    "semantic/constant_cycles/storage_base_slot",
                    "evaluation_depth_exceeded",
                )
            }
        }
    }

    mod cyclic_inheritance {
        use super::*;

        #[test]
        fn cross_file() -> Result<()> {
            run("semantic/cyclic_inheritance", "cross_file")
        }

        #[test]
        fn deep() -> Result<()> {
            run("semantic/cyclic_inheritance", "deep")
        }

        #[test]
        fn mutual() -> Result<()> {
            run("semantic/cyclic_inheritance", "mutual")
        }

        #[test]
        fn self_inheritance() -> Result<()> {
            run("semantic/cyclic_inheritance", "self_inheritance")
        }
    }

    mod linearisation_impossible {
        use super::*;

        #[test]
        fn contract() -> Result<()> {
            run("semantic/linearisation_impossible", "contract")
        }

        #[test]
        fn interface() -> Result<()> {
            run("semantic/linearisation_impossible", "interface")
        }
    }

    mod missing_override_specifier {
        use super::*;

        #[test]
        fn contract_base_listed_second() -> Result<()> {
            run(
                "semantic/missing_override_specifier",
                "contract_base_listed_second",
            )
        }

        #[test]
        fn fallback_and_receive() -> Result<()> {
            run(
                "semantic/missing_override_specifier",
                "fallback_and_receive",
            )
        }

        #[test]
        fn function() -> Result<()> {
            run("semantic/missing_override_specifier", "function")
        }

        #[test]
        fn interface_and_contract_base() -> Result<()> {
            run(
                "semantic/missing_override_specifier",
                "interface_and_contract_base",
            )
        }

        #[test]
        fn interface_function() -> Result<()> {
            run("semantic/missing_override_specifier", "interface_function")
        }

        #[test]
        fn modifier() -> Result<()> {
            run("semantic/missing_override_specifier", "modifier")
        }

        #[test]
        fn public_state_variable() -> Result<()> {
            run(
                "semantic/missing_override_specifier",
                "public_state_variable",
            )
        }

        #[test]
        fn public_state_variable_over_internal_function() -> Result<()> {
            run(
                "semantic/missing_override_specifier",
                "public_state_variable_over_internal_function",
            )
        }
    }

    #[test]
    fn override_changes_modifier_signature() -> Result<()> {
        run("semantic", "override_changes_modifier_signature")
    }

    mod override_changes_state_mutability {
        use super::*;

        #[test]
        fn nonpayable_to_payable() -> Result<()> {
            run(
                "semantic/override_changes_state_mutability",
                "nonpayable_to_payable",
            )
        }

        #[test]
        fn payable_to_nonpayable() -> Result<()> {
            run(
                "semantic/override_changes_state_mutability",
                "payable_to_nonpayable",
            )
        }

        #[test]
        fn public_state_variable() -> Result<()> {
            run(
                "semantic/override_changes_state_mutability",
                "public_state_variable",
            )
        }

        #[test]
        fn stricter_allowed() -> Result<()> {
            run(
                "semantic/override_changes_state_mutability",
                "stricter_allowed",
            )
        }

        #[test]
        fn view_to_nonpayable() -> Result<()> {
            run(
                "semantic/override_changes_state_mutability",
                "view_to_nonpayable",
            )
        }
    }

    mod override_parameter_location_differs {
        use super::*;

        #[test]
        fn external_function() -> Result<()> {
            run(
                "semantic/override_parameter_location_differs",
                "external_function",
            )
        }

        #[test]
        fn internal_function() -> Result<()> {
            run(
                "semantic/override_parameter_location_differs",
                "internal_function",
            )
        }
    }

    #[test]
    fn override_return_location_differs() -> Result<()> {
        run("semantic", "override_return_location_differs")
    }

    mod override_return_types_differ {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("semantic/override_return_types_differ", "function")
        }

        #[test]
        fn interface_function() -> Result<()> {
            run(
                "semantic/override_return_types_differ",
                "interface_function",
            )
        }

        #[test]
        fn public_state_variable() -> Result<()> {
            run(
                "semantic/override_return_types_differ",
                "public_state_variable",
            )
        }
    }

    mod override_visibility_differs {
        use super::*;

        #[test]
        fn external_to_public() -> Result<()> {
            run("semantic/override_visibility_differs", "external_to_public")
        }

        #[test]
        fn internal_to_public() -> Result<()> {
            run("semantic/override_visibility_differs", "internal_to_public")
        }

        #[test]
        fn public_base_listed_second() -> Result<()> {
            run(
                "semantic/override_visibility_differs",
                "public_base_listed_second",
            )
        }

        #[test]
        fn public_to_external() -> Result<()> {
            run("semantic/override_visibility_differs", "public_to_external")
        }
    }

    mod overriding_non_virtual_member {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("semantic/overriding_non_virtual_member", "function")
        }

        #[test]
        fn modifier() -> Result<()> {
            run("semantic/overriding_non_virtual_member", "modifier")
        }

        #[test]
        fn modifier_base_listed_first() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "modifier_base_listed_first",
            )
        }

        #[test]
        fn modifier_base_listed_second() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "modifier_base_listed_second",
            )
        }

        #[test]
        fn modifier_without_specifiers() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "modifier_without_specifiers",
            )
        }

        #[test]
        fn non_virtual_base_listed_first() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "non_virtual_base_listed_first",
            )
        }

        #[test]
        fn non_virtual_base_listed_second() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "non_virtual_base_listed_second",
            )
        }

        #[test]
        fn public_state_variable() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "public_state_variable",
            )
        }

        #[test]
        fn through_second_base() -> Result<()> {
            run(
                "semantic/overriding_non_virtual_member",
                "through_second_base",
            )
        }
    }

    mod overriding_public_state_variable {
        use super::*;

        #[test]
        fn function_overrides_variable() -> Result<()> {
            run(
                "semantic/overriding_public_state_variable",
                "function_overrides_variable",
            )
        }

        #[test]
        fn variable_overrides_variable() -> Result<()> {
            run(
                "semantic/overriding_public_state_variable",
                "variable_overrides_variable",
            )
        }
    }

    mod public_state_variable_overrides_non_external {
        use super::*;

        #[test]
        fn internal_function() -> Result<()> {
            run(
                "semantic/public_state_variable_overrides_non_external",
                "internal_function",
            )
        }

        #[test]
        fn public_function() -> Result<()> {
            run(
                "semantic/public_state_variable_overrides_non_external",
                "public_function",
            )
        }
    }

    mod recursive_structs {
        use super::*;

        #[test]
        fn cycle_feeds_deep_chain() -> Result<()> {
            run("semantic/recursive_structs", "cycle_feeds_deep_chain")
        }

        #[test]
        fn depth_exhausted() -> Result<()> {
            run("semantic/recursive_structs", "depth_exhausted")
        }

        #[test]
        fn direct() -> Result<()> {
            run("semantic/recursive_structs", "direct")
        }

        #[test]
        fn direct_dynamic_array() -> Result<()> {
            run("semantic/recursive_structs", "direct_dynamic_array")
        }

        #[test]
        fn direct_fixed_array() -> Result<()> {
            run("semantic/recursive_structs", "direct_fixed_array")
        }

        #[test]
        fn file_level() -> Result<()> {
            run("semantic/recursive_structs", "file_level")
        }

        #[test]
        fn indirect() -> Result<()> {
            run("semantic/recursive_structs", "indirect")
        }

        #[test]
        fn indirect_complex() -> Result<()> {
            run("semantic/recursive_structs", "indirect_complex")
        }

        #[test]
        fn indirect_dynamic_array1() -> Result<()> {
            run("semantic/recursive_structs", "indirect_dynamic_array1")
        }

        #[test]
        fn indirect_dynamic_array2() -> Result<()> {
            run("semantic/recursive_structs", "indirect_dynamic_array2")
        }

        #[test]
        fn indirect_dynamic_array3() -> Result<()> {
            run("semantic/recursive_structs", "indirect_dynamic_array3")
        }

        #[test]
        fn indirect_dynamic_multi_array() -> Result<()> {
            run("semantic/recursive_structs", "indirect_dynamic_multi_array")
        }

        #[test]
        fn indirect_fixed_array1() -> Result<()> {
            run("semantic/recursive_structs", "indirect_fixed_array1")
        }

        #[test]
        fn indirect_fixed_array2() -> Result<()> {
            run("semantic/recursive_structs", "indirect_fixed_array2")
        }

        #[test]
        fn indirect_fixed_array3() -> Result<()> {
            run("semantic/recursive_structs", "indirect_fixed_array3")
        }

        #[test]
        fn indirect_fixed_multi_array() -> Result<()> {
            run("semantic/recursive_structs", "indirect_fixed_multi_array")
        }

        #[test]
        fn not_really_recursive() -> Result<()> {
            run("semantic/recursive_structs", "not_really_recursive")
        }

        #[test]
        fn not_really_recursive_array() -> Result<()> {
            run("semantic/recursive_structs", "not_really_recursive_array")
        }

        #[test]
        fn tail_struct() -> Result<()> {
            run("semantic/recursive_structs", "tail_struct")
        }

        #[test]
        fn via_function_type() -> Result<()> {
            run("semantic/recursive_structs", "via_function_type")
        }

        #[test]
        fn via_mapping() -> Result<()> {
            run("semantic/recursive_structs", "via_mapping")
        }
    }

    mod unimplemented_override_of_implemented {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("semantic/unimplemented_override_of_implemented", "function")
        }

        #[test]
        fn modifier() -> Result<()> {
            run("semantic/unimplemented_override_of_implemented", "modifier")
        }

        #[test]
        fn modifier_base_listed_first() -> Result<()> {
            run(
                "semantic/unimplemented_override_of_implemented",
                "modifier_base_listed_first",
            )
        }

        #[test]
        fn modifier_base_listed_second() -> Result<()> {
            run(
                "semantic/unimplemented_override_of_implemented",
                "modifier_base_listed_second",
            )
        }
    }

    mod yul_assignment_count_mismatch {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_assignment_count_mismatch", "accepted")
        }

        #[test]
        fn built_in_without_values() -> Result<()> {
            run(
                "semantic/yul_assignment_count_mismatch",
                "built_in_without_values",
            )
        }

        #[test]
        fn call_with_wrong_argument_count() -> Result<()> {
            run(
                "semantic/yul_assignment_count_mismatch",
                "call_with_wrong_argument_count",
            )
        }

        #[test]
        fn fewer_variables() -> Result<()> {
            run("semantic/yul_assignment_count_mismatch", "fewer_variables")
        }

        #[test]
        fn no_values() -> Result<()> {
            run("semantic/yul_assignment_count_mismatch", "no_values")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_assignment_count_mismatch", "rejected")
        }
    }

    mod yul_assignment_requires_variable {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_assignment_requires_variable", "accepted")
        }

        #[test]
        fn among_several_targets() -> Result<()> {
            run(
                "semantic/yul_assignment_requires_variable",
                "among_several_targets",
            )
        }

        #[test]
        fn assigned_uncalled_function() -> Result<()> {
            run(
                "semantic/yul_assignment_requires_variable",
                "assigned_uncalled_function",
            )
        }

        #[test]
        fn function_declared_later() -> Result<()> {
            run(
                "semantic/yul_assignment_requires_variable",
                "function_declared_later",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_assignment_requires_variable", "rejected")
        }
    }

    mod yul_assignment_target_not_found {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_assignment_target_not_found", "accepted")
        }

        #[test]
        fn outer_variable_in_yul_function() -> Result<()> {
            run(
                "semantic/yul_assignment_target_not_found",
                "outer_variable_in_yul_function",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_assignment_target_not_found", "rejected")
        }
    }

    mod yul_assignment_to_built_in {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_assignment_to_built_in", "accepted")
        }

        #[test]
        fn among_several_targets() -> Result<()> {
            run(
                "semantic/yul_assignment_to_built_in",
                "among_several_targets",
            )
        }

        #[test]
        fn assigned_uncalled_built_in() -> Result<()> {
            run(
                "semantic/yul_assignment_to_built_in",
                "assigned_uncalled_built_in",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_assignment_to_built_in", "rejected")
        }

        #[test]
        fn zero_argument_built_in() -> Result<()> {
            run(
                "semantic/yul_assignment_to_built_in",
                "zero_argument_built_in",
            )
        }
    }

    mod yul_built_in_not_called {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_built_in_not_called", "accepted")
        }

        #[test]
        fn assigned_value() -> Result<()> {
            run("semantic/yul_built_in_not_called", "assigned_value")
        }

        #[test]
        fn call_argument() -> Result<()> {
            run("semantic/yul_built_in_not_called", "call_argument")
        }

        #[test]
        fn if_condition() -> Result<()> {
            run("semantic/yul_built_in_not_called", "if_condition")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_built_in_not_called", "rejected")
        }

        #[test]
        fn zero_argument_built_in() -> Result<()> {
            run("semantic/yul_built_in_not_called", "zero_argument_built_in")
        }
    }

    mod yul_call_to_variable {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_call_to_variable", "accepted")
        }

        #[test]
        fn argument_is_uncalled_function() -> Result<()> {
            run(
                "semantic/yul_call_to_variable",
                "argument_is_uncalled_function",
            )
        }

        #[test]
        fn parameter() -> Result<()> {
            run("semantic/yul_call_to_variable", "parameter")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_call_to_variable", "rejected")
        }

        #[test]
        fn return_variable() -> Result<()> {
            run("semantic/yul_call_to_variable", "return_variable")
        }

        #[test]
        fn with_arguments() -> Result<()> {
            run("semantic/yul_call_to_variable", "with_arguments")
        }
    }

    mod yul_declaration_count_mismatch {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_declaration_count_mismatch", "accepted")
        }

        #[test]
        fn built_in_without_values() -> Result<()> {
            run(
                "semantic/yul_declaration_count_mismatch",
                "built_in_without_values",
            )
        }

        #[test]
        fn call_with_wrong_argument_count() -> Result<()> {
            run(
                "semantic/yul_declaration_count_mismatch",
                "call_with_wrong_argument_count",
            )
        }

        #[test]
        fn fewer_values() -> Result<()> {
            run("semantic/yul_declaration_count_mismatch", "fewer_values")
        }

        #[test]
        fn literal_value() -> Result<()> {
            run("semantic/yul_declaration_count_mismatch", "literal_value")
        }

        #[test]
        fn no_values() -> Result<()> {
            run("semantic/yul_declaration_count_mismatch", "no_values")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_declaration_count_mismatch", "rejected")
        }
    }

    mod yul_duplicate_assignment_target {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_duplicate_assignment_target", "accepted")
        }

        #[test]
        fn not_adjacent() -> Result<()> {
            run("semantic/yul_duplicate_assignment_target", "not_adjacent")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_duplicate_assignment_target", "rejected")
        }

        #[test]
        fn storage_pointer_slot() -> Result<()> {
            run(
                "semantic/yul_duplicate_assignment_target",
                "storage_pointer_slot",
            )
        }

        #[test]
        fn three_times() -> Result<()> {
            run("semantic/yul_duplicate_assignment_target", "three_times")
        }

        #[test]
        fn with_count_mismatch() -> Result<()> {
            run(
                "semantic/yul_duplicate_assignment_target",
                "with_count_mismatch",
            )
        }
    }

    mod yul_expected_single_value {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_expected_single_value", "accepted")
        }

        #[test]
        fn for_condition() -> Result<()> {
            run("semantic/yul_expected_single_value", "for_condition")
        }

        #[test]
        fn if_condition() -> Result<()> {
            run("semantic/yul_expected_single_value", "if_condition")
        }

        #[test]
        fn multi_value_argument() -> Result<()> {
            run("semantic/yul_expected_single_value", "multi_value_argument")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_expected_single_value", "rejected")
        }

        #[test]
        fn statement_conditions_one_value() -> Result<()> {
            run(
                "semantic/yul_expected_single_value",
                "statement_conditions_one_value",
            )
        }

        #[test]
        fn switch_expression() -> Result<()> {
            run("semantic/yul_expected_single_value", "switch_expression")
        }

        #[test]
        fn with_wrong_argument_count() -> Result<()> {
            run(
                "semantic/yul_expected_single_value",
                "with_wrong_argument_count",
            )
        }
    }

    mod yul_fixed_point_access {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_fixed_point_access", "accepted")
        }

        #[test]
        fn assigned_constant() -> Result<()> {
            run("semantic/yul_fixed_point_access", "assigned_constant")
        }

        #[test]
        fn contract_constant() -> Result<()> {
            run("semantic/yul_fixed_point_access", "contract_constant")
        }

        #[test]
        fn file_constant() -> Result<()> {
            run("semantic/yul_fixed_point_access", "file_constant")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_fixed_point_access", "rejected")
        }
    }

    mod yul_function_not_called {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_function_not_called", "accepted")
        }

        #[test]
        fn assigned_value() -> Result<()> {
            run("semantic/yul_function_not_called", "assigned_value")
        }

        #[test]
        fn call_argument() -> Result<()> {
            run("semantic/yul_function_not_called", "call_argument")
        }

        #[test]
        fn declared_later() -> Result<()> {
            run("semantic/yul_function_not_called", "declared_later")
        }

        #[test]
        fn function_with_parameters() -> Result<()> {
            run(
                "semantic/yul_function_not_called",
                "function_with_parameters",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_function_not_called", "rejected")
        }
    }

    mod yul_function_not_found {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_function_not_found", "accepted")
        }

        #[test]
        fn eof_built_in() -> Result<()> {
            run("semantic/yul_function_not_found", "eof_built_in")
        }

        #[test]
        fn literal_callee() -> Result<()> {
            run("semantic/yul_function_not_found", "literal_callee")
        }

        #[test]
        fn object_built_in() -> Result<()> {
            run("semantic/yul_function_not_found", "object_built_in")
        }

        #[test]
        fn pc_instruction() -> Result<()> {
            run("semantic/yul_function_not_found", "pc_instruction")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_function_not_found", "rejected")
        }

        #[test]
        fn solidity_function() -> Result<()> {
            run("semantic/yul_function_not_found", "solidity_function")
        }

        #[test]
        fn unreserved_object_built_in() -> Result<()> {
            run(
                "semantic/yul_function_not_found",
                "unreserved_object_built_in",
            )
        }
    }

    mod yul_local_variable_in_function {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_local_variable_in_function", "accepted")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_local_variable_in_function", "rejected")
        }

        #[test]
        fn storage_pointer_slot() -> Result<()> {
            run(
                "semantic/yul_local_variable_in_function",
                "storage_pointer_slot",
            )
        }
    }

    mod yul_reserved_identifier {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_reserved_identifier", "accepted")
        }

        #[test]
        fn dup_before_first() -> Result<()> {
            run("semantic/yul_reserved_identifier", "dup_before_first")
        }

        #[test]
        fn dup_first() -> Result<()> {
            run("semantic/yul_reserved_identifier", "dup_first")
        }

        #[test]
        fn dup_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "dup_last")
        }

        #[test]
        fn dup_past_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "dup_past_last")
        }

        #[test]
        fn eof_built_in() -> Result<()> {
            run("semantic/yul_reserved_identifier", "eof_built_in")
        }

        #[test]
        fn jump_instruction() -> Result<()> {
            run("semantic/yul_reserved_identifier", "jump_instruction")
        }

        #[test]
        fn object_built_in() -> Result<()> {
            run("semantic/yul_reserved_identifier", "object_built_in")
        }

        #[test]
        fn pc_instruction() -> Result<()> {
            run("semantic/yul_reserved_identifier", "pc_instruction")
        }

        #[test]
        fn push_first() -> Result<()> {
            run("semantic/yul_reserved_identifier", "push_first")
        }

        #[test]
        fn push_from_0_8_20() -> Result<()> {
            run("semantic/yul_reserved_identifier", "push_from_0_8_20")
        }

        #[test]
        fn push_from_0_8_20_on_pre_shanghai_target() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "push_from_0_8_20_on_pre_shanghai_target",
            )
        }

        #[test]
        fn push_from_0_8_20_on_shanghai_target() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "push_from_0_8_20_on_shanghai_target",
            )
        }

        #[test]
        fn push_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "push_last")
        }

        #[test]
        fn push_past_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "push_past_last")
        }

        #[test]
        fn referenced_after_declaration() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "referenced_after_declaration",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_reserved_identifier", "rejected")
        }

        #[test]
        fn retired_built_in() -> Result<()> {
            run("semantic/yul_reserved_identifier", "retired_built_in")
        }

        #[test]
        fn retired_built_in_on_paris_target() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "retired_built_in_on_paris_target",
            )
        }

        #[test]
        fn retired_built_in_on_pre_paris_target() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "retired_built_in_on_pre_paris_target",
            )
        }

        #[test]
        fn shadows_solidity_local() -> Result<()> {
            run("semantic/yul_reserved_identifier", "shadows_solidity_local")
        }

        #[test]
        fn solidity_global_as_yul_function() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "solidity_global_as_yul_function",
            )
        }

        #[test]
        fn solidity_global_as_yul_parameter() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "solidity_global_as_yul_parameter",
            )
        }

        #[test]
        fn solidity_global_as_yul_return() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "solidity_global_as_yul_return",
            )
        }

        #[test]
        fn suffix_name() -> Result<()> {
            run("semantic/yul_reserved_identifier", "suffix_name")
        }

        #[test]
        fn swap_before_first() -> Result<()> {
            run("semantic/yul_reserved_identifier", "swap_before_first")
        }

        #[test]
        fn swap_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "swap_last")
        }

        #[test]
        fn swap_past_last() -> Result<()> {
            run("semantic/yul_reserved_identifier", "swap_past_last")
        }

        #[test]
        fn unreserved_object_built_in() -> Result<()> {
            run(
                "semantic/yul_reserved_identifier",
                "unreserved_object_built_in",
            )
        }

        #[test]
        fn uppercase_instruction() -> Result<()> {
            run("semantic/yul_reserved_identifier", "uppercase_instruction")
        }

        #[test]
        fn verbatim_built_in() -> Result<()> {
            run("semantic/yul_reserved_identifier", "verbatim_built_in")
        }

        #[test]
        fn yul_function_name() -> Result<()> {
            run("semantic/yul_reserved_identifier", "yul_function_name")
        }

        #[test]
        fn yul_function_parameter() -> Result<()> {
            run("semantic/yul_reserved_identifier", "yul_function_parameter")
        }

        #[test]
        fn yul_function_return() -> Result<()> {
            run("semantic/yul_reserved_identifier", "yul_function_return")
        }
    }

    mod yul_string_literal_too_long {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "accepted")
        }

        #[test]
        fn call_with_wrong_argument_count() -> Result<()> {
            run(
                "semantic/yul_string_literal_too_long",
                "call_with_wrong_argument_count",
            )
        }

        #[test]
        fn escaped_at_limit() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "escaped_at_limit")
        }

        #[test]
        fn escaped_over_limit() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "escaped_over_limit")
        }

        #[test]
        fn hex_at_limit() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "hex_at_limit")
        }

        #[test]
        fn hex_over_limit() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "hex_over_limit")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "rejected")
        }

        #[test]
        fn switch_case() -> Result<()> {
            run("semantic/yul_string_literal_too_long", "switch_case")
        }
    }

    mod yul_unused_values {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_unused_values", "accepted")
        }

        #[test]
        fn built_in_without_values() -> Result<()> {
            run("semantic/yul_unused_values", "built_in_without_values")
        }

        #[test]
        fn no_values() -> Result<()> {
            run("semantic/yul_unused_values", "no_values")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_unused_values", "rejected")
        }

        #[test]
        fn two_values() -> Result<()> {
            run("semantic/yul_unused_values", "two_values")
        }

        #[test]
        fn yul_function() -> Result<()> {
            run("semantic/yul_unused_values", "yul_function")
        }
    }

    mod yul_used_before_declared {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_used_before_declared", "accepted")
        }

        #[test]
        fn assigned_before_declaration() -> Result<()> {
            run(
                "semantic/yul_used_before_declared",
                "assigned_before_declaration",
            )
        }

        #[test]
        fn initializer_reads_own_variable() -> Result<()> {
            run(
                "semantic/yul_used_before_declared",
                "initializer_reads_own_variable",
            )
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_used_before_declared", "rejected")
        }
    }

    mod yul_wrong_argument_count {
        use super::*;

        #[test]
        fn accepted() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "accepted")
        }

        #[test]
        fn argument_is_uncalled_function() -> Result<()> {
            run(
                "semantic/yul_wrong_argument_count",
                "argument_is_uncalled_function",
            )
        }

        #[test]
        fn built_in_at() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "built_in_at")
        }

        #[test]
        fn built_in_no_parameters() -> Result<()> {
            run(
                "semantic/yul_wrong_argument_count",
                "built_in_no_parameters",
            )
        }

        #[test]
        fn built_in_one_above() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "built_in_one_above")
        }

        #[test]
        fn built_in_one_below() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "built_in_one_below")
        }

        #[test]
        fn log4_at() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "log4_at")
        }

        #[test]
        fn log4_one_below() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "log4_one_below")
        }

        #[test]
        fn no_parameters() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "no_parameters")
        }

        #[test]
        fn one_above() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "one_above")
        }

        #[test]
        fn rejected() -> Result<()> {
            run("semantic/yul_wrong_argument_count", "rejected")
        }
    }
}

mod structure {
    use super::*;

    #[test]
    fn abstract_contract_public_constructor() -> Result<()> {
        run("structure", "abstract_contract_public_constructor")
    }

    mod anonymous_event_with_too_many_indexed_parameters {
        use super::*;

        #[test]
        fn at_limit() -> Result<()> {
            run(
                "structure/anonymous_event_with_too_many_indexed_parameters",
                "at_limit",
            )
        }

        #[test]
        fn non_indexed_parameters() -> Result<()> {
            run(
                "structure/anonymous_event_with_too_many_indexed_parameters",
                "non_indexed_parameters",
            )
        }

        #[test]
        fn too_many() -> Result<()> {
            run(
                "structure/anonymous_event_with_too_many_indexed_parameters",
                "too_many",
            )
        }
    }

    #[test]
    fn break_outside_loop() -> Result<()> {
        run("structure", "break_outside_loop")
    }

    mod conflicting_mapping_parameter_name {
        use super::*;

        #[test]
        fn function_type_parameter() -> Result<()> {
            run(
                "structure/conflicting_mapping_parameter_name",
                "function_type_parameter",
            )
        }

        #[test]
        fn function_type_value() -> Result<()> {
            run(
                "structure/conflicting_mapping_parameter_name",
                "function_type_value",
            )
        }

        #[test]
        fn nested_multiple() -> Result<()> {
            run(
                "structure/conflicting_mapping_parameter_name",
                "nested_multiple",
            )
        }

        #[test]
        fn nested_single() -> Result<()> {
            run(
                "structure/conflicting_mapping_parameter_name",
                "nested_single",
            )
        }

        #[test]
        fn same_level() -> Result<()> {
            run("structure/conflicting_mapping_parameter_name", "same_level")
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/conflicting_mapping_parameter_name", "valid")
        }
    }

    #[test]
    fn constructor_in_interface() -> Result<()> {
        run("structure", "constructor_in_interface")
    }

    #[test]
    fn constructor_in_library() -> Result<()> {
        run("structure", "constructor_in_library")
    }

    #[test]
    fn continue_outside_loop() -> Result<()> {
        run("structure", "continue_outside_loop")
    }

    mod contract_should_be_abstract {
        use super::*;

        #[test]
        fn external_override_data_location() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "external_override_data_location",
            )
        }

        #[test]
        fn external_override_return_type_differs() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "external_override_return_type_differs",
            )
        }

        #[test]
        fn fully_implemented() -> Result<()> {
            run("structure/contract_should_be_abstract", "fully_implemented")
        }

        #[test]
        fn function_and_modifier() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "function_and_modifier",
            )
        }

        #[test]
        fn getter_implements_interface() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "getter_implements_interface",
            )
        }

        #[test]
        fn inherited_function() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "inherited_function",
            )
        }

        #[test]
        fn internal_override_data_location() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "internal_override_data_location",
            )
        }

        #[test]
        fn unimplemented_fallback() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_fallback",
            )
        }

        #[test]
        fn unimplemented_function() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_function",
            )
        }

        #[test]
        fn unimplemented_interface() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_interface",
            )
        }

        #[test]
        fn unimplemented_interface_fallback() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_interface_fallback",
            )
        }

        #[test]
        fn unimplemented_interface_receive() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_interface_receive",
            )
        }

        #[test]
        fn unimplemented_modifier() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_modifier",
            )
        }

        #[test]
        fn unimplemented_override_of_implemented() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_override_of_implemented",
            )
        }

        #[test]
        fn unimplemented_receive() -> Result<()> {
            run(
                "structure/contract_should_be_abstract",
                "unimplemented_receive",
            )
        }
    }

    mod deprecated_assembly_natspec {
        use super::*;

        #[test]
        fn marker() -> Result<()> {
            run("structure/deprecated_assembly_natspec", "marker")
        }
    }

    mod duplicate_abicoder_specifier {
        use super::*;

        #[test]
        fn abi_encoder_v2_keywords() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abi_encoder_v2_keywords",
            )
        }

        #[test]
        fn abi_encoder_v2_mixed_forms() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abi_encoder_v2_mixed_forms",
            )
        }

        #[test]
        fn abi_encoder_v2_strings() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abi_encoder_v2_strings",
            )
        }

        #[test]
        fn abicoder_v1_then_experimental() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abicoder_v1_then_experimental",
            )
        }

        #[test]
        fn abicoder_v1_then_v2() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abicoder_v1_then_v2",
            )
        }

        #[test]
        fn abicoder_v2() -> Result<()> {
            run("structure/duplicate-abicoder-specifier", "abicoder_v2")
        }

        #[test]
        fn abicoder_v2_then_experimental() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abicoder_v2_then_experimental",
            )
        }

        #[test]
        fn abicoder_v2_then_v1() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "abicoder_v2_then_v1",
            )
        }

        #[test]
        fn experimental_then_abicoder_v1() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "experimental_then_abicoder_v1",
            )
        }

        #[test]
        fn experimental_then_abicoder_v2() -> Result<()> {
            run(
                "structure/duplicate-abicoder-specifier",
                "experimental_then_abicoder_v2",
            )
        }
    }

    mod duplicate_assembly_flag {
        use super::*;

        #[test]
        fn fully_encoded_flag() -> Result<()> {
            run("structure/duplicate_assembly_flag", "fully_encoded_flag")
        }

        #[test]
        fn hex_escaped_flag() -> Result<()> {
            run("structure/duplicate_assembly_flag", "hex_escaped_flag")
        }

        #[test]
        fn line_continuation_in_flag() -> Result<()> {
            run(
                "structure/duplicate_assembly_flag",
                "line_continuation_in_flag",
            )
        }

        #[test]
        fn repeated() -> Result<()> {
            run("structure/duplicate_assembly_flag", "repeated")
        }

        #[test]
        fn repeated_three_times() -> Result<()> {
            run("structure/duplicate_assembly_flag", "repeated_three_times")
        }

        #[test]
        fn repeated_with_dialect() -> Result<()> {
            run("structure/duplicate_assembly_flag", "repeated_with_dialect")
        }

        #[test]
        fn single_flag() -> Result<()> {
            run("structure/duplicate_assembly_flag", "single_flag")
        }

        #[test]
        fn unicode_escaped_flag() -> Result<()> {
            run("structure/duplicate_assembly_flag", "unicode_escaped_flag")
        }
    }

    #[test]
    fn duplicate_default_case() -> Result<()> {
        run("structure", "duplicate_default_case")
    }

    #[test]
    fn duplicate_error_catch_clause() -> Result<()> {
        run("structure", "duplicate_error_catch_clause")
    }

    #[test]
    fn duplicate_low_level_catch_clause() -> Result<()> {
        run("structure", "duplicate_low_level_catch_clause")
    }

    mod duplicate_named_argument {
        use super::*;

        #[test]
        fn function_call() -> Result<()> {
            run("structure/duplicate_named_argument", "function_call")
        }

        #[test]
        fn state_variable_initializer() -> Result<()> {
            run(
                "structure/duplicate_named_argument",
                "state_variable_initializer",
            )
        }
    }

    #[test]
    fn duplicate_panic_catch_clause() -> Result<()> {
        run("structure", "duplicate_panic_catch_clause")
    }

    mod duplicate_yul_switch_case {
        use super::*;

        #[test]
        fn distinct_values() -> Result<()> {
            run("structure/duplicate_yul_switch_case", "distinct_values")
        }

        #[test]
        fn equivalent_values() -> Result<()> {
            run("structure/duplicate_yul_switch_case", "equivalent_values")
        }
    }

    #[test]
    fn empty_enum() -> Result<()> {
        run("structure", "empty_enum")
    }

    #[test]
    fn empty_struct() -> Result<()> {
        run("structure", "empty_struct")
    }

    mod empty_tuple_component {
        use super::*;

        #[test]
        fn assignment_rhs() -> Result<()> {
            run("structure/empty_tuple_component", "assignment_rhs")
        }

        #[test]
        fn internal_call_argument() -> Result<()> {
            run("structure/empty_tuple_component", "internal_call_argument")
        }

        #[test]
        fn read_statement() -> Result<()> {
            run("structure/empty_tuple_component", "read_statement")
        }

        #[test]
        fn try_call_argument() -> Result<()> {
            run("structure/empty_tuple_component", "try_call_argument")
        }

        #[test]
        fn unary_operand() -> Result<()> {
            run("structure/empty_tuple_component", "unary_operand")
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/empty_tuple_component", "valid")
        }
    }

    mod empty_tuple_on_lhs {
        use super::*;

        #[test]
        fn direct() -> Result<()> {
            run("structure/empty_tuple_on_lhs", "direct")
        }

        #[test]
        fn nested() -> Result<()> {
            run("structure/empty_tuple_on_lhs", "nested")
        }

        #[test]
        fn parenthesized() -> Result<()> {
            run("structure/empty_tuple_on_lhs", "parenthesized")
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/empty_tuple_on_lhs", "valid")
        }
    }

    #[test]
    fn enum_with_too_many_members() -> Result<()> {
        run("structure", "enum_with_too_many_members")
    }

    mod event_with_too_many_indexed_parameters {
        use super::*;

        #[test]
        fn at_limit() -> Result<()> {
            run(
                "structure/event_with_too_many_indexed_parameters",
                "at_limit",
            )
        }

        #[test]
        fn non_indexed_parameters() -> Result<()> {
            run(
                "structure/event_with_too_many_indexed_parameters",
                "non_indexed_parameters",
            )
        }

        #[test]
        fn too_many() -> Result<()> {
            run(
                "structure/event_with_too_many_indexed_parameters",
                "too_many",
            )
        }
    }

    #[test]
    fn free_function_payable() -> Result<()> {
        run("structure", "free_function_payable")
    }

    #[test]
    fn free_function_visibility() -> Result<()> {
        run("structure", "free_function_visibility")
    }

    #[test]
    fn free_function_with_modifiers() -> Result<()> {
        run("structure", "free_function_with_modifiers")
    }

    #[test]
    fn free_function_with_override() -> Result<()> {
        run("structure", "free_function_with_override")
    }

    #[test]
    fn free_function_without_body() -> Result<()> {
        run("structure", "free_function_without_body")
    }

    mod function_name_matches_container {
        use super::*;

        #[test]
        fn contract() -> Result<()> {
            run("structure/function_name_matches_container", "contract")
        }

        #[test]
        fn interface() -> Result<()> {
            run("structure/function_name_matches_container", "interface")
        }

        #[test]
        fn library() -> Result<()> {
            run("structure/function_name_matches_container", "library")
        }
    }

    #[test]
    fn global_using_for_inside_contract() -> Result<()> {
        run("structure", "global_using_for_inside_contract")
    }

    #[test]
    fn global_using_for_wildcard() -> Result<()> {
        run("structure", "global_using_for_wildcard")
    }

    #[test]
    fn interface_function_cannot_be_implemented() -> Result<()> {
        run("structure", "interface_function_cannot_be_implemented")
    }

    #[test]
    fn interface_function_not_external() -> Result<()> {
        run("structure", "interface_function_not_external")
    }

    #[test]
    fn interface_function_with_modifiers() -> Result<()> {
        run("structure", "interface_function_with_modifiers")
    }

    #[test]
    fn invalid_catch_clause_name() -> Result<()> {
        run("structure", "invalid_catch_clause_name")
    }

    mod invalid_using_directive_container {
        use super::*;

        #[test]
        fn contract() -> Result<()> {
            run("structure/invalid_using_directive_container", "contract")
        }

        #[test]
        fn file_level() -> Result<()> {
            run("structure/invalid_using_directive_container", "file_level")
        }

        #[test]
        fn interface() -> Result<()> {
            run("structure/invalid_using_directive_container", "interface")
        }

        #[test]
        fn library() -> Result<()> {
            run("structure/invalid_using_directive_container", "library")
        }
    }

    #[test]
    fn library_fallback_function() -> Result<()> {
        run("structure", "library_fallback_function")
    }

    #[test]
    fn library_function_without_body() -> Result<()> {
        run("structure", "library_function_without_body")
    }

    #[test]
    fn library_non_constant_state_variable() -> Result<()> {
        run("structure", "library_non_constant_state_variable")
    }

    #[test]
    fn library_payable_function() -> Result<()> {
        run("structure", "library_payable_function")
    }

    #[test]
    fn library_receive_function() -> Result<()> {
        run("structure", "library_receive_function")
    }

    #[test]
    fn library_virtual_function() -> Result<()> {
        run("structure", "library_virtual_function")
    }

    #[test]
    fn library_virtual_modifier() -> Result<()> {
        run("structure", "library_virtual_modifier")
    }

    #[test]
    fn missing_function_visibility() -> Result<()> {
        run("structure", "missing_function_visibility")
    }

    #[test]
    fn modifier_body_without_placeholder() -> Result<()> {
        run("structure", "modifier_body_without_placeholder")
    }

    #[test]
    fn modifier_in_interface() -> Result<()> {
        run("structure", "modifier_in_interface")
    }

    #[test]
    fn multiple_constructors() -> Result<()> {
        run("structure", "multiple_constructors")
    }

    #[test]
    fn multiple_fallback_functions() -> Result<()> {
        run("structure", "multiple_fallback_functions")
    }

    #[test]
    fn multiple_receive_functions() -> Result<()> {
        run("structure", "multiple_receive_functions")
    }

    #[test]
    fn named_function_type_return_parameter() -> Result<()> {
        run("structure", "named_function_type_return_parameter")
    }

    #[test]
    fn nested_unchecked_block() -> Result<()> {
        run("structure", "nested_unchecked_block")
    }

    #[test]
    fn non_abstract_contract_internal_constructor() -> Result<()> {
        run("structure", "non_abstract_contract_internal_constructor")
    }

    mod payable_function_type_must_be_external {
        use super::*;

        #[test]
        fn default_visibility() -> Result<()> {
            run(
                "structure/payable_function_type_must_be_external",
                "default_visibility",
            )
        }

        #[test]
        fn explicit_internal() -> Result<()> {
            run(
                "structure/payable_function_type_must_be_external",
                "explicit_internal",
            )
        }

        #[test]
        fn external_allowed() -> Result<()> {
            run(
                "structure/payable_function_type_must_be_external",
                "external_allowed",
            )
        }

        #[test]
        fn non_payable() -> Result<()> {
            run(
                "structure/payable_function_type_must_be_external",
                "non_payable",
            )
        }
    }

    #[test]
    fn payable_internal_or_private_function() -> Result<()> {
        run("structure", "payable_internal_or_private_function")
    }

    #[test]
    fn placeholder_in_unchecked_block() -> Result<()> {
        run("structure", "placeholder_in_unchecked_block")
    }

    mod redefined_built_in_error {
        use super::*;

        #[test]
        fn error() -> Result<()> {
            run("structure/redefined_built_in_error", "error")
        }

        #[test]
        fn panic() -> Result<()> {
            run("structure/redefined_built_in_error", "panic")
        }
    }

    mod return_value_in_modifier {
        use super::*;

        #[test]
        fn accepted_bare_return() -> Result<()> {
            run("structure/return_value_in_modifier", "accepted_bare_return")
        }

        #[test]
        fn accepted_return_in_function() -> Result<()> {
            run(
                "structure/return_value_in_modifier",
                "accepted_return_in_function",
            )
        }

        #[test]
        fn nested_in_try() -> Result<()> {
            run("structure/return_value_in_modifier", "nested_in_try")
        }

        #[test]
        fn value_in_modifier() -> Result<()> {
            run("structure/return_value_in_modifier", "value_in_modifier")
        }
    }

    #[test]
    fn storage_layout_for_abstract_contract() -> Result<()> {
        run("structure", "storage_layout_for_abstract_contract")
    }

    #[test]
    fn trailing_non_default_case() -> Result<()> {
        run("structure", "trailing_non_default_case")
    }

    mod unchecked_block_not_in_regular_block {
        use super::*;

        #[test]
        fn do_while_statement() -> Result<()> {
            run(
                "structure/unchecked_block_not_in_regular_block",
                "do_while_statement",
            )
        }

        #[test]
        fn else_branch() -> Result<()> {
            run(
                "structure/unchecked_block_not_in_regular_block",
                "else_branch",
            )
        }

        #[test]
        fn for_statement() -> Result<()> {
            run(
                "structure/unchecked_block_not_in_regular_block",
                "for_statement",
            )
        }

        #[test]
        fn if_statement() -> Result<()> {
            run(
                "structure/unchecked_block_not_in_regular_block",
                "if_statement",
            )
        }

        #[test]
        fn while_statement() -> Result<()> {
            run(
                "structure/unchecked_block_not_in_regular_block",
                "while_statement",
            )
        }
    }

    #[test]
    fn unimplemented_function_with_modifiers() -> Result<()> {
        run("structure", "unimplemented_function_with_modifiers")
    }

    #[test]
    fn unimplemented_modifier_must_be_virtual() -> Result<()> {
        run("structure", "unimplemented_modifier_must_be_virtual")
    }

    #[test]
    fn uninitialized_constant() -> Result<()> {
        run("structure", "uninitialized_constant")
    }

    #[test]
    fn uninitialized_file_level_constant() -> Result<()> {
        run("structure", "uninitialized_file_level_constant")
    }

    mod unrecognized_assembly_natspec {
        use super::*;

        #[test]
        fn empty_comment() -> Result<()> {
            run("structure/unrecognized_assembly_natspec", "empty_comment")
        }

        #[test]
        fn invalid_natspec() -> Result<()> {
            run("structure/unrecognized_assembly_natspec", "invalid_natspec")
        }

        #[test]
        fn multi_line_comment() -> Result<()> {
            run(
                "structure/unrecognized_assembly_natspec",
                "multi_line_comment",
            )
        }

        #[test]
        fn natspec_multi() -> Result<()> {
            run("structure/unrecognized_assembly_natspec", "natspec_multi")
        }

        #[test]
        fn natspec_multi_swallowed() -> Result<()> {
            run(
                "structure/unrecognized_assembly_natspec",
                "natspec_multi_swallowed",
            )
        }

        #[test]
        fn other_tags() -> Result<()> {
            run("structure/unrecognized_assembly_natspec", "other_tags")
        }
    }

    mod using_for_functions_with_wildcard {
        use super::*;

        #[test]
        fn at_file_level() -> Result<()> {
            run(
                "structure/using_for_functions_with_wildcard",
                "at_file_level",
            )
        }

        #[test]
        fn functions_for_named_type() -> Result<()> {
            run(
                "structure/using_for_functions_with_wildcard",
                "functions_for_named_type",
            )
        }

        #[test]
        fn inside_contract() -> Result<()> {
            run(
                "structure/using_for_functions_with_wildcard",
                "inside_contract",
            )
        }

        #[test]
        fn library_for_wildcard() -> Result<()> {
            run(
                "structure/using_for_functions_with_wildcard",
                "library_for_wildcard",
            )
        }
    }

    #[test]
    fn using_for_wildcard_at_file_level() -> Result<()> {
        run("structure", "using_for_wildcard_at_file_level")
    }

    mod variable_declaration_not_in_block {
        use super::*;

        #[test]
        fn do_while_statement() -> Result<()> {
            run(
                "structure/variable_declaration_not_in_block",
                "do_while_statement",
            )
        }

        #[test]
        fn else_branch() -> Result<()> {
            run("structure/variable_declaration_not_in_block", "else_branch")
        }

        #[test]
        fn for_statement() -> Result<()> {
            run(
                "structure/variable_declaration_not_in_block",
                "for_statement",
            )
        }

        #[test]
        fn if_statement() -> Result<()> {
            run(
                "structure/variable_declaration_not_in_block",
                "if_statement",
            )
        }

        #[test]
        fn while_statement() -> Result<()> {
            run(
                "structure/variable_declaration_not_in_block",
                "while_statement",
            )
        }
    }

    #[test]
    fn variable_in_interface() -> Result<()> {
        run("structure", "variable_in_interface")
    }

    #[test]
    fn virtual_free_function() -> Result<()> {
        run("structure", "virtual_free_function")
    }

    #[test]
    fn virtual_private_function() -> Result<()> {
        run("structure", "virtual_private_function")
    }

    mod yul_break_continue {
        use super::*;

        #[test]
        fn for_loop_init() -> Result<()> {
            run("structure/yul_break_continue", "for_loop_init")
        }

        #[test]
        fn for_loop_post() -> Result<()> {
            run("structure/yul_break_continue", "for_loop_post")
        }

        #[test]
        fn nested_in_function() -> Result<()> {
            run("structure/yul_break_continue", "nested_in_function")
        }

        #[test]
        fn outside_for_loop() -> Result<()> {
            run("structure/yul_break_continue", "outside_for_loop")
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/yul_break_continue", "valid")
        }
    }

    mod yul_function_in_for_loop_init {
        use super::*;

        #[test]
        fn in_init_block() -> Result<()> {
            run("structure/yul_function_in_for_loop_init", "in_init_block")
        }

        #[test]
        fn nested_for_in_init_block() -> Result<()> {
            run(
                "structure/yul_function_in_for_loop_init",
                "nested_for_in_init_block",
            )
        }

        #[test]
        fn nested_for_in_post_block() -> Result<()> {
            run(
                "structure/yul_function_in_for_loop_init",
                "nested_for_in_post_block",
            )
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/yul_function_in_for_loop_init", "valid")
        }
    }

    mod yul_leave_outside_function {
        use super::*;

        #[test]
        fn in_for_loop_body() -> Result<()> {
            run("structure/yul_leave_outside_function", "in_for_loop_body")
        }

        #[test]
        fn outside_function() -> Result<()> {
            run("structure/yul_leave_outside_function", "outside_function")
        }

        #[test]
        fn valid() -> Result<()> {
            run("structure/yul_leave_outside_function", "valid")
        }
    }
}

mod syntax {
    use super::*;

    mod expected_array_length_expression {
        use super::*;

        #[test]
        fn array_types() -> Result<()> {
            run("syntax/expected_array_length_expression", "array_types")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("syntax/expected_array_length_expression", "state_variable")
        }
    }

    mod incompatible_syntax_version {
        use super::*;

        #[test]
        fn error_definition() -> Result<()> {
            run("syntax/incompatible_syntax_version", "error_definition")
        }

        #[test]
        fn modifier_override() -> Result<()> {
            run("syntax/incompatible_syntax_version", "modifier_override")
        }

        #[test]
        fn modifier_virtual() -> Result<()> {
            run("syntax/incompatible_syntax_version", "modifier_virtual")
        }

        #[test]
        fn modifier_virtual_without_body() -> Result<()> {
            run(
                "syntax/incompatible_syntax_version",
                "modifier_virtual_without_body",
            )
        }

        #[test]
        fn modifier_without_body() -> Result<()> {
            run(
                "syntax/incompatible_syntax_version",
                "modifier_without_body",
            )
        }

        #[test]
        fn storage_layout_specifier() -> Result<()> {
            run(
                "syntax/incompatible_syntax_version",
                "storage_layout_specifier",
            )
        }
    }

    mod incompatible_version_pragma {
        use super::*;

        #[test]
        fn alternatives() -> Result<()> {
            run("syntax/incompatible_version_pragma", "alternatives")
        }

        #[test]
        fn below_supported_versions() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "below_supported_versions",
            )
        }

        #[test]
        fn bounded_range() -> Result<()> {
            run("syntax/incompatible_version_pragma", "bounded_range")
        }

        #[test]
        fn caret_excludes_earlier_versions() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "caret_excludes_earlier_versions",
            )
        }

        #[test]
        fn component_above_signed_int_greater() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "component_above_signed_int_greater",
            )
        }

        #[test]
        fn component_above_signed_int_less() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "component_above_signed_int_less",
            )
        }

        #[test]
        fn four_components() -> Result<()> {
            run("syntax/incompatible_version_pragma", "four_components")
        }

        #[test]
        fn four_components_matching_the_version() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "four_components_matching_the_version",
            )
        }

        #[test]
        fn hyphen_range() -> Result<()> {
            run("syntax/incompatible_version_pragma", "hyphen_range")
        }

        #[test]
        fn multiple_pragmas() -> Result<()> {
            run("syntax/incompatible_version_pragma", "multiple_pragmas")
        }

        #[test]
        fn partial_version() -> Result<()> {
            run("syntax/incompatible_version_pragma", "partial_version")
        }

        #[test]
        fn wildcard_before_a_concrete_component() -> Result<()> {
            run(
                "syntax/incompatible_version_pragma",
                "wildcard_before_a_concrete_component",
            )
        }
    }

    mod invalid_assembly_dialect {
        use super::*;

        #[test]
        fn dialect_with_whitespace() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "dialect_with_whitespace")
        }

        #[test]
        fn empty_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "empty_dialect")
        }

        #[test]
        fn encoded_unknown_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "encoded_unknown_dialect")
        }

        #[test]
        fn fully_encoded_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "fully_encoded_dialect")
        }

        #[test]
        fn hex_escaped_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "hex_escaped_dialect")
        }

        #[test]
        fn line_continuation_in_dialect() -> Result<()> {
            run(
                "syntax/invalid_assembly_dialect",
                "line_continuation_in_dialect",
            )
        }

        #[test]
        fn supported_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "supported_dialect")
        }

        #[test]
        fn unicode_escaped_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "unicode_escaped_dialect")
        }

        #[test]
        fn unknown_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "unknown_dialect")
        }

        #[test]
        fn uppercase_dialect() -> Result<()> {
            run("syntax/invalid_assembly_dialect", "uppercase_dialect")
        }
    }

    mod invalid_character_in_string {
        use super::*;

        #[test]
        fn after_line_continuation() -> Result<()> {
            run(
                "syntax/invalid_character_in_string",
                "after_line_continuation",
            )
        }

        #[test]
        fn after_line_continuation_crlf() -> Result<()> {
            run(
                "syntax/invalid_character_in_string",
                "after_line_continuation_crlf",
            )
        }

        #[test]
        fn assembly_dialect() -> Result<()> {
            run("syntax/invalid_character_in_string", "assembly_dialect")
        }

        #[test]
        fn assembly_flag() -> Result<()> {
            run("syntax/invalid_character_in_string", "assembly_flag")
        }

        #[test]
        fn control_character() -> Result<()> {
            run("syntax/invalid_character_in_string", "control_character")
        }

        #[test]
        fn delete_character() -> Result<()> {
            run("syntax/invalid_character_in_string", "delete_character")
        }

        #[test]
        fn import_path() -> Result<()> {
            run("syntax/invalid_character_in_string", "import_path")
        }

        #[test]
        fn multi_byte_character() -> Result<()> {
            run("syntax/invalid_character_in_string", "multi_byte_character")
        }

        #[test]
        fn non_ascii() -> Result<()> {
            run("syntax/invalid_character_in_string", "non_ascii")
        }

        #[test]
        fn several_characters() -> Result<()> {
            run("syntax/invalid_character_in_string", "several_characters")
        }

        #[test]
        fn valid() -> Result<()> {
            run("syntax/invalid_character_in_string", "valid")
        }

        #[test]
        fn valid_crlf() -> Result<()> {
            run("syntax/invalid_character_in_string", "valid_crlf")
        }

        #[test]
        fn yul() -> Result<()> {
            run("syntax/invalid_character_in_string", "yul")
        }
    }

    mod invalid_escape_sequence {
        use super::*;

        #[test]
        fn assembly_flag() -> Result<()> {
            run("syntax/invalid_escape_sequence", "assembly_flag")
        }

        #[test]
        fn character_first() -> Result<()> {
            run("syntax/invalid_escape_sequence", "character_first")
        }

        #[test]
        fn escape_first() -> Result<()> {
            run("syntax/invalid_escape_sequence", "escape_first")
        }

        #[test]
        fn escaped_non_ascii() -> Result<()> {
            run("syntax/invalid_escape_sequence", "escaped_non_ascii")
        }

        #[test]
        fn non_hex_digit() -> Result<()> {
            run("syntax/invalid_escape_sequence", "non_hex_digit")
        }

        #[test]
        fn short_hex() -> Result<()> {
            run("syntax/invalid_escape_sequence", "short_hex")
        }

        #[test]
        fn short_unicode() -> Result<()> {
            run("syntax/invalid_escape_sequence", "short_unicode")
        }

        #[test]
        fn unicode_literal() -> Result<()> {
            run("syntax/invalid_escape_sequence", "unicode_literal")
        }

        #[test]
        fn unknown_escape() -> Result<()> {
            run("syntax/invalid_escape_sequence", "unknown_escape")
        }

        #[test]
        fn valid() -> Result<()> {
            run("syntax/invalid_escape_sequence", "valid")
        }

        #[test]
        fn yul() -> Result<()> {
            run("syntax/invalid_escape_sequence", "yul")
        }
    }

    mod invalid_mutability {
        use super::*;

        #[test]
        fn receive_function() -> Result<()> {
            run("syntax/invalid_mutability", "receive_function")
        }

        #[test]
        fn state_variable_function_type() -> Result<()> {
            run("syntax/invalid_mutability", "state_variable_function_type")
        }

        #[test]
        fn state_variable_function_type_multiple() -> Result<()> {
            run(
                "syntax/invalid_mutability",
                "state_variable_function_type_multiple",
            )
        }
    }

    mod invalid_version_specifier {
        use super::*;

        #[test]
        fn digits_mixed_with_wildcard() -> Result<()> {
            run(
                "syntax/invalid_version_specifier",
                "digits_mixed_with_wildcard",
            )
        }

        #[test]
        fn empty_string() -> Result<()> {
            run("syntax/invalid_version_specifier", "empty_string")
        }

        #[test]
        fn number_too_large() -> Result<()> {
            run("syntax/invalid_version_specifier", "number_too_large")
        }

        #[test]
        fn range_endpoint() -> Result<()> {
            run("syntax/invalid_version_specifier", "range_endpoint")
        }

        #[test]
        fn reported_once_per_specifier() -> Result<()> {
            run(
                "syntax/invalid_version_specifier",
                "reported_once_per_specifier",
            )
        }

        #[test]
        fn string_is_not_a_version() -> Result<()> {
            run(
                "syntax/invalid_version_specifier",
                "string_is_not_a_version",
            )
        }

        #[test]
        fn string_with_letters() -> Result<()> {
            run("syntax/invalid_version_specifier", "string_with_letters")
        }

        #[test]
        fn string_with_prerelease() -> Result<()> {
            run("syntax/invalid_version_specifier", "string_with_prerelease")
        }

        #[test]
        fn string_with_symbol() -> Result<()> {
            run("syntax/invalid_version_specifier", "string_with_symbol")
        }

        #[test]
        fn string_with_trailing_period() -> Result<()> {
            run(
                "syntax/invalid_version_specifier",
                "string_with_trailing_period",
            )
        }
    }

    mod invalid_visibility {
        use super::*;

        #[test]
        fn fallback_function() -> Result<()> {
            run("syntax/invalid_visibility", "fallback_function")
        }

        mod function_type {
            use super::*;

            #[test]
            fn external() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "external")
            }

            #[test]
            fn local_variable() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "local_variable")
            }

            #[test]
            fn nested() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "nested")
            }

            #[test]
            fn parameter() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "parameter")
            }

            #[test]
            fn return_type() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "return_type")
            }

            #[test]
            fn state_variable() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "state_variable")
            }

            #[test]
            fn struct_field() -> Result<()> {
                run("syntax/invalid_visibility/function_type", "struct_field")
            }
        }

        #[test]
        fn receive_function() -> Result<()> {
            run("syntax/invalid_visibility", "receive_function")
        }

        #[test]
        fn state_variable_function_type() -> Result<()> {
            run("syntax/invalid_visibility", "state_variable_function_type")
        }
    }

    #[test]
    fn library_inheritance() -> Result<()> {
        run("syntax", "library_inheritance")
    }

    #[test]
    fn missing_version_pragma() -> Result<()> {
        run("syntax", "missing_version_pragma")
    }

    #[test]
    fn more_than_one_inheritance_list() -> Result<()> {
        run("syntax", "more_than_one_inheritance_list")
    }

    #[test]
    fn more_than_one_storage_layout() -> Result<()> {
        run("syntax", "more_than_one_storage_layout")
    }

    mod multiple_mutability_specifiers {
        use super::*;

        #[test]
        fn constant_transient_state_variable() -> Result<()> {
            run(
                "syntax/multiple_mutability_specifiers",
                "constant_transient_state_variable",
            )
        }

        #[test]
        fn constructors() -> Result<()> {
            run("syntax/multiple_mutability_specifiers", "constructors")
        }

        #[test]
        fn fallback_functions() -> Result<()> {
            run(
                "syntax/multiple_mutability_specifiers",
                "fallback_functions",
            )
        }

        #[test]
        fn function_types() -> Result<()> {
            run("syntax/multiple_mutability_specifiers", "function_types")
        }

        #[test]
        fn functions() -> Result<()> {
            run("syntax/multiple_mutability_specifiers", "functions")
        }

        #[test]
        fn immutable_transient_state_variable() -> Result<()> {
            run(
                "syntax/multiple_mutability_specifiers",
                "immutable_transient_state_variable",
            )
        }

        #[test]
        fn receive_functions() -> Result<()> {
            run("syntax/multiple_mutability_specifiers", "receive_functions")
        }

        #[test]
        fn state_variables() -> Result<()> {
            run("syntax/multiple_mutability_specifiers", "state_variables")
        }
    }

    mod multiple_override_specifiers {
        use super::*;

        #[test]
        fn fallback_functions() -> Result<()> {
            run("syntax/multiple_override_specifiers", "fallback_functions")
        }

        #[test]
        fn functions() -> Result<()> {
            run("syntax/multiple_override_specifiers", "functions")
        }

        #[test]
        fn modifiers() -> Result<()> {
            run("syntax/multiple_override_specifiers", "modifiers")
        }

        #[test]
        fn receive_functions() -> Result<()> {
            run("syntax/multiple_override_specifiers", "receive_functions")
        }

        #[test]
        fn state_variables() -> Result<()> {
            run("syntax/multiple_override_specifiers", "state_variables")
        }
    }

    mod multiple_virtual_specifiers {
        use super::*;

        #[test]
        fn fallback_functions() -> Result<()> {
            run("syntax/multiple_virtual_specifiers", "fallback_functions")
        }

        #[test]
        fn functions() -> Result<()> {
            run("syntax/multiple_virtual_specifiers", "functions")
        }

        #[test]
        fn modifiers() -> Result<()> {
            run("syntax/multiple_virtual_specifiers", "modifiers")
        }

        #[test]
        fn receive_functions() -> Result<()> {
            run("syntax/multiple_virtual_specifiers", "receive_functions")
        }
    }

    mod multiple_visibility_specifiers {
        use super::*;

        #[test]
        fn constructors() -> Result<()> {
            run("syntax/multiple_visibility_specifiers", "constructors")
        }

        #[test]
        fn fallback_functions() -> Result<()> {
            run(
                "syntax/multiple_visibility_specifiers",
                "fallback_functions",
            )
        }

        #[test]
        fn function_types() -> Result<()> {
            run("syntax/multiple_visibility_specifiers", "function_types")
        }

        #[test]
        fn functions() -> Result<()> {
            run("syntax/multiple_visibility_specifiers", "functions")
        }

        #[test]
        fn receive_functions() -> Result<()> {
            run("syntax/multiple_visibility_specifiers", "receive_functions")
        }

        #[test]
        fn state_variables() -> Result<()> {
            run("syntax/multiple_visibility_specifiers", "state_variables")
        }
    }

    mod named_arguments_not_allowed {
        use super::*;

        #[test]
        fn base_constructor_calls() -> Result<()> {
            run(
                "syntax/named_arguments_not_allowed",
                "base_constructor_calls",
            )
        }

        #[test]
        fn inheritance_specifiers() -> Result<()> {
            run(
                "syntax/named_arguments_not_allowed",
                "inheritance_specifiers",
            )
        }

        #[test]
        fn modifier_invocations() -> Result<()> {
            run("syntax/named_arguments_not_allowed", "modifier_invocations")
        }
    }

    mod non_address_state_mutability {
        use super::*;

        #[test]
        fn local_variable() -> Result<()> {
            run("syntax/non_address_state_mutability", "local_variable")
        }

        #[test]
        fn return_parameter() -> Result<()> {
            run("syntax/non_address_state_mutability", "return_parameter")
        }

        #[test]
        fn state_variable() -> Result<()> {
            run("syntax/non_address_state_mutability", "state_variable")
        }
    }

    mod octal_exponent {
        use super::*;

        #[test]
        fn octal_literal() -> Result<()> {
            run("syntax/octal_exponent", "octal_literal")
        }

        #[test]
        fn out_of_bounds_index() -> Result<()> {
            run("syntax/octal_exponent", "out_of_bounds_index")
        }
    }

    #[test]
    fn unexpected_eof() -> Result<()> {
        run("syntax", "unexpected_eof")
    }

    mod unexpected_terminal {
        use super::*;

        #[test]
        fn duplicate_indexed() -> Result<()> {
            run("syntax/unexpected_terminal", "duplicate_indexed")
        }

        #[test]
        fn glued_abicoder_keyword() -> Result<()> {
            run("syntax/unexpected_terminal", "glued_abicoder_keyword")
        }

        #[test]
        fn glued_experimental_keyword() -> Result<()> {
            run("syntax/unexpected_terminal", "glued_experimental_keyword")
        }

        #[test]
        fn glued_solidity_keyword() -> Result<()> {
            run("syntax/unexpected_terminal", "glued_solidity_keyword")
        }

        #[test]
        fn in_expression() -> Result<()> {
            run("syntax/unexpected_terminal", "in_expression")
        }

        #[test]
        fn trailing_token() -> Result<()> {
            run("syntax/unexpected_terminal", "trailing_token")
        }
    }

    mod unrecognized_experimental_feature {
        use super::*;

        #[test]
        fn distinct_unrecognized_features() -> Result<()> {
            run(
                "syntax/unrecognized_experimental_feature",
                "distinct_unrecognized_features",
            )
        }

        #[test]
        fn same_unrecognized_feature() -> Result<()> {
            run(
                "syntax/unrecognized_experimental_feature",
                "same_unrecognized_feature",
            )
        }
    }

    mod unsupported_abicoder_v_1 {
        use super::*;

        #[test]
        fn v1() -> Result<()> {
            run("syntax/unsupported_abicoder_v1", "v1")
        }

        #[test]
        fn v2() -> Result<()> {
            run("syntax/unsupported_abicoder_v1", "v2")
        }
    }

    mod unsupported_experimental_smt_checker {
        use super::*;

        #[test]
        fn duplicate_keywords() -> Result<()> {
            run(
                "syntax/unsupported_experimental_smt_checker",
                "duplicate_keywords",
            )
        }

        #[test]
        fn duplicate_mixed_forms() -> Result<()> {
            run(
                "syntax/unsupported_experimental_smt_checker",
                "duplicate_mixed_forms",
            )
        }

        #[test]
        fn keyword() -> Result<()> {
            run("syntax/unsupported_experimental_smt_checker", "keyword")
        }

        #[test]
        fn string() -> Result<()> {
            run("syntax/unsupported_experimental_smt_checker", "string")
        }
    }

    mod unsupported_experimental_solidity {
        use super::*;

        #[test]
        fn duplicate_keywords() -> Result<()> {
            run(
                "syntax/unsupported_experimental_solidity",
                "duplicate_keywords",
            )
        }

        #[test]
        fn duplicate_mixed_forms() -> Result<()> {
            run(
                "syntax/unsupported_experimental_solidity",
                "duplicate_mixed_forms",
            )
        }

        #[test]
        fn keyword() -> Result<()> {
            run("syntax/unsupported_experimental_solidity", "keyword")
        }

        #[test]
        fn string() -> Result<()> {
            run("syntax/unsupported_experimental_solidity", "string")
        }
    }

    mod version_pragma {
        use super::*;

        #[test]
        fn comparators_without_whitespace() -> Result<()> {
            run("syntax/version_pragma", "comparators_without_whitespace")
        }

        #[test]
        fn escaped_string_literal() -> Result<()> {
            run("syntax/version_pragma", "escaped_string_literal")
        }

        #[test]
        fn keyword_without_whitespace() -> Result<()> {
            run("syntax/version_pragma", "keyword_without_whitespace")
        }

        #[test]
        fn large_component() -> Result<()> {
            run("syntax/version_pragma", "large_component")
        }

        #[test]
        fn leading_zero() -> Result<()> {
            run("syntax/version_pragma", "leading_zero")
        }

        #[test]
        fn repeated_wildcard_characters() -> Result<()> {
            run("syntax/version_pragma", "repeated_wildcard_characters")
        }

        #[test]
        fn trivia_between_components() -> Result<()> {
            run("syntax/version_pragma", "trivia_between_components")
        }
    }
}

mod type_system {
    use super::*;

    mod array_length {
        use super::*;

        #[test]
        fn address_constant_length() -> Result<()> {
            run("type_system/array_length", "address_constant_length")
        }

        #[test]
        fn address_literal() -> Result<()> {
            run("type_system/array_length", "address_literal")
        }

        #[test]
        fn address_literal_arithmetic() -> Result<()> {
            run("type_system/array_length", "address_literal_arithmetic")
        }

        #[test]
        fn arithmetic_overflow() -> Result<()> {
            run("type_system/array_length", "arithmetic_overflow")
        }

        #[test]
        fn arithmetic_overflow_binary() -> Result<()> {
            run("type_system/array_length", "arithmetic_overflow_binary")
        }

        #[test]
        fn cast() -> Result<()> {
            run("type_system/array_length", "cast")
        }

        #[test]
        fn catch_parameter_shadows_constant() -> Result<()> {
            run(
                "type_system/array_length",
                "catch_parameter_shadows_constant",
            )
        }

        #[test]
        fn compound_expression() -> Result<()> {
            run("type_system/array_length", "compound_expression")
        }

        #[test]
        fn constant_in_function_body() -> Result<()> {
            run("type_system/array_length", "constant_in_function_body")
        }

        #[test]
        fn division_by_zero() -> Result<()> {
            run("type_system/array_length", "division_by_zero")
        }

        #[test]
        fn error_parameter_shadows_constant_in_signature() -> Result<()> {
            run(
                "type_system/array_length",
                "error_parameter_shadows_constant_in_signature",
            )
        }

        #[test]
        fn event_parameter_shadows_constant_in_signature() -> Result<()> {
            run(
                "type_system/array_length",
                "event_parameter_shadows_constant_in_signature",
            )
        }

        #[test]
        fn for_init_shadows_constant() -> Result<()> {
            run("type_system/array_length", "for_init_shadows_constant")
        }

        #[test]
        fn forward_reference() -> Result<()> {
            run("type_system/array_length", "forward_reference")
        }

        #[test]
        fn fractional() -> Result<()> {
            run("type_system/array_length", "fractional")
        }

        #[test]
        fn function_call_constant() -> Result<()> {
            run("type_system/array_length", "function_call_constant")
        }

        #[test]
        fn function_value() -> Result<()> {
            run("type_system/array_length", "function_value")
        }

        #[test]
        fn huge_literal_in_constant() -> Result<()> {
            run("type_system/array_length", "huge_literal_in_constant")
        }

        #[test]
        fn huge_scientific_literal() -> Result<()> {
            run("type_system/array_length", "huge_scientific_literal")
        }

        #[test]
        fn incompatible_operator() -> Result<()> {
            run("type_system/array_length", "incompatible_operator")
        }

        #[test]
        fn incompatible_operator_rational() -> Result<()> {
            run("type_system/array_length", "incompatible_operator_rational")
        }

        #[test]
        fn innermost_operation() -> Result<()> {
            run("type_system/array_length", "innermost_operation")
        }

        #[test]
        fn literal_fractional_division() -> Result<()> {
            run("type_system/array_length", "literal_fractional_division")
        }

        #[test]
        fn local_shadows_constant() -> Result<()> {
            run("type_system/array_length", "local_shadows_constant")
        }

        #[test]
        fn local_shadows_constant_in_function_type() -> Result<()> {
            run(
                "type_system/array_length",
                "local_shadows_constant_in_function_type",
            )
        }

        #[test]
        fn local_variable_length() -> Result<()> {
            run("type_system/array_length", "local_variable_length")
        }

        #[test]
        fn modifier_parameter_shadows_constant() -> Result<()> {
            run(
                "type_system/array_length",
                "modifier_parameter_shadows_constant",
            )
        }

        #[test]
        fn named_return_shadows_constant() -> Result<()> {
            run("type_system/array_length", "named_return_shadows_constant")
        }

        #[test]
        fn named_return_shadows_constant_declared_later() -> Result<()> {
            run(
                "type_system/array_length",
                "named_return_shadows_constant_declared_later",
            )
        }

        #[test]
        fn named_return_shadows_constant_in_parameter() -> Result<()> {
            run(
                "type_system/array_length",
                "named_return_shadows_constant_in_parameter",
            )
        }

        #[test]
        fn negative() -> Result<()> {
            run("type_system/array_length", "negative")
        }

        #[test]
        fn negative_exponent() -> Result<()> {
            run("type_system/array_length", "negative_exponent")
        }

        #[test]
        fn non_integer_value() -> Result<()> {
            run("type_system/array_length", "non_integer_value")
        }

        #[test]
        fn not_constant() -> Result<()> {
            run("type_system/array_length", "not_constant")
        }

        #[test]
        fn overloaded_function() -> Result<()> {
            run("type_system/array_length", "overloaded_function")
        }

        #[test]
        fn parameter_length() -> Result<()> {
            run("type_system/array_length", "parameter_length")
        }

        #[test]
        fn parameter_shadows_constant() -> Result<()> {
            run("type_system/array_length", "parameter_shadows_constant")
        }

        #[test]
        fn parameter_shadows_constant_in_signature() -> Result<()> {
            run(
                "type_system/array_length",
                "parameter_shadows_constant_in_signature",
            )
        }

        #[test]
        fn public_constant_forward_reference() -> Result<()> {
            run(
                "type_system/array_length",
                "public_constant_forward_reference",
            )
        }

        #[test]
        fn public_constant_length() -> Result<()> {
            run("type_system/array_length", "public_constant_length")
        }

        #[test]
        fn too_large() -> Result<()> {
            run("type_system/array_length", "too_large")
        }

        #[test]
        fn try_return_variable_shadows_constant() -> Result<()> {
            run(
                "type_system/array_length",
                "try_return_variable_shadows_constant",
            )
        }

        #[test]
        fn try_return_variable_shadows_constant_in_signature() -> Result<()> {
            run(
                "type_system/array_length",
                "try_return_variable_shadows_constant_in_signature",
            )
        }

        #[test]
        fn unchecked_local_shadows_constant() -> Result<()> {
            run(
                "type_system/array_length",
                "unchecked_local_shadows_constant",
            )
        }

        #[test]
        fn valid() -> Result<()> {
            run("type_system/array_length", "valid")
        }

        #[test]
        fn zero() -> Result<()> {
            run("type_system/array_length", "zero")
        }

        #[test]
        fn zero_one_and_minus_one_to_powers_beyond_32_bits() -> Result<()> {
            run(
                "type_system/array_length",
                "zero_one_and_minus_one_to_powers_beyond_32_bits",
            )
        }

        #[test]
        fn zero_to_a_negative_power() -> Result<()> {
            run("type_system/array_length", "zero_to_a_negative_power")
        }
    }

    mod array_literal_holds_mapping {
        use super::*;

        #[test]
        fn array_of_mappings() -> Result<()> {
            run(
                "type_system/array_literal_holds_mapping",
                "array_of_mappings",
            )
        }

        #[test]
        fn mapping() -> Result<()> {
            run("type_system/array_literal_holds_mapping", "mapping")
        }

        #[test]
        fn struct_with_mapping() -> Result<()> {
            run(
                "type_system/array_literal_holds_mapping",
                "struct_with_mapping",
            )
        }

        #[test]
        fn struct_without_mapping() -> Result<()> {
            run(
                "type_system/array_literal_holds_mapping",
                "struct_without_mapping",
            )
        }
    }

    mod array_literal_type_not_nameable {
        use super::*;

        #[test]
        fn internal_function() -> Result<()> {
            run(
                "type_system/array_literal_type_not_nameable",
                "internal_function",
            )
        }

        #[test]
        fn library_function() -> Result<()> {
            run(
                "type_system/array_literal_type_not_nameable",
                "library_function",
            )
        }

        #[test]
        fn tuple_item() -> Result<()> {
            run("type_system/array_literal_type_not_nameable", "tuple_item")
        }
    }

    mod call_options_already_set {
        use super::*;

        #[test]
        fn address_call() -> Result<()> {
            run("type_system/call_options_already_set", "address_call")
        }

        #[test]
        fn external_call() -> Result<()> {
            run("type_system/call_options_already_set", "external_call")
        }

        #[test]
        fn internal_function() -> Result<()> {
            run("type_system/call_options_already_set", "internal_function")
        }

        #[test]
        fn new_expression() -> Result<()> {
            run("type_system/call_options_already_set", "new_expression")
        }

        #[test]
        fn parenthesized_external_call() -> Result<()> {
            run(
                "type_system/call_options_already_set",
                "parenthesized_external_call",
            )
        }

        #[test]
        fn uncalled_external_function() -> Result<()> {
            run(
                "type_system/call_options_already_set",
                "uncalled_external_function",
            )
        }
    }

    mod call_options_not_allowed {
        use super::*;

        #[test]
        fn array_creation() -> Result<()> {
            run("type_system/call_options_not_allowed", "array_creation")
        }

        #[test]
        fn bound_library_function() -> Result<()> {
            run(
                "type_system/call_options_not_allowed",
                "bound_library_function",
            )
        }

        #[test]
        fn built_in_function() -> Result<()> {
            run("type_system/call_options_not_allowed", "built_in_function")
        }

        #[test]
        fn built_in_namespace() -> Result<()> {
            run("type_system/call_options_not_allowed", "built_in_namespace")
        }

        #[test]
        fn event_without_emit() -> Result<()> {
            run("type_system/call_options_not_allowed", "event_without_emit")
        }

        #[test]
        fn free_function() -> Result<()> {
            run("type_system/call_options_not_allowed", "free_function")
        }

        #[test]
        fn internal_function() -> Result<()> {
            run("type_system/call_options_not_allowed", "internal_function")
        }

        #[test]
        fn library_function() -> Result<()> {
            run("type_system/call_options_not_allowed", "library_function")
        }

        #[test]
        fn modifier() -> Result<()> {
            run("type_system/call_options_not_allowed", "modifier")
        }

        #[test]
        fn overloaded_internal_function() -> Result<()> {
            run(
                "type_system/call_options_not_allowed",
                "overloaded_internal_function",
            )
        }

        #[test]
        fn public_function_by_name() -> Result<()> {
            run(
                "type_system/call_options_not_allowed",
                "public_function_by_name",
            )
        }

        #[test]
        fn this_operand() -> Result<()> {
            run("type_system/call_options_not_allowed", "this_operand")
        }

        #[test]
        fn type_conversion() -> Result<()> {
            run("type_system/call_options_not_allowed", "type_conversion")
        }

        #[test]
        fn value_operand() -> Result<()> {
            run("type_system/call_options_not_allowed", "value_operand")
        }

        #[test]
        fn value_operand_called() -> Result<()> {
            run(
                "type_system/call_options_not_allowed",
                "value_operand_called",
            )
        }
    }

    mod cannot_call_via_contract_type_name {
        use super::*;

        #[test]
        fn base_constructor_argument() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "base_constructor_argument",
            )
        }

        #[test]
        fn external_base() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "external_base",
            )
        }

        #[test]
        fn foreign_contract() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "foreign_contract",
            )
        }

        #[test]
        fn free_function() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "free_function",
            )
        }

        #[test]
        fn named_arguments() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "named_arguments",
            )
        }

        #[test]
        fn overloaded() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "overloaded",
            )
        }

        #[test]
        fn overloaded_internal_selected() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "overloaded_internal_selected",
            )
        }

        #[test]
        fn overloaded_public_selected() -> Result<()> {
            run(
                "type_system/cannot_call_via_contract_type_name",
                "overloaded_public_selected",
            )
        }
    }

    mod component_without_value {
        use super::*;

        #[test]
        fn array_literal_built_in() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_built_in",
            )
        }

        #[test]
        fn array_literal_destructuring_assignment() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_destructuring_assignment",
            )
        }

        #[test]
        fn array_literal_empty_tuple() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_empty_tuple",
            )
        }

        #[test]
        fn array_literal_error() -> Result<()> {
            run("type_system/component_without_value", "array_literal_error")
        }

        #[test]
        fn array_literal_event() -> Result<()> {
            run("type_system/component_without_value", "array_literal_event")
        }

        #[test]
        fn array_literal_first_item() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_first_item",
            )
        }

        #[test]
        fn array_literal_item_with_value() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_item_with_value",
            )
        }

        #[test]
        fn array_literal_later_item() -> Result<()> {
            run(
                "type_system/component_without_value",
                "array_literal_later_item",
            )
        }

        #[test]
        fn single_assignment_with_value() -> Result<()> {
            run(
                "type_system/component_without_value",
                "single_assignment_with_value",
            )
        }

        #[test]
        fn tuple_assignment_target() -> Result<()> {
            run(
                "type_system/component_without_value",
                "tuple_assignment_target",
            )
        }

        #[test]
        fn tuple_components() -> Result<()> {
            run("type_system/component_without_value", "tuple_components")
        }

        #[test]
        fn tuple_components_with_values() -> Result<()> {
            run(
                "type_system/component_without_value",
                "tuple_components_with_values",
            )
        }

        #[test]
        fn tuple_destructuring_assignment() -> Result<()> {
            run(
                "type_system/component_without_value",
                "tuple_destructuring_assignment",
            )
        }

        #[test]
        fn tuple_error() -> Result<()> {
            run("type_system/component_without_value", "tuple_error")
        }

        #[test]
        fn tuple_event() -> Result<()> {
            run("type_system/component_without_value", "tuple_event")
        }

        #[test]
        fn tuple_nested() -> Result<()> {
            run("type_system/component_without_value", "tuple_nested")
        }

        #[test]
        fn tuple_parenthesized() -> Result<()> {
            run("type_system/component_without_value", "tuple_parenthesized")
        }
    }

    mod compound_assignment_to_tuple {
        use super::*;

        #[test]
        fn accepted_parenthesised() -> Result<()> {
            run(
                "type_system/compound_assignment_to_tuple",
                "accepted_parenthesised",
            )
        }

        #[test]
        fn tuple() -> Result<()> {
            run("type_system/compound_assignment_to_tuple", "tuple")
        }
    }

    mod contract_too_large_for_storage {
        use super::*;

        #[test]
        fn inherited_variables() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "inherited_variables",
            )
        }

        #[test]
        fn nested_struct() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "nested_struct",
            )
        }

        #[test]
        fn non_zero_base_slot() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "non_zero_base_slot",
            )
        }

        #[test]
        fn own_variables() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "own_variables",
            )
        }

        #[test]
        fn packed_array() -> Result<()> {
            run("type_system/contract_too_large_for_storage", "packed_array")
        }

        #[test]
        fn packed_struct() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "packed_struct",
            )
        }

        #[test]
        fn packed_values() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "packed_values",
            )
        }

        #[test]
        fn partial_last_slot() -> Result<()> {
            run(
                "type_system/contract_too_large_for_storage",
                "partial_last_slot",
            )
        }
    }

    mod empty_array_literal {
        use super::*;

        #[test]
        fn local_variable_initializer() -> Result<()> {
            run(
                "type_system/empty_array_literal",
                "local_variable_initializer",
            )
        }

        #[test]
        fn local_variable_initializer_nested() -> Result<()> {
            run(
                "type_system/empty_array_literal",
                "local_variable_initializer_nested",
            )
        }
    }

    mod encoded_arguments_not_inline_tuple {
        use super::*;

        #[test]
        fn tuple_returning_call() -> Result<()> {
            run(
                "type_system/encoded_arguments_not_inline_tuple",
                "tuple_returning_call",
            )
        }
    }

    mod explicit_conversion_not_allowed {
        use super::*;

        #[test]
        fn address_to_library() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "address_to_library",
            )
        }

        #[test]
        fn array_element_type_change() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "array_element_type_change",
            )
        }

        #[test]
        fn array_element_type_widening() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "array_element_type_widening",
            )
        }

        #[test]
        fn bytes_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "bytes_to_fixed_bytes",
            )
        }

        #[test]
        fn calldata_slice_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "calldata_slice_to_fixed_bytes",
            )
        }

        #[test]
        fn calldata_slice_to_string() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "calldata_slice_to_string",
            )
        }

        #[test]
        fn contract_type_name_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "contract_type_name_to_address",
            )
        }

        #[test]
        fn decoded_address_to_payable_contract() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "decoded_address_to_payable_contract",
            )
        }

        #[test]
        fn elementary_type_name_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "elementary_type_name_to_address",
            )
        }

        #[test]
        fn enum_to_other_enum() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "enum_to_other_enum",
            )
        }

        #[test]
        fn enum_to_signed_integer() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "enum_to_signed_integer",
            )
        }

        #[test]
        fn error_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "error_to_fixed_bytes",
            )
        }

        #[test]
        fn event_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "event_to_fixed_bytes",
            )
        }

        #[test]
        fn external_function_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "external_function_to_address",
            )
        }

        #[test]
        fn external_function_to_integer() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "external_function_to_integer",
            )
        }

        #[test]
        fn fixed_bytes_to_address_width() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "fixed_bytes_to_address_width",
            )
        }

        #[test]
        fn fixed_bytes_to_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "fixed_bytes_to_bytes",
            )
        }

        #[test]
        fn fixed_bytes_to_integer_width() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "fixed_bytes_to_integer_width",
            )
        }

        #[test]
        fn fixed_point_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "fixed_point_to_fixed_bytes",
            )
        }

        #[test]
        fn fixed_size_storage_array_to_dynamic() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "fixed_size_storage_array_to_dynamic",
            )
        }

        #[test]
        fn integer_literal_out_of_range() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_literal_out_of_range",
            )
        }

        #[test]
        fn integer_literal_to_fixed_point() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_literal_to_fixed_point",
            )
        }

        #[test]
        fn integer_sign_and_width_change() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_sign_and_width_change",
            )
        }

        #[test]
        fn integer_to_bool() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_to_bool",
            )
        }

        #[test]
        fn integer_to_narrower_fixed_point() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_to_narrower_fixed_point",
            )
        }

        #[test]
        fn integer_to_payable_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_to_payable_address",
            )
        }

        #[test]
        fn integer_to_wider_fixed_point() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "integer_to_wider_fixed_point",
            )
        }

        #[test]
        fn internal_function_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "internal_function_to_address",
            )
        }

        #[test]
        fn library_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "library_to_address",
            )
        }

        #[test]
        fn literal_out_of_enum_range() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "literal_out_of_enum_range",
            )
        }

        #[test]
        fn literal_to_byte_array() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "literal_to_byte_array",
            )
        }

        #[test]
        fn negative_literal_to_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "negative_literal_to_address",
            )
        }

        #[test]
        fn negative_literal_to_user_defined_value_type() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "negative_literal_to_user_defined_value_type",
            )
        }

        #[test]
        fn non_payable_address_to_payable_base() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "non_payable_address_to_payable_base",
            )
        }

        #[test]
        fn non_payable_address_to_payable_contract() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "non_payable_address_to_payable_contract",
            )
        }

        #[test]
        fn odd_length_hex_literal_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "odd_length_hex_literal_to_fixed_bytes",
            )
        }

        #[test]
        fn payable_address_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "payable_address_to_fixed_bytes",
            )
        }

        #[test]
        fn payable_address_to_integer() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "payable_address_to_integer",
            )
        }

        #[test]
        fn reference_to_value_type() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "reference_to_value_type",
            )
        }

        #[test]
        fn string_literal_too_long() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "string_literal_too_long",
            )
        }

        #[test]
        fn string_to_contract() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "string_to_contract",
            )
        }

        #[test]
        fn string_to_fixed_bytes() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "string_to_fixed_bytes",
            )
        }

        #[test]
        fn this_to_payable_address() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "this_to_payable_address",
            )
        }

        #[test]
        fn unrelated_contract() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "unrelated_contract",
            )
        }

        #[test]
        fn user_defined_value_type_from_underlying() -> Result<()> {
            run(
                "type_system/explicit_conversion_not_allowed",
                "user_defined_value_type_from_underlying",
            )
        }
    }

    mod expression_not_a_value {
        use super::*;

        #[test]
        fn abi_decode_array_literal_type_name() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "abi_decode_array_literal_type_name",
            )
        }

        #[test]
        fn array_literal_item() -> Result<()> {
            run("type_system/expression_not_a_value", "array_literal_item")
        }

        #[test]
        fn array_literal_magic_variable() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "array_literal_magic_variable",
            )
        }

        #[test]
        fn array_literal_type_expression() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "array_literal_type_expression",
            )
        }

        #[test]
        fn array_literal_type_name() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "array_literal_type_name",
            )
        }

        #[test]
        fn assigned_type_name() -> Result<()> {
            run("type_system/expression_not_a_value", "assigned_type_name")
        }

        #[test]
        fn base_constructor_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "base_constructor_argument",
            )
        }

        #[test]
        fn built_in_function() -> Result<()> {
            run("type_system/expression_not_a_value", "built_in_function")
        }

        #[test]
        fn built_in_namespace() -> Result<()> {
            run("type_system/expression_not_a_value", "built_in_namespace")
        }

        #[test]
        fn built_in_type_name_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "built_in_type_name_argument",
            )
        }

        #[test]
        fn call_argument() -> Result<()> {
            run("type_system/expression_not_a_value", "call_argument")
        }

        #[test]
        fn call_option_value() -> Result<()> {
            run("type_system/expression_not_a_value", "call_option_value")
        }

        #[test]
        fn condition() -> Result<()> {
            run("type_system/expression_not_a_value", "condition")
        }

        #[test]
        fn conditional_elementary_type_name_branches() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "conditional_elementary_type_name_branches",
            )
        }

        #[test]
        fn conditional_tuple_of_type_names() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "conditional_tuple_of_type_names",
            )
        }

        #[test]
        fn conditional_type_name_branch() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "conditional_type_name_branch",
            )
        }

        #[test]
        fn constant_initializer() -> Result<()> {
            run("type_system/expression_not_a_value", "constant_initializer")
        }

        #[test]
        fn deleted_type_name() -> Result<()> {
            run("type_system/expression_not_a_value", "deleted_type_name")
        }

        #[test]
        fn emit_argument() -> Result<()> {
            run("type_system/expression_not_a_value", "emit_argument")
        }

        #[test]
        fn function_declaration_built_in_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "function_declaration_built_in_argument",
            )
        }

        #[test]
        fn incremented_type_name() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "incremented_type_name",
            )
        }

        #[test]
        fn index_access_index() -> Result<()> {
            run("type_system/expression_not_a_value", "index_access_index")
        }

        #[test]
        fn inheritance_specifier_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "inheritance_specifier_argument",
            )
        }

        #[test]
        fn lhs_tuple_component() -> Result<()> {
            run("type_system/expression_not_a_value", "lhs_tuple_component")
        }

        #[test]
        fn lhs_tuple_type_name_component() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "lhs_tuple_type_name_component",
            )
        }

        #[test]
        fn library_name_conversion() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "library_name_conversion",
            )
        }

        #[test]
        fn logical_operator_operand() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "logical_operator_operand",
            )
        }

        #[test]
        fn loop_condition() -> Result<()> {
            run("type_system/expression_not_a_value", "loop_condition")
        }

        #[test]
        fn modifier_invocation_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "modifier_invocation_argument",
            )
        }

        #[test]
        fn modifier_placeholder() -> Result<()> {
            run("type_system/expression_not_a_value", "modifier_placeholder")
        }

        #[test]
        fn module_aliases() -> Result<()> {
            run("type_system/expression_not_a_value", "module_aliases")
        }

        #[test]
        fn named_argument() -> Result<()> {
            run("type_system/expression_not_a_value", "named_argument")
        }

        #[test]
        fn nested_tuple_type_name_component() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "nested_tuple_type_name_component",
            )
        }

        #[test]
        fn operator_operand() -> Result<()> {
            run("type_system/expression_not_a_value", "operator_operand")
        }

        #[test]
        fn returned_tuple_of_type_names() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "returned_tuple_of_type_names",
            )
        }

        #[test]
        fn revert_argument() -> Result<()> {
            run("type_system/expression_not_a_value", "revert_argument")
        }

        #[test]
        fn state_variable_initializer() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "state_variable_initializer",
            )
        }

        #[test]
        fn statement_address_transfer() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "statement_address_transfer",
            )
        }

        #[test]
        fn statement_array_pop() -> Result<()> {
            run("type_system/expression_not_a_value", "statement_array_pop")
        }

        #[test]
        fn statement_built_in_function() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "statement_built_in_function",
            )
        }

        #[test]
        fn statement_built_in_member() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "statement_built_in_member",
            )
        }

        #[test]
        fn statement_built_in_namespace() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "statement_built_in_namespace",
            )
        }

        #[test]
        fn statement_for_iterator() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "statement_for_iterator",
            )
        }

        #[test]
        fn statement_super() -> Result<()> {
            run("type_system/expression_not_a_value", "statement_super")
        }

        #[test]
        fn super_reference() -> Result<()> {
            run("type_system/expression_not_a_value", "super_reference")
        }

        #[test]
        fn tuple_component() -> Result<()> {
            run("type_system/expression_not_a_value", "tuple_component")
        }

        #[test]
        fn tuple_with_type_name_and_value() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "tuple_with_type_name_and_value",
            )
        }

        #[test]
        fn type_name_call_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_call_argument",
            )
        }

        #[test]
        fn type_name_index_access_operand() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_index_access_operand",
            )
        }

        #[test]
        fn type_name_initializer() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_initializer",
            )
        }

        #[test]
        fn type_name_operator_operand() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_operator_operand",
            )
        }

        #[test]
        fn type_name_overloaded_call_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_overloaded_call_argument",
            )
        }

        #[test]
        fn type_name_struct_constructor_argument() -> Result<()> {
            run(
                "type_system/expression_not_a_value",
                "type_name_struct_constructor_argument",
            )
        }

        #[test]
        fn uncalled_new() -> Result<()> {
            run("type_system/expression_not_a_value", "uncalled_new")
        }
    }

    mod expression_not_an_lvalue {
        use super::*;

        #[test]
        fn accepted_array_push_reference() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "accepted_array_push_reference",
            )
        }

        #[test]
        fn accepted_function_type_variable() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "accepted_function_type_variable",
            )
        }

        #[test]
        fn accepted_locations() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "accepted_locations")
        }

        #[test]
        fn accepted_storage_pointer_member() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "accepted_storage_pointer_member",
            )
        }

        #[test]
        fn accepted_tuple_destructuring() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "accepted_tuple_destructuring",
            )
        }

        #[test]
        fn accepted_write_operators() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "accepted_write_operators",
            )
        }

        #[test]
        fn array_length() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "array_length")
        }

        #[test]
        fn array_push_with_argument() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "array_push_with_argument",
            )
        }

        #[test]
        fn built_in_member() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "built_in_member")
        }

        #[test]
        fn call_result() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "call_result")
        }

        #[test]
        fn calldata_slice() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "calldata_slice")
        }

        #[test]
        fn conditional_expression() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "conditional_expression",
            )
        }

        #[test]
        fn creation_code() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "creation_code")
        }

        #[test]
        fn deleted_function_name() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "deleted_function_name",
            )
        }

        #[test]
        fn enum_member() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "enum_member")
        }

        #[test]
        fn external_state_variable() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "external_state_variable",
            )
        }

        #[test]
        fn fixed_bytes_element() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "fixed_bytes_element",
            )
        }

        #[test]
        fn fixed_bytes_element_delete() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "fixed_bytes_element_delete",
            )
        }

        #[test]
        fn function_name() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "function_name")
        }

        #[test]
        fn incremented_call_result() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "incremented_call_result",
            )
        }

        #[test]
        fn inline_array_assignment() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_assignment",
            )
        }

        #[test]
        fn inline_array_delete() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_delete",
            )
        }

        #[test]
        fn inline_array_increment() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_increment",
            )
        }

        #[test]
        fn inline_array_item_without_value() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_item_without_value",
            )
        }

        #[test]
        fn inline_array_items_without_common_type() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_items_without_common_type",
            )
        }

        #[test]
        fn inline_array_nested() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_nested",
            )
        }

        #[test]
        fn inline_array_tuple_component() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_tuple_component",
            )
        }

        #[test]
        fn inline_array_tuple_item() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "inline_array_tuple_item",
            )
        }

        #[test]
        fn nested_tuple_component() -> Result<()> {
            run(
                "type_system/expression_not_an_lvalue",
                "nested_tuple_component",
            )
        }

        #[test]
        fn operator_result() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "operator_result")
        }

        #[test]
        fn tuple_component() -> Result<()> {
            run("type_system/expression_not_an_lvalue", "tuple_component")
        }
    }

    mod expression_not_callable {
        use super::*;

        #[test]
        fn built_in_object() -> Result<()> {
            run("type_system/expression_not_callable", "built_in_object")
        }

        #[test]
        fn enum_value() -> Result<()> {
            run("type_system/expression_not_callable", "enum_value")
        }

        #[test]
        fn import_alias() -> Result<()> {
            run("type_system/expression_not_callable", "import_alias")
        }

        #[test]
        fn integer_literal() -> Result<()> {
            run("type_system/expression_not_callable", "integer_literal")
        }

        #[test]
        fn mapping() -> Result<()> {
            run("type_system/expression_not_callable", "mapping")
        }

        #[test]
        fn named_arguments() -> Result<()> {
            run("type_system/expression_not_callable", "named_arguments")
        }

        #[test]
        fn super_with_arguments() -> Result<()> {
            run(
                "type_system/expression_not_callable",
                "super_with_arguments",
            )
        }

        #[test]
        fn super_without_arguments() -> Result<()> {
            run(
                "type_system/expression_not_callable",
                "super_without_arguments",
            )
        }

        #[test]
        fn this_expression() -> Result<()> {
            run("type_system/expression_not_callable", "this_expression")
        }
    }

    mod expression_not_indexable {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("type_system/expression_not_indexable", "function")
        }

        #[test]
        fn integer() -> Result<()> {
            run("type_system/expression_not_indexable", "integer")
        }

        #[test]
        fn this_expression() -> Result<()> {
            run("type_system/expression_not_indexable", "this_expression")
        }
    }

    mod expression_not_sliceable {
        use super::*;

        #[test]
        fn bytes_array() -> Result<()> {
            run("type_system/expression_not_sliceable", "bytes_array")
        }

        #[test]
        fn fixed_bytes() -> Result<()> {
            run("type_system/expression_not_sliceable", "fixed_bytes")
        }

        #[test]
        fn fixed_size_calldata_array() -> Result<()> {
            run(
                "type_system/expression_not_sliceable",
                "fixed_size_calldata_array",
            )
        }

        #[test]
        fn mapping() -> Result<()> {
            run("type_system/expression_not_sliceable", "mapping")
        }

        #[test]
        fn memory_array() -> Result<()> {
            run("type_system/expression_not_sliceable", "memory_array")
        }

        #[test]
        fn nested_array() -> Result<()> {
            run("type_system/expression_not_sliceable", "nested_array")
        }

        #[test]
        fn storage_string() -> Result<()> {
            run("type_system/expression_not_sliceable", "storage_string")
        }

        #[test]
        fn struct_array() -> Result<()> {
            run("type_system/expression_not_sliceable", "struct_array")
        }

        #[test]
        fn type_name() -> Result<()> {
            run("type_system/expression_not_sliceable", "type_name")
        }
    }

    #[test]
    fn fallback_function_mutability() -> Result<()> {
        run("type_system", "fallback_function_mutability")
    }

    #[test]
    fn fallback_function_signature() -> Result<()> {
        run("type_system", "fallback_function_signature")
    }

    mod getter_without_return_values {
        use super::*;

        #[test]
        fn mapping_value() -> Result<()> {
            run("type_system/getter_without_return_values", "mapping_value")
        }

        #[test]
        fn only_array_members() -> Result<()> {
            run(
                "type_system/getter_without_return_values",
                "only_array_members",
            )
        }

        #[test]
        fn only_mapping_members() -> Result<()> {
            run(
                "type_system/getter_without_return_values",
                "only_mapping_members",
            )
        }
    }

    mod incompatible_array_literal_items {
        use super::*;

        #[test]
        fn bool_and_number() -> Result<()> {
            run(
                "type_system/incompatible_array_literal_items",
                "bool_and_number",
            )
        }

        #[test]
        fn integer_signs() -> Result<()> {
            run(
                "type_system/incompatible_array_literal_items",
                "integer_signs",
            )
        }

        #[test]
        fn item_already_reported() -> Result<()> {
            run(
                "type_system/incompatible_array_literal_items",
                "item_already_reported",
            )
        }

        #[test]
        fn lifted_item_type() -> Result<()> {
            run(
                "type_system/incompatible_array_literal_items",
                "lifted_item_type",
            )
        }

        #[test]
        fn mismatch_before_failing_item() -> Result<()> {
            run(
                "type_system/incompatible_array_literal_items",
                "mismatch_before_failing_item",
            )
        }
    }

    mod incompatible_conditional_branches {
        use super::*;

        #[test]
        fn byte_array_and_hex_literal() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "byte_array_and_hex_literal",
            )
        }

        #[test]
        fn byte_array_and_literal_zero() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "byte_array_and_literal_zero",
            )
        }

        #[test]
        fn compound_tuple_assignment_branch() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "compound_tuple_assignment_branch",
            )
        }

        #[test]
        fn distinct_library_functions() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "distinct_library_functions",
            )
        }

        #[test]
        fn fixed_size_reference_array_across_locations() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "fixed_size_reference_array_across_locations",
            )
        }

        #[test]
        fn function_visibility_and_mutability() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "function_visibility_and_mutability",
            )
        }

        #[test]
        fn integer_and_narrower_fixed_point() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "integer_and_narrower_fixed_point",
            )
        }

        #[test]
        fn integer_and_wider_fixed_point() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "integer_and_wider_fixed_point",
            )
        }

        #[test]
        fn integer_sign_branches() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "integer_sign_branches",
            )
        }

        #[test]
        fn mapping_value_types() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "mapping_value_types",
            )
        }

        #[test]
        fn rational_and_integer_branches() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "rational_and_integer_branches",
            )
        }

        #[test]
        fn tuple_assignment_and_empty_call() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignment_and_empty_call",
            )
        }

        #[test]
        fn tuple_assignment_and_scalar_assignment() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignment_and_scalar_assignment",
            )
        }

        #[test]
        fn tuple_assignment_and_tuple_literal() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignment_and_tuple_literal",
            )
        }

        #[test]
        fn tuple_assignments_of_different_arity() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignments_of_different_arity",
            )
        }

        #[test]
        fn tuple_assignments_of_different_types() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignments_of_different_types",
            )
        }

        #[test]
        fn tuple_assignments_of_same_arity() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_assignments_of_same_arity",
            )
        }

        #[test]
        fn tuple_element_widths() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_element_widths",
            )
        }

        #[test]
        fn tuple_with_unresolved_component() -> Result<()> {
            run(
                "type_system/incompatible_conditional_branches",
                "tuple_with_unresolved_component",
            )
        }
    }

    mod invalid_argument_type {
        use super::*;

        #[test]
        fn abi_decode_data() -> Result<()> {
            run("type_system/invalid_argument_type", "abi_decode_data")
        }

        #[test]
        fn base_constructor_invocation() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "base_constructor_invocation",
            )
        }

        #[test]
        fn built_in_abi_encode_with_selector() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "built_in_abi_encode_with_selector",
            )
        }

        #[test]
        fn built_in_abi_encode_with_signature() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "built_in_abi_encode_with_signature",
            )
        }

        #[test]
        fn built_in_address_transfer() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "built_in_address_transfer",
            )
        }

        #[test]
        fn built_in_assert() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_assert")
        }

        #[test]
        fn built_in_bytes_concat() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_bytes_concat")
        }

        #[test]
        fn built_in_bytes_concat_number_literal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "built_in_bytes_concat_number_literal",
            )
        }

        #[test]
        fn built_in_erc7201() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_erc7201")
        }

        #[test]
        fn built_in_keccak256() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_keccak256")
        }

        #[test]
        fn built_in_selfdestruct() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_selfdestruct")
        }

        #[test]
        fn built_in_string_concat() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "built_in_string_concat",
            )
        }

        #[test]
        fn built_in_unwrap() -> Result<()> {
            run("type_system/invalid_argument_type", "built_in_unwrap")
        }

        #[test]
        fn decoded_address_array_to_payable_array_parameter() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "decoded_address_array_to_payable_array_parameter",
            )
        }

        #[test]
        fn decoded_address_to_payable_parameter() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "decoded_address_to_payable_parameter",
            )
        }

        #[test]
        fn decoded_address_to_payable_struct_member() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "decoded_address_to_payable_struct_member",
            )
        }

        #[test]
        fn emit_event() -> Result<()> {
            run("type_system/invalid_argument_type", "emit_event")
        }

        #[test]
        fn emit_event_named() -> Result<()> {
            run("type_system/invalid_argument_type", "emit_event_named")
        }

        #[test]
        fn emit_qualified_event() -> Result<()> {
            run("type_system/invalid_argument_type", "emit_qualified_event")
        }

        #[test]
        fn event_without_emit() -> Result<()> {
            run("type_system/invalid_argument_type", "event_without_emit")
        }

        #[test]
        fn function_value() -> Result<()> {
            run("type_system/invalid_argument_type", "function_value")
        }

        #[test]
        fn getter_named_mapping_key() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "getter_named_mapping_key",
            )
        }

        #[test]
        fn getter_string_key_literal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "getter_string_key_literal",
            )
        }

        #[test]
        fn inheritance_type() -> Result<()> {
            run("type_system/invalid_argument_type", "inheritance_type")
        }

        #[test]
        fn internal_function() -> Result<()> {
            run("type_system/invalid_argument_type", "internal_function")
        }

        #[test]
        fn literal_out_of_range() -> Result<()> {
            run("type_system/invalid_argument_type", "literal_out_of_range")
        }

        #[test]
        fn memory_to_calldata_external_function_value() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "memory_to_calldata_external_function_value",
            )
        }

        #[test]
        fn memory_to_calldata_internal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "memory_to_calldata_internal",
            )
        }

        #[test]
        fn modifier_invocation() -> Result<()> {
            run("type_system/invalid_argument_type", "modifier_invocation")
        }

        #[test]
        fn modifier_invocation_calldata_parameter() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "modifier_invocation_calldata_parameter",
            )
        }

        #[test]
        fn named_argument() -> Result<()> {
            run("type_system/invalid_argument_type", "named_argument")
        }

        #[test]
        fn named_memory_to_calldata_internal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "named_memory_to_calldata_internal",
            )
        }

        #[test]
        fn named_string_literal_to_calldata_internal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "named_string_literal_to_calldata_internal",
            )
        }

        #[test]
        fn new_array_length() -> Result<()> {
            run("type_system/invalid_argument_type", "new_array_length")
        }

        #[test]
        fn new_bytes_length() -> Result<()> {
            run("type_system/invalid_argument_type", "new_bytes_length")
        }

        #[test]
        fn new_contract() -> Result<()> {
            run("type_system/invalid_argument_type", "new_contract")
        }

        #[test]
        fn new_contract_named() -> Result<()> {
            run("type_system/invalid_argument_type", "new_contract_named")
        }

        #[test]
        fn new_contract_with_call_options() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "new_contract_with_call_options",
            )
        }

        #[test]
        fn no_return_value() -> Result<()> {
            run("type_system/invalid_argument_type", "no_return_value")
        }

        #[test]
        fn require_error() -> Result<()> {
            run("type_system/invalid_argument_type", "require_error")
        }

        #[test]
        fn require_error_named() -> Result<()> {
            run("type_system/invalid_argument_type", "require_error_named")
        }

        #[test]
        fn revert_error() -> Result<()> {
            run("type_system/invalid_argument_type", "revert_error")
        }

        #[test]
        fn revert_qualified_error() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "revert_qualified_error",
            )
        }

        #[test]
        fn string_literal_to_calldata_external() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "string_literal_to_calldata_external",
            )
        }

        #[test]
        fn string_literal_to_calldata_external_function_value() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "string_literal_to_calldata_external_function_value",
            )
        }

        #[test]
        fn string_literal_to_calldata_internal() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "string_literal_to_calldata_internal",
            )
        }

        #[test]
        fn string_literal_to_calldata_internal_function_value() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "string_literal_to_calldata_internal_function_value",
            )
        }

        #[test]
        fn string_literal_to_calldata_public_library() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "string_literal_to_calldata_public_library",
            )
        }

        #[test]
        fn struct_construction() -> Result<()> {
            run("type_system/invalid_argument_type", "struct_construction")
        }

        #[test]
        fn struct_construction_named() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "struct_construction_named",
            )
        }

        #[test]
        fn struct_construction_other_struct() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "struct_construction_other_struct",
            )
        }

        #[test]
        fn struct_construction_qualified() -> Result<()> {
            run(
                "type_system/invalid_argument_type",
                "struct_construction_qualified",
            )
        }
    }

    mod invalid_base {
        use super::*;

        #[test]
        fn function() -> Result<()> {
            run("type_system/invalid_base", "function")
        }

        #[test]
        fn library() -> Result<()> {
            run("type_system/invalid_base", "library")
        }

        #[test]
        fn struct_with_arguments() -> Result<()> {
            run("type_system/invalid_base", "struct_with_arguments")
        }
    }

    mod invalid_decoded_types {
        use super::*;

        #[test]
        fn nested_tuple() -> Result<()> {
            run("type_system/invalid_decoded_types", "nested_tuple")
        }

        #[test]
        fn parenthesized_tuple() -> Result<()> {
            run("type_system/invalid_decoded_types", "parenthesized_tuple")
        }

        #[test]
        fn parenthesized_type_name() -> Result<()> {
            run(
                "type_system/invalid_decoded_types",
                "parenthesized_type_name",
            )
        }

        #[test]
        fn tuple_component_value() -> Result<()> {
            run("type_system/invalid_decoded_types", "tuple_component_value")
        }

        #[test]
        fn type_name_without_parentheses() -> Result<()> {
            run(
                "type_system/invalid_decoded_types",
                "type_name_without_parentheses",
            )
        }

        #[test]
        fn value() -> Result<()> {
            run("type_system/invalid_decoded_types", "value")
        }
    }

    mod invalid_encoded_argument_type {
        use super::*;

        #[test]
        fn component() -> Result<()> {
            run("type_system/invalid_encoded_argument_type", "component")
        }

        #[test]
        fn function_value_storage_to_calldata() -> Result<()> {
            run(
                "type_system/invalid_encoded_argument_type",
                "function_value_storage_to_calldata",
            )
        }

        #[test]
        fn storage_to_calldata() -> Result<()> {
            run(
                "type_system/invalid_encoded_argument_type",
                "storage_to_calldata",
            )
        }
    }

    mod invalid_encoded_function {
        use super::*;

        #[test]
        fn function_through_interface_name() -> Result<()> {
            run(
                "type_system/invalid_encoded_function",
                "function_through_interface_name",
            )
        }

        #[test]
        fn internal_function() -> Result<()> {
            run("type_system/invalid_encoded_function", "internal_function")
        }

        #[test]
        fn library_function() -> Result<()> {
            run("type_system/invalid_encoded_function", "library_function")
        }

        #[test]
        fn not_a_function() -> Result<()> {
            run("type_system/invalid_encoded_function", "not_a_function")
        }
    }

    mod invalid_getter_return_type {
        use super::*;

        #[test]
        fn external_function_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "external_function_valid",
            )
        }

        #[test]
        fn internal_function() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "internal_function",
            )
        }

        #[test]
        fn internal_function_mapping_value() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "internal_function_mapping_value",
            )
        }

        #[test]
        fn internal_function_struct_member() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "internal_function_struct_member",
            )
        }

        #[test]
        fn nested_struct_with_array_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_array_valid",
            )
        }

        #[test]
        fn nested_struct_with_fixed_size_array_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_fixed_size_array_valid",
            )
        }

        #[test]
        fn nested_struct_with_internal_function_array() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_internal_function_array",
            )
        }

        #[test]
        fn nested_struct_with_internal_function_fixed_size_array() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_internal_function_fixed_size_array",
            )
        }

        #[test]
        fn nested_struct_with_mapping() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_mapping",
            )
        }

        #[test]
        fn nested_struct_with_struct_array_with_mapping() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "nested_struct_with_struct_array_with_mapping",
            )
        }

        #[test]
        fn recursive_nested_struct() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "recursive_nested_struct",
            )
        }

        #[test]
        fn recursive_struct_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "recursive_struct_valid",
            )
        }

        #[test]
        fn recursive_through_function_type_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "recursive_through_function_type_valid",
            )
        }

        #[test]
        fn struct_array_with_mapping_omitted_valid() -> Result<()> {
            run(
                "type_system/invalid_getter_return_type",
                "struct_array_with_mapping_omitted_valid",
            )
        }
    }

    mod invalid_utf_8_string_literal {
        use super::*;

        #[test]
        fn escaped_string_to_string() -> Result<()> {
            run(
                "type_system/invalid_utf8_string_literal",
                "escaped_string_to_string",
            )
        }

        #[test]
        fn hex_string_to_string() -> Result<()> {
            run(
                "type_system/invalid_utf8_string_literal",
                "hex_string_to_string",
            )
        }
    }

    mod library_typed_public_state_variable {
        use super::*;

        #[test]
        fn array_element() -> Result<()> {
            run(
                "type_system/library_typed_public_state_variable",
                "array_element",
            )
        }

        #[test]
        fn direct() -> Result<()> {
            run("type_system/library_typed_public_state_variable", "direct")
        }

        #[test]
        fn mapping_value() -> Result<()> {
            run(
                "type_system/library_typed_public_state_variable",
                "mapping_value",
            )
        }

        #[test]
        fn nested_struct_member() -> Result<()> {
            run(
                "type_system/library_typed_public_state_variable",
                "nested_struct_member",
            )
        }

        #[test]
        fn struct_member() -> Result<()> {
            run(
                "type_system/library_typed_public_state_variable",
                "struct_member",
            )
        }
    }

    mod literal_too_large {
        use super::*;

        #[test]
        fn array_literal_among_items() -> Result<()> {
            run("type_system/literal_too_large", "array_literal_among_items")
        }

        #[test]
        fn array_literal_fraction_above_max() -> Result<()> {
            run(
                "type_system/literal_too_large",
                "array_literal_fraction_above_max",
            )
        }

        #[test]
        fn array_literal_fraction_below_min() -> Result<()> {
            run(
                "type_system/literal_too_large",
                "array_literal_fraction_below_min",
            )
        }

        #[test]
        fn array_literal_in_tuple_assignment() -> Result<()> {
            run(
                "type_system/literal_too_large",
                "array_literal_in_tuple_assignment",
            )
        }

        #[test]
        fn array_literal_single_item() -> Result<()> {
            run("type_system/literal_too_large", "array_literal_single_item")
        }

        #[test]
        fn conditional_branch() -> Result<()> {
            run("type_system/literal_too_large", "conditional_branch")
        }

        #[test]
        fn tuple_assignment_target() -> Result<()> {
            run("type_system/literal_too_large", "tuple_assignment_target")
        }

        #[test]
        fn tuple_component_above_max() -> Result<()> {
            run("type_system/literal_too_large", "tuple_component_above_max")
        }

        #[test]
        fn tuple_component_below_min() -> Result<()> {
            run("type_system/literal_too_large", "tuple_component_below_min")
        }

        #[test]
        fn tuple_component_bounds() -> Result<()> {
            run("type_system/literal_too_large", "tuple_component_bounds")
        }

        #[test]
        fn tuple_component_fraction_above_max() -> Result<()> {
            run(
                "type_system/literal_too_large",
                "tuple_component_fraction_above_max",
            )
        }

        #[test]
        fn tuple_component_fraction_below_min() -> Result<()> {
            run(
                "type_system/literal_too_large",
                "tuple_component_fraction_below_min",
            )
        }

        #[test]
        fn yul_max_value() -> Result<()> {
            run("type_system/literal_too_large", "yul_max_value")
        }

        #[test]
        fn yul_too_large() -> Result<()> {
            run("type_system/literal_too_large", "yul_too_large")
        }
    }

    mod missing_index {
        use super::*;

        #[test]
        fn array() -> Result<()> {
            run("type_system/missing_index", "array")
        }

        #[test]
        fn bytes_slice() -> Result<()> {
            run("type_system/missing_index", "bytes_slice")
        }

        #[test]
        fn fixed_bytes() -> Result<()> {
            run("type_system/missing_index", "fixed_bytes")
        }

        #[test]
        fn mapping() -> Result<()> {
            run("type_system/missing_index", "mapping")
        }
    }

    mod modifier_outside_function_header {
        use super::*;

        #[test]
        fn assigned() -> Result<()> {
            run("type_system/modifier_outside_function_header", "assigned")
        }

        #[test]
        fn bare_statement() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "bare_statement",
            )
        }

        #[test]
        fn called() -> Result<()> {
            run("type_system/modifier_outside_function_header", "called")
        }

        #[test]
        fn called_with_named_arguments() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "called_with_named_arguments",
            )
        }

        #[test]
        fn conditional_callee() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "conditional_callee",
            )
        }

        #[test]
        fn member_access_on_modifier() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "member_access_on_modifier",
            )
        }

        #[test]
        fn overridden() -> Result<()> {
            run("type_system/modifier_outside_function_header", "overridden")
        }

        #[test]
        fn this_member() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "this_member",
            )
        }

        #[test]
        fn tuple_component() -> Result<()> {
            run(
                "type_system/modifier_outside_function_header",
                "tuple_component",
            )
        }
    }

    mod named_arguments_in_conversion {
        use super::*;

        #[test]
        fn built_in_type() -> Result<()> {
            run("type_system/named_arguments_in_conversion", "built_in_type")
        }

        #[test]
        fn contract_type() -> Result<()> {
            run("type_system/named_arguments_in_conversion", "contract_type")
        }

        #[test]
        fn enum_type() -> Result<()> {
            run("type_system/named_arguments_in_conversion", "enum_type")
        }
    }

    mod named_arguments_to_built_in_function {
        use super::*;

        #[test]
        fn abi_decode() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "abi_decode",
            )
        }

        #[test]
        fn abi_encode() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "abi_encode",
            )
        }

        #[test]
        fn abi_encode_call() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "abi_encode_call",
            )
        }

        #[test]
        fn abi_encode_with_selector() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "abi_encode_with_selector",
            )
        }

        #[test]
        fn addmod() -> Result<()> {
            run("type_system/named_arguments_to_built_in_function", "addmod")
        }

        #[test]
        fn blockhash() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "blockhash",
            )
        }

        #[test]
        fn require() -> Result<()> {
            run(
                "type_system/named_arguments_to_built_in_function",
                "require",
            )
        }
    }

    mod number_literal_beyond_precision {
        use super::*;

        #[test]
        fn beyond_precision() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "beyond_precision",
            )
        }

        #[test]
        fn constant_initializer() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "constant_initializer",
            )
        }

        #[test]
        fn exponent_beyond_i32() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "exponent_beyond_i32",
            )
        }

        #[test]
        fn fractional_mantissa_beyond_precision() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "fractional_mantissa_beyond_precision",
            )
        }

        #[test]
        fn fractional_mantissa_with_negative_exponent_beyond_precision() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "fractional_mantissa_with_negative_exponent_beyond_precision",
            )
        }

        #[test]
        fn negative_exponent_beyond_precision() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "negative_exponent_beyond_precision",
            )
        }

        #[test]
        fn unit_applies_after_the_limit() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "unit_applies_after_the_limit",
            )
        }

        #[test]
        fn untyped_literal_uses() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "untyped_literal_uses",
            )
        }

        #[test]
        fn zero_with_any_exponent() -> Result<()> {
            run(
                "type_system/number_literal_beyond_precision",
                "zero_with_any_exponent",
            )
        }
    }

    mod partially_applied_function_used_as_value {
        use super::*;

        #[test]
        fn array_literal_bound_function() -> Result<()> {
            run(
                "type_system/partially_applied_function_used_as_value",
                "array_literal_bound_function",
            )
        }

        #[test]
        fn array_literal_bound_function_mixed() -> Result<()> {
            run(
                "type_system/partially_applied_function_used_as_value",
                "array_literal_bound_function_mixed",
            )
        }

        #[test]
        fn array_literal_call_options() -> Result<()> {
            run(
                "type_system/partially_applied_function_used_as_value",
                "array_literal_call_options",
            )
        }

        #[test]
        fn array_literal_tuple_item() -> Result<()> {
            run(
                "type_system/partially_applied_function_used_as_value",
                "array_literal_tuple_item",
            )
        }

        #[test]
        fn conditional_branch() -> Result<()> {
            run(
                "type_system/partially_applied_function_used_as_value",
                "conditional_branch",
            )
        }
    }

    mod receive_function_parameters {
        use super::*;

        #[test]
        fn contract() -> Result<()> {
            run("type_system/receive_function_parameters", "contract")
        }

        #[test]
        fn interface() -> Result<()> {
            run("type_system/receive_function_parameters", "interface")
        }
    }

    mod storage_layout_base_past_end {
        use super::*;

        #[test]
        fn inherited_variables() -> Result<()> {
            run(
                "type_system/storage_layout_base_past_end",
                "inherited_variables",
            )
        }

        #[test]
        fn past_end_of_storage() -> Result<()> {
            run(
                "type_system/storage_layout_base_past_end",
                "past_end_of_storage",
            )
        }

        #[test]
        fn past_end_of_storage_packed_values() -> Result<()> {
            run(
                "type_system/storage_layout_base_past_end",
                "past_end_of_storage_packed_values",
            )
        }

        #[test]
        fn past_end_of_storage_partial_slot() -> Result<()> {
            run(
                "type_system/storage_layout_base_past_end",
                "past_end_of_storage_partial_slot",
            )
        }
    }

    mod storage_layout_base_slot {
        use super::*;

        #[test]
        fn address_constant() -> Result<()> {
            run("type_system/storage_layout_base_slot", "address_constant")
        }

        #[test]
        fn address_literal() -> Result<()> {
            run("type_system/storage_layout_base_slot", "address_literal")
        }

        #[test]
        fn address_literal_padded() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "address_literal_padded",
            )
        }

        #[test]
        fn address_literal_parenthesized() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "address_literal_parenthesized",
            )
        }

        #[test]
        fn arithmetic_overflow() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "arithmetic_overflow",
            )
        }

        #[test]
        fn bitwise_negation_after_cast() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "bitwise_negation_after_cast",
            )
        }

        #[test]
        fn bitwise_negation_literal() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "bitwise_negation_literal",
            )
        }

        #[test]
        fn bytes_constant() -> Result<()> {
            run("type_system/storage_layout_base_slot", "bytes_constant")
        }

        #[test]
        fn cast() -> Result<()> {
            run("type_system/storage_layout_base_slot", "cast")
        }

        #[test]
        fn constant_initialized_from_cast() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "constant_initialized_from_cast",
            )
        }

        #[test]
        fn constant_member_access() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "constant_member_access",
            )
        }

        #[test]
        fn fractional() -> Result<()> {
            run("type_system/storage_layout_base_slot", "fractional")
        }

        #[test]
        fn huge_literal() -> Result<()> {
            run("type_system/storage_layout_base_slot", "huge_literal")
        }

        #[test]
        fn int_constant_negative() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "int_constant_negative",
            )
        }

        #[test]
        fn int_constant_positive() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "int_constant_positive",
            )
        }

        #[test]
        fn integer_valued_rational() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "integer_valued_rational",
            )
        }

        #[test]
        fn negative() -> Result<()> {
            run("type_system/storage_layout_base_slot", "negative")
        }

        #[test]
        fn non_integer_type() -> Result<()> {
            run("type_system/storage_layout_base_slot", "non_integer_type")
        }

        #[test]
        fn not_constant() -> Result<()> {
            run("type_system/storage_layout_base_slot", "not_constant")
        }

        #[test]
        fn out_of_range() -> Result<()> {
            run("type_system/storage_layout_base_slot", "out_of_range")
        }

        #[test]
        fn out_of_range_expressions() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "out_of_range_expressions",
            )
        }

        #[test]
        fn type_max() -> Result<()> {
            run("type_system/storage_layout_base_slot", "type_max")
        }

        #[test]
        fn units() -> Result<()> {
            run("type_system/storage_layout_base_slot", "units")
        }

        #[test]
        fn unlimited_arithmetic() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "unlimited_arithmetic",
            )
        }

        #[test]
        fn user_defined_value_type() -> Result<()> {
            run(
                "type_system/storage_layout_base_slot",
                "user_defined_value_type",
            )
        }

        #[test]
        fn valid() -> Result<()> {
            run("type_system/storage_layout_base_slot", "valid")
        }
    }

    mod string_index_access {
        use super::*;

        #[test]
        fn calldata_slice() -> Result<()> {
            run("type_system/string_index_access", "calldata_slice")
        }

        #[test]
        fn memory_parameter() -> Result<()> {
            run("type_system/string_index_access", "memory_parameter")
        }

        #[test]
        fn omitted_index() -> Result<()> {
            run("type_system/string_index_access", "omitted_index")
        }

        #[test]
        fn omitted_index_on_slice() -> Result<()> {
            run("type_system/string_index_access", "omitted_index_on_slice")
        }

        #[test]
        fn storage_variable() -> Result<()> {
            run("type_system/string_index_access", "storage_variable")
        }

        #[test]
        fn string_literal() -> Result<()> {
            run("type_system/string_index_access", "string_literal")
        }
    }

    mod struct_with_mapping_constructed {
        use super::*;

        #[test]
        fn direct() -> Result<()> {
            run("type_system/struct_with_mapping_constructed", "direct")
        }

        #[test]
        fn named_arguments() -> Result<()> {
            run(
                "type_system/struct_with_mapping_constructed",
                "named_arguments",
            )
        }

        #[test]
        fn nested() -> Result<()> {
            run("type_system/struct_with_mapping_constructed", "nested")
        }

        #[test]
        fn through_dynamic_array() -> Result<()> {
            run(
                "type_system/struct_with_mapping_constructed",
                "through_dynamic_array",
            )
        }

        #[test]
        fn through_fixed_size_array() -> Result<()> {
            run(
                "type_system/struct_with_mapping_constructed",
                "through_fixed_size_array",
            )
        }
    }

    mod too_few_arguments {
        use super::*;

        #[test]
        fn abi_encode_with_selector() -> Result<()> {
            run("type_system/too_few_arguments", "abi_encode_with_selector")
        }

        #[test]
        fn abi_encode_with_selector_empty_named_arguments() -> Result<()> {
            run(
                "type_system/too_few_arguments",
                "abi_encode_with_selector_empty_named_arguments",
            )
        }

        #[test]
        fn abi_encode_with_signature() -> Result<()> {
            run("type_system/too_few_arguments", "abi_encode_with_signature")
        }
    }

    mod type_too_large_for_storage {
        use super::*;

        #[test]
        fn dynamic_array_element() -> Result<()> {
            run(
                "type_system/type_too_large_for_storage",
                "dynamic_array_element",
            )
        }

        #[test]
        fn fixed_size_array_variable() -> Result<()> {
            run(
                "type_system/type_too_large_for_storage",
                "fixed_size_array_variable",
            )
        }

        #[test]
        fn mapping_value() -> Result<()> {
            run("type_system/type_too_large_for_storage", "mapping_value")
        }

        #[test]
        fn memory_only() -> Result<()> {
            run("type_system/type_too_large_for_storage", "memory_only")
        }

        #[test]
        fn recursive_struct() -> Result<()> {
            run("type_system/type_too_large_for_storage", "recursive_struct")
        }

        #[test]
        fn struct_member_array_element() -> Result<()> {
            run(
                "type_system/type_too_large_for_storage",
                "struct_member_array_element",
            )
        }

        #[test]
        fn struct_partial_last_slot() -> Result<()> {
            run(
                "type_system/type_too_large_for_storage",
                "struct_partial_last_slot",
            )
        }

        #[test]
        fn struct_variable() -> Result<()> {
            run("type_system/type_too_large_for_storage", "struct_variable")
        }
    }

    mod unknown_named_argument {
        use super::*;

        #[test]
        fn bound_receiver() -> Result<()> {
            run("type_system/unknown_named_argument", "bound_receiver")
        }

        #[test]
        fn emit_event() -> Result<()> {
            run("type_system/unknown_named_argument", "emit_event")
        }

        #[test]
        fn event_without_emit() -> Result<()> {
            run("type_system/unknown_named_argument", "event_without_emit")
        }

        #[test]
        fn function_declaration() -> Result<()> {
            run("type_system/unknown_named_argument", "function_declaration")
        }

        #[test]
        fn function_value() -> Result<()> {
            run("type_system/unknown_named_argument", "function_value")
        }

        #[test]
        fn getter() -> Result<()> {
            run("type_system/unknown_named_argument", "getter")
        }

        #[test]
        fn getter_named_mapping_key() -> Result<()> {
            run(
                "type_system/unknown_named_argument",
                "getter_named_mapping_key",
            )
        }

        #[test]
        fn getter_named_mapping_key_mismatch() -> Result<()> {
            run(
                "type_system/unknown_named_argument",
                "getter_named_mapping_key_mismatch",
            )
        }

        #[test]
        fn new_array() -> Result<()> {
            run("type_system/unknown_named_argument", "new_array")
        }

        #[test]
        fn new_contract() -> Result<()> {
            run("type_system/unknown_named_argument", "new_contract")
        }

        #[test]
        fn require_error() -> Result<()> {
            run("type_system/unknown_named_argument", "require_error")
        }

        #[test]
        fn revert_error() -> Result<()> {
            run("type_system/unknown_named_argument", "revert_error")
        }

        #[test]
        fn struct_construction() -> Result<()> {
            run("type_system/unknown_named_argument", "struct_construction")
        }

        #[test]
        fn unnamed_parameter() -> Result<()> {
            run("type_system/unknown_named_argument", "unnamed_parameter")
        }

        #[test]
        fn with_invalid_argument_type() -> Result<()> {
            run(
                "type_system/unknown_named_argument",
                "with_invalid_argument_type",
            )
        }
    }

    mod write_to_calldata {
        use super::*;

        #[test]
        fn accepted_copies() -> Result<()> {
            run("type_system/write_to_calldata", "accepted_copies")
        }

        #[test]
        fn array_element() -> Result<()> {
            run("type_system/write_to_calldata", "array_element")
        }

        #[test]
        fn struct_member() -> Result<()> {
            run("type_system/write_to_calldata", "struct_member")
        }

        #[test]
        fn tuple_component() -> Result<()> {
            run("type_system/write_to_calldata", "tuple_component")
        }
    }

    mod write_to_constant {
        use super::*;

        #[test]
        fn accepted_constant_read() -> Result<()> {
            run("type_system/write_to_constant", "accepted_constant_read")
        }

        #[test]
        fn assignment() -> Result<()> {
            run("type_system/write_to_constant", "assignment")
        }

        #[test]
        fn deleted_constant() -> Result<()> {
            run("type_system/write_to_constant", "deleted_constant")
        }

        #[test]
        fn file_level_constant() -> Result<()> {
            run("type_system/write_to_constant", "file_level_constant")
        }

        #[test]
        fn incremented_constant() -> Result<()> {
            run("type_system/write_to_constant", "incremented_constant")
        }

        #[test]
        fn public_constant() -> Result<()> {
            run("type_system/write_to_constant", "public_constant")
        }

        #[test]
        fn qualified_constant() -> Result<()> {
            run("type_system/write_to_constant", "qualified_constant")
        }
    }

    mod wrong_argument_count {
        use super::*;

        #[test]
        fn abi_decode() -> Result<()> {
            run("type_system/wrong_argument_count", "abi_decode")
        }

        #[test]
        fn abi_encode_call() -> Result<()> {
            run("type_system/wrong_argument_count", "abi_encode_call")
        }

        #[test]
        fn bare_modifier_invocation() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "bare_modifier_invocation",
            )
        }

        #[test]
        fn base_constructor_invocation() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "base_constructor_invocation",
            )
        }

        #[test]
        fn base_constructor_invocation_of_interface() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "base_constructor_invocation_of_interface",
            )
        }

        #[test]
        fn base_constructor_invocation_without_constructor() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "base_constructor_invocation_without_constructor",
            )
        }

        #[test]
        fn bound_function() -> Result<()> {
            run("type_system/wrong_argument_count", "bound_function")
        }

        #[test]
        fn built_in_addmod() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_addmod")
        }

        #[test]
        fn built_in_address_call() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_address_call")
        }

        #[test]
        fn built_in_array_pop() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_array_pop")
        }

        #[test]
        fn built_in_gasleft() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_gasleft")
        }

        #[test]
        fn built_in_keccak256() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_keccak256")
        }

        #[test]
        fn built_in_wrap() -> Result<()> {
            run("type_system/wrong_argument_count", "built_in_wrap")
        }

        #[test]
        fn emit_event() -> Result<()> {
            run("type_system/wrong_argument_count", "emit_event")
        }

        #[test]
        fn empty_named_arguments() -> Result<()> {
            run("type_system/wrong_argument_count", "empty_named_arguments")
        }

        #[test]
        fn error_construction() -> Result<()> {
            run("type_system/wrong_argument_count", "error_construction")
        }

        #[test]
        fn function_value() -> Result<()> {
            run("type_system/wrong_argument_count", "function_value")
        }

        #[test]
        fn getter() -> Result<()> {
            run("type_system/wrong_argument_count", "getter")
        }

        #[test]
        fn getter_named_with_array_index() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "getter_named_with_array_index",
            )
        }

        #[test]
        fn inheritance_type() -> Result<()> {
            run("type_system/wrong_argument_count", "inheritance_type")
        }

        #[test]
        fn inheritance_type_empty_parentheses() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "inheritance_type_empty_parentheses",
            )
        }

        #[test]
        fn inheritance_type_of_interface() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "inheritance_type_of_interface",
            )
        }

        #[test]
        fn inheritance_type_without_constructor() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "inheritance_type_without_constructor",
            )
        }

        #[test]
        fn invalid_argument_types() -> Result<()> {
            run("type_system/wrong_argument_count", "invalid_argument_types")
        }

        #[test]
        fn modifier_invocation() -> Result<()> {
            run("type_system/wrong_argument_count", "modifier_invocation")
        }

        #[test]
        fn named_arguments() -> Result<()> {
            run("type_system/wrong_argument_count", "named_arguments")
        }

        #[test]
        fn new_array() -> Result<()> {
            run("type_system/wrong_argument_count", "new_array")
        }

        #[test]
        fn new_contract() -> Result<()> {
            run("type_system/wrong_argument_count", "new_contract")
        }

        #[test]
        fn new_contract_with_inherited_constructor() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "new_contract_with_inherited_constructor",
            )
        }

        #[test]
        fn new_contract_without_constructor() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "new_contract_without_constructor",
            )
        }

        #[test]
        fn revert_error() -> Result<()> {
            run("type_system/wrong_argument_count", "revert_error")
        }

        #[test]
        fn struct_construction() -> Result<()> {
            run("type_system/wrong_argument_count", "struct_construction")
        }

        #[test]
        fn struct_construction_named() -> Result<()> {
            run(
                "type_system/wrong_argument_count",
                "struct_construction_named",
            )
        }

        #[test]
        fn too_few_arguments() -> Result<()> {
            run("type_system/wrong_argument_count", "too_few_arguments")
        }

        #[test]
        fn too_many_arguments() -> Result<()> {
            run("type_system/wrong_argument_count", "too_many_arguments")
        }
    }

    mod wrong_argument_count_in_conversion {
        use super::*;

        #[test]
        fn enum_type() -> Result<()> {
            run(
                "type_system/wrong_argument_count_in_conversion",
                "enum_type",
            )
        }

        #[test]
        fn payable() -> Result<()> {
            run("type_system/wrong_argument_count_in_conversion", "payable")
        }

        #[test]
        fn two_arguments() -> Result<()> {
            run(
                "type_system/wrong_argument_count_in_conversion",
                "two_arguments",
            )
        }

        #[test]
        fn user_defined_value_type() -> Result<()> {
            run(
                "type_system/wrong_argument_count_in_conversion",
                "user_defined_value_type",
            )
        }

        #[test]
        fn without_arguments() -> Result<()> {
            run(
                "type_system/wrong_argument_count_in_conversion",
                "without_arguments",
            )
        }
    }

    mod wrong_encoded_argument_count {
        use super::*;

        #[test]
        fn too_few() -> Result<()> {
            run("type_system/wrong_encoded_argument_count", "too_few")
        }

        #[test]
        fn too_many() -> Result<()> {
            run("type_system/wrong_encoded_argument_count", "too_many")
        }
    }

    mod wrong_return_value_count {
        use super::*;

        #[test]
        fn accepted_matching_count() -> Result<()> {
            run(
                "type_system/wrong_return_value_count",
                "accepted_matching_count",
            )
        }

        #[test]
        fn bare_return() -> Result<()> {
            run("type_system/wrong_return_value_count", "bare_return")
        }

        #[test]
        fn single_value_count_differs() -> Result<()> {
            run(
                "type_system/wrong_return_value_count",
                "single_value_count_differs",
            )
        }

        #[test]
        fn tuple_count_differs() -> Result<()> {
            run(
                "type_system/wrong_return_value_count",
                "tuple_count_differs",
            )
        }
    }
}
