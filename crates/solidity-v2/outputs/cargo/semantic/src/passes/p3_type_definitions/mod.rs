use slang_solidity_v2_common::collections::Set;
use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::diagnostics::kinds::type_system::{
    TransientReferenceType, TransientStorageUnsupportedTarget, TypeTooLargeForStorage,
};
use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;

use crate::binder::{Binder, Definition, Scope, ScopeId, StateVariableGetter};
use crate::context::{FileNodeMapper, SemanticFile, StorageAnalyzer};
use crate::passes::common::ScopeStack;
use crate::types::{ContractType, Type, TypeId, TypeRegistry, UserMetaType};

mod getters;
mod recursive_structs;
mod resolution;
mod typing;
mod visitor;

/// This pass will determine and assign typing information to all the
/// definitions collected in the earlier pass and as a result register most
/// types used in the compilation unit, by instantiating a `TypeRegistry`
/// object. Another important milestone that happens in this pass is collecting
/// active `using` directives and associating them to the relevant scopes (or
/// registering them gloablly).
/// Finally, recursive structs will be marked, public state variables will be
/// assigned an equivalent getter function type, and the types stored by state
/// variables get their storage forms registered. This happens after the main
/// typing pass to ensure all types are already registered.
pub fn run(
    files: &[impl SemanticFile],
    binder: &mut Binder,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    types: &mut TypeRegistry,
    file_node_mapper: &FileNodeMapper,
    diagnostics: &mut DiagnosticCollection,
) {
    for file in files {
        Pass::visit_file(
            file,
            binder,
            language_version,
            evm_target,
            types,
            file_node_mapper,
            diagnostics,
        );
    }

    // TODO: move the recursive struct check in p8 to this pass, so that
    // `by_value_dependencies` no longer needs to be kept.
    recursive_structs::mark_recursive_structs(binder, types);

    let mut storage_registered_structs = Set::default();
    for file in files {
        Pass::visit_file_state_variables(
            file,
            binder,
            language_version,
            evm_target,
            types,
            file_node_mapper,
            diagnostics,
            &mut storage_registered_structs,
        );
    }
}

struct Pass<'a> {
    scope_stack: ScopeStack,
    binder: &'a mut Binder,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    types: &'a mut TypeRegistry,
    file_node_mapper: &'a FileNodeMapper,
    diagnostics: &'a mut DiagnosticCollection,
    current_receiver_type: Option<TypeId>,
    // Number of upcoming mapping type nodes that belong to a mapping value
    // chain already covered by the enclosing chain's parameter-name conflict
    // check, and so must be skipped rather than checked as their own chain root.
    nested_mappings_to_skip: usize,
}

impl<'a> Pass<'a> {
    /// Registers a [`Type::UserMetaType`] for the given definition node and
    /// records it as the node's typing.
    fn mark_user_meta_type_node(&mut self, node_id: NodeId) {
        let type_id = self.types.register_type(Type::UserMetaType(UserMetaType {
            definition_id: node_id,
        }));
        self.binder.set_node_type(node_id, Some(type_id));
    }

    fn visit_file(
        file: &'a impl SemanticFile,
        binder: &'a mut Binder,
        language_version: LanguageVersion,
        evm_target: EvmTarget,
        types: &'a mut TypeRegistry,
        file_node_mapper: &'a FileNodeMapper,
        diagnostics: &'a mut DiagnosticCollection,
    ) {
        let mut pass = Self {
            scope_stack: ScopeStack::default(),
            binder,
            language_version,
            evm_target,
            types,
            file_node_mapper,
            diagnostics,
            current_receiver_type: None,
            nested_mappings_to_skip: 0,
        };
        ir::visitor::accept_source_unit(file.ir_root(), &mut pass);
        assert!(pass.scope_stack.is_empty());
        assert!(pass.current_receiver_type.is_none());
    }

    // This is a short second pass over the state variables: it registers the
    // storage forms of the types they store, and computes and registers the
    // types of the getter functions for public ones. Both need all struct
    // fields typed already, thus why this cannot happen concurrently with the
    // typing of the definitions in the main pass. `storage_registered_structs`
    // carries the structs already handled across files.
    #[allow(clippy::too_many_arguments)]
    fn visit_file_state_variables(
        file: &'a impl SemanticFile,
        binder: &'a mut Binder,
        language_version: LanguageVersion,
        evm_target: EvmTarget,
        types: &'a mut TypeRegistry,
        file_node_mapper: &'a FileNodeMapper,
        diagnostics: &'a mut DiagnosticCollection,
        storage_registered_structs: &mut Set<NodeId>,
    ) {
        let mut pass = Self {
            scope_stack: ScopeStack::default(),
            binder,
            language_version,
            evm_target,
            types,
            file_node_mapper,
            diagnostics,
            current_receiver_type: None,
            nested_mappings_to_skip: 0,
        };
        pass.type_state_variables_from(file.ir_root(), storage_registered_structs);
    }

    fn type_state_variables_from(
        &mut self,
        source_unit: &ir::SourceUnit,
        storage_registered_structs: &mut Set<NodeId>,
    ) {
        for source_unit_member in source_unit.members.iter() {
            let (receiver_type, members) = match source_unit_member {
                ir::SourceUnitMember::ContractDefinition(contract_definition) => (
                    Some(Type::Contract(ContractType {
                        definition_id: contract_definition.id(),
                    })),
                    &contract_definition.members,
                ),
                ir::SourceUnitMember::LibraryDefinition(library_definition) => {
                    (None, &library_definition.members)
                }
                _ => continue,
            };
            let receiver_type_id =
                receiver_type.map(|receiver_type| self.types.register_type(receiver_type));
            for member in members.iter() {
                let ir::ContractMember::StateVariableDefinition(state_var_definition) = member
                else {
                    continue;
                };
                let node_id = state_var_definition.id();
                let Some(type_id) = self.binder.node_typing(node_id).as_type_id() else {
                    continue;
                };

                let is_transient = matches!(
                    state_var_definition.attributes.mutability,
                    ir::StateVariableMutability::Transient
                );
                // Below 0.8.27 the `transient` keyword is not parsed yet
                // (__TRANSIENT_KEYWORD_VERSION__), so the declaration already
                // failed the syntax-version check and gets no extra error.
                if is_transient && self.language_version >= LanguageVersion::V0_8_27 {
                    if self.evm_target < EvmTarget::Cancun {
                        // The transient storage opcodes exist only from
                        // Cancun on (__TRANSIENT_STORAGE_EVM_TARGET__), so
                        // the declaration itself is an error on an older
                        // target.
                        self.push_diagnostic(
                            state_var_definition,
                            TransientStorageUnsupportedTarget,
                        );
                    }

                    if self.types.get_type_by_id(type_id).is_reference_type() {
                        // Transient storage holds single words, so only
                        // value types live there.
                        self.push_diagnostic(state_var_definition, TransientReferenceType);
                    }
                }

                if matches!(
                    state_var_definition.attributes.mutability,
                    ir::StateVariableMutability::Mutable | ir::StateVariableMutability::Transient
                ) {
                    self.register_struct_member_types_in_storage(
                        type_id,
                        storage_registered_structs,
                    );
                    if StorageAnalyzer::new(self.binder, self.types)
                        .is_too_large_for_storage(type_id)
                    {
                        self.push_diagnostic(state_var_definition, TypeTooLargeForStorage);
                    }
                }
                if !matches!(
                    state_var_definition.attributes.visibility,
                    ir::StateVariableVisibility::Public
                ) {
                    continue;
                }

                let Some((getter_type_id, parameters, return_parameters)) =
                    self.compute_getter_type(receiver_type_id, state_var_definition, type_id)
                else {
                    continue;
                };
                debug_assert!(!return_parameters.is_empty(), "getter without outputs");
                let parameters_scope_id = self.binder.insert_scope(Scope::Parameters(parameters));
                let Definition::StateVariable(definition) = self.binder.get_definition_mut(node_id)
                else {
                    unreachable!("definition is not a state variable");
                };
                definition.getter = Some(StateVariableGetter {
                    type_id: getter_type_id,
                    parameters_scope_id,
                    return_parameters,
                });
            }
        }
    }

    fn enter_scope_for_node_id(&mut self, node_id: NodeId) {
        let scope_id = self.binder.scope_id_for_node_id(node_id).unwrap();
        self.scope_stack.push(scope_id);
    }

    /// Makes the scope of `node_id` the one names resolve in, while keeping
    /// the current frame. Used after a variable declaration statement, so
    /// the following statements can see the declared variables.
    fn replace_scope_for_node_id(&mut self, node_id: NodeId) {
        let scope_id = self.binder.scope_id_for_node_id(node_id).unwrap();
        self.scope_stack.replace(scope_id);
    }

    fn leave_scope_for_node_id(&mut self, node_id: NodeId) {
        let scope_id = self.scope_stack.pop();
        debug_assert_eq!(Some(scope_id), self.binder.scope_id_for_node_id(node_id));
    }

    /// The scope names resolve in at the current point of the traversal.
    fn current_scope_id(&self) -> ScopeId {
        self.scope_stack.current()
    }
}
