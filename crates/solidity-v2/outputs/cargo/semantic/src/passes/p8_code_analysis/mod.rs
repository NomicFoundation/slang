mod built_ins;
mod cycle_detection;
mod fallback_functions;
mod receive_functions;
mod state_mutability;

use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::evm_targets::EvmTarget;

use crate::binder::Binder;
use crate::context::{ContractData, FileNodeMapper, SemanticFile};
use crate::types::TypeRegistry;

/// This pass hosts analyses that emit diagnostics over the fully resolved
/// program, ie. they can only run after all references have been recorded.
/// It produces no data for later consumption.
pub fn run(
    files: &[impl SemanticFile],
    binder: &Binder,
    contract_data: &ContractData,
    evm_target: EvmTarget,
    file_node_mapper: &FileNodeMapper,
    types: &TypeRegistry,
    diagnostics: &mut DiagnosticCollection,
) {
    cycle_detection::run(binder, contract_data, file_node_mapper, diagnostics);

    built_ins::validate_built_in_references(binder, evm_target, file_node_mapper, diagnostics);

    fallback_functions::check_fallback_functions(binder, types, file_node_mapper, diagnostics);
    receive_functions::check_receive_functions(binder, types, file_node_mapper, diagnostics);

    state_mutability::check_state_mutability(
        files,
        binder,
        types,
        evm_target,
        file_node_mapper,
        diagnostics,
    );
}
