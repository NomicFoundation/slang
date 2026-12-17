//! Checks that each function does no more than its state mutability allows.
//!
//! Every expression and assembly call has a mutability too: `view` if it reads
//! the state or the environment, non-payable if it modifies the state, and
//! `payable` if it reads `msg.value`. A function needs at least the mutability
//! of everything in its body, and of the body of each modifier it invokes.

use std::mem;
use std::sync::Arc;

use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    FunctionModifiesState, MsgValueInModifierOfNonPayableFunction, MsgValueInNonPayableFunction,
    PureFunctionReadsState, StateMutability,
};
use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::visitor::Visitor;
use slang_solidity_v2_ir::ir::{NodeIdentity, TextRange};

use crate::binder::{Binder, Definition, Resolution, Typing};
use crate::built_ins::{InternalBuiltIn, is_built_in_available};
use crate::context::{FileNodeMapper, SemanticFile};
use crate::passes::common::node_location;
use crate::types::{DataLocation, FunctionTypeMutability, Type, TypeRegistry};

/// Checks every function of `files` against its declared state mutability.
pub(crate) fn check_state_mutability(
    files: &[impl SemanticFile],
    binder: &Binder,
    types: &TypeRegistry,
    evm_target: EvmTarget,
    file_node_mapper: &FileNodeMapper,
    diagnostics: &mut DiagnosticCollection,
) {
    let mut checker = MutabilityChecker {
        binder,
        types,
        evm_target,
        file_node_mapper,
        diagnostics,
        is_in_library: false,
        function: None,
        needed: FunctionTypeMutability::Pure,
        is_write_target: false,
    };
    for file in files {
        ir::visitor::accept_source_unit(file.ir_root(), &mut checker);
    }
}

/// How a function comes to need a mutability.
#[derive(Clone, Copy)]
enum NeededBy {
    Body,
    Modifier,
}

struct MutabilityChecker<'a> {
    binder: &'a Binder,
    types: &'a TypeRegistry,
    evm_target: EvmTarget,
    file_node_mapper: &'a FileNodeMapper,
    diagnostics: &'a mut DiagnosticCollection,

    is_in_library: bool,
    /// The function being checked. `None` outside of functions, and in the body
    /// of a modifier, which is judged where it is invoked.
    function: Option<ir::FunctionDefinition>,
    /// The most that any expression visited so far needs.
    needed: FunctionTypeMutability,
    /// Whether the next expression visited is written to.
    is_write_target: bool,
}

impl Visitor for MutabilityChecker<'_> {
    fn enter_library_definition(&mut self, _node: &ir::LibraryDefinition) -> bool {
        self.is_in_library = true;
        true
    }

    fn leave_library_definition(&mut self, _node: &ir::LibraryDefinition) {
        self.is_in_library = false;
    }

    fn enter_function_definition(&mut self, node: &ir::FunctionDefinition) -> bool {
        let is_checked = match node.attributes.mutability {
            ir::FunctionMutability::Pure | ir::FunctionMutability::View => true,
            // Only `msg.value` can ask more of it.
            ir::FunctionMutability::NonPayable => self.checks_value(node),
            ir::FunctionMutability::Payable => false,
        };
        if is_checked {
            self.function = Some(Arc::clone(node));
        }
        is_checked
    }

    fn leave_function_definition(&mut self, _node: &ir::FunctionDefinition) {
        self.function = None;
    }

    fn enter_modifier_definition(&mut self, _node: &ir::ModifierDefinition) -> bool {
        false
    }

    fn enter_modifier_invocation(&mut self, node: &ir::ModifierInvocation) -> bool {
        let needed = self.mutability_of_invoked_modifier(node);
        self.need(node, needed, NeededBy::Modifier);
        true
    }

    fn enter_assignment_expression(&mut self, node: &ir::AssignmentExpression) -> bool {
        self.visit_write_target(&node.left_operand);
        ir::visitor::accept_expression(&node.right_operand, self);
        false
    }

    fn enter_postfix_expression(&mut self, node: &ir::PostfixExpression) -> bool {
        self.visit_write_target(&node.operand);
        false
    }

    fn enter_prefix_expression(&mut self, node: &ir::PrefixExpression) -> bool {
        match node.operator {
            ir::PrefixExpressionOperator::DeleteKeyword(_)
            | ir::PrefixExpressionOperator::MinusMinus(_)
            | ir::PrefixExpressionOperator::PlusPlus(_) => {
                self.visit_write_target(&node.operand);
                false
            }
            ir::PrefixExpressionOperator::Bang(_)
            | ir::PrefixExpressionOperator::Minus(_)
            | ir::PrefixExpressionOperator::Tilde(_) => true,
        }
    }

    fn enter_expression(&mut self, node: &ir::Expression) -> bool {
        // What accessing a place in the state needs. Only the place written to
        // is modified: in `a[i].x = 1`, `a` and `a[i]` are read.
        let access = if mem::take(&mut self.is_write_target) {
            FunctionTypeMutability::NonPayable
        } else {
            FunctionTypeMutability::View
        };
        let needed = match node {
            ir::Expression::Identifier(identifier) => {
                self.mutability_of_identifier(identifier, access)
            }
            // It reads the address of the contract.
            ir::Expression::ThisKeyword(_) => FunctionTypeMutability::View,
            ir::Expression::MemberAccessExpression(member_access) => {
                if self.is_selector_of_own_function(member_access) {
                    return false;
                }
                self.mutability_of_member_access(member_access, access)
            }
            ir::Expression::IndexAccessExpression(index_access) => {
                let is_in_storage = self
                    .type_of(&index_access.operand)
                    .is_some_and(|type_| type_.data_location() == Some(DataLocation::Storage));
                if is_in_storage {
                    access
                } else {
                    FunctionTypeMutability::Pure
                }
            }
            ir::Expression::FunctionCallExpression(call) => self.mutability_of_call(call),
            _ => FunctionTypeMutability::Pure,
        };
        self.need(node, needed, NeededBy::Body);
        true
    }

    fn enter_emit_statement(&mut self, node: &ir::EmitStatement) -> bool {
        self.need(node, FunctionTypeMutability::NonPayable, NeededBy::Body);
        true
    }

    fn enter_yul_function_call_expression(&mut self, node: &ir::YulFunctionCallExpression) -> bool {
        if let ir::YulExpression::YulPath(path) = &node.operand
            && let Some(identifier) = path.first()
            && let Some(Resolution::BuiltIn(built_in)) = self.resolution_of(identifier)
        {
            let needed = self.mutability_of_built_in(*built_in);
            self.need(node, needed, NeededBy::Body);
        }
        true
    }
}

impl MutabilityChecker<'_> {
    /// Whether `function` has to be `payable` to read `msg.value`.
    fn checks_value(&self, function: &ir::FunctionDefinition) -> bool {
        let is_constructor = matches!(function.kind, ir::FunctionKind::Constructor);
        !self.is_in_library && (is_constructor || function.is_externally_visible())
    }

    /// Visits `node`, which is written to. A tuple is written to component by
    /// component.
    fn visit_write_target(&mut self, node: &ir::Expression) {
        if let ir::Expression::TupleExpression(tuple) = node {
            for expression in tuple
                .items
                .iter()
                .filter_map(|item| item.expression.as_ref())
            {
                self.visit_write_target(expression);
            }
        } else {
            self.is_write_target = true;
            ir::visitor::accept_expression(node, self);
        }
    }

    /// Records that `node` needs the mutability `needed`, and reports it if
    /// the function being checked has a stricter one.
    fn need(
        &mut self,
        node: &(impl NodeIdentity + TextRange),
        needed: FunctionTypeMutability,
        needed_by: NeededBy,
    ) {
        self.needed = self.needed.max(needed);

        let Some(function) = &self.function else {
            return;
        };
        let declared = FunctionTypeMutability::from(&function.attributes.mutability);
        if needed <= declared {
            return;
        }
        let kind: DiagnosticKind = match (needed, declared) {
            (FunctionTypeMutability::NonPayable, _) => FunctionModifiesState {
                mutability: if declared == FunctionTypeMutability::Pure {
                    StateMutability::Pure
                } else {
                    StateMutability::View
                },
            }
            .into(),
            (_, FunctionTypeMutability::Pure) => PureFunctionReadsState.into(),
            _ if !self.checks_value(function) => return,
            _ => match needed_by {
                NeededBy::Body => MsgValueInNonPayableFunction.into(),
                NeededBy::Modifier => MsgValueInModifierOfNonPayableFunction.into(),
            },
        };
        let (file_id, range) = node_location(node, self.file_node_mapper);
        self.diagnostics.push(file_id, range, kind);
    }

    /// The most that the body of the modifier invoked by `node` needs. Nothing
    /// for the call of a base constructor, which is checked as a function.
    fn mutability_of_invoked_modifier(
        &mut self,
        node: &ir::ModifierInvocation,
    ) -> FunctionTypeMutability {
        let binder = self.binder;
        let Some(Definition::Modifier(modifier)) = node
            .name
            .last()
            .and_then(|name| binder.find_reference_by_identifier_node_id(name.id()))
            .and_then(|reference| binder.find_resolved_definition(&reference.resolution))
        else {
            return FunctionTypeMutability::Pure;
        };
        let Some(body) = &modifier.ir_node.body else {
            return FunctionTypeMutability::Pure;
        };

        let function = self.function.take();
        let needed = mem::replace(&mut self.needed, FunctionTypeMutability::Pure);
        ir::visitor::accept_block(body, self);
        self.function = function;
        mem::replace(&mut self.needed, needed)
    }

    /// What naming a variable needs, given what its `access` in the state does.
    fn mutability_of_identifier(
        &self,
        identifier: &ir::Identifier,
        access: FunctionTypeMutability,
    ) -> FunctionTypeMutability {
        let Some(Definition::StateVariable(state_variable)) = self.definition_of(identifier) else {
            return FunctionTypeMutability::Pure;
        };
        match state_variable.ir_node.attributes.mutability {
            ir::StateVariableMutability::Constant => FunctionTypeMutability::Pure,
            // Its value is known at compile time if it is a number literal.
            ir::StateVariableMutability::Immutable
                if state_variable
                    .ir_node
                    .value
                    .as_ref()
                    .and_then(|value| self.type_of(value))
                    .is_some_and(Type::is_literal_number) =>
            {
                FunctionTypeMutability::Pure
            }
            ir::StateVariableMutability::Immutable => FunctionTypeMutability::View,
            ir::StateVariableMutability::Mutable | ir::StateVariableMutability::Transient => access,
        }
    }

    /// What naming a member needs, given what its `access` in the state does,
    /// besides what the operand needs.
    fn mutability_of_member_access(
        &self,
        node: &ir::MemberAccessExpression,
        access: FunctionTypeMutability,
    ) -> FunctionTypeMutability {
        let operand_type = self.type_of(&node.operand);
        if let Some(Type::Struct(struct_type)) = operand_type
            && struct_type.location == DataLocation::Storage
        {
            return access;
        }
        match self.resolution_of(&node.member) {
            // The length of a fixed-size array is part of its type.
            Some(Resolution::BuiltIn(InternalBuiltIn::Length)) => match operand_type {
                Some(type_ @ (Type::Array(_) | Type::Bytes(_)))
                    if type_.data_location() == Some(DataLocation::Storage) =>
                {
                    FunctionTypeMutability::View
                }
                _ => FunctionTypeMutability::Pure,
            },
            // A built-in function needs its mutability where it is called.
            Some(Resolution::BuiltIn(built_in))
                if !matches!(self.binder.node_typing(node.id()), Typing::BuiltIn(_)) =>
            {
                self.mutability_of_built_in(*built_in)
            }
            // Named through its contract, an immutable is read even if its
            // value is a number literal, as in solc.
            _ => match self.definition_of(&node.member) {
                Some(Definition::StateVariable(state_variable))
                    if state_variable.ir_node.attributes.mutability
                        != ir::StateVariableMutability::Constant =>
                {
                    access
                }
                _ => FunctionTypeMutability::Pure,
            },
        }
    }

    /// What calling the operand of `node` needs, besides what evaluating it
    /// does.
    fn mutability_of_call(&self, node: &ir::FunctionCallExpression) -> FunctionTypeMutability {
        match self.typing_of(&node.operand) {
            Typing::BuiltIn(built_in) => self.mutability_of_built_in(*built_in),
            Typing::NewExpression(type_id)
                if matches!(self.types.get_type_by_id(*type_id), Type::Contract(_)) =>
            {
                FunctionTypeMutability::NonPayable
            }
            typing => match typing.as_type_id().map(|id| self.types.get_type_by_id(id)) {
                // Calling a `payable` function takes no `payable` caller.
                Some(Type::Function(function_type)) => function_type
                    .mutability
                    .min(FunctionTypeMutability::NonPayable),
                _ => FunctionTypeMutability::Pure,
            },
        }
    }

    /// What using `built_in` needs. Nothing for an unavailable one, which is
    /// reported as such.
    fn mutability_of_built_in(&self, built_in: InternalBuiltIn) -> FunctionTypeMutability {
        if is_built_in_available(built_in, self.binder.language_version(), self.evm_target) {
            built_in.mutability()
        } else {
            FunctionTypeMutability::Pure
        }
    }

    /// Whether `node` is `this.f.selector`, which is known at compile time, so
    /// it does not read the address of the contract.
    fn is_selector_of_own_function(&self, node: &ir::MemberAccessExpression) -> bool {
        matches!(
            self.resolution_of(&node.member),
            Some(Resolution::BuiltIn(InternalBuiltIn::FunctionSelector))
        ) && matches!(
            &node.operand,
            ir::Expression::MemberAccessExpression(function)
                if matches!(function.operand, ir::Expression::ThisKeyword(_))
        )
    }

    fn resolution_of(&self, identifier: &ir::Identifier) -> Option<&Resolution> {
        self.binder
            .find_reference_by_identifier_node_id(identifier.id())
            .map(|reference| &reference.resolution)
    }

    fn definition_of(&self, identifier: &ir::Identifier) -> Option<&Definition> {
        self.binder
            .find_resolved_definition(self.resolution_of(identifier)?)
    }

    fn typing_of(&self, node: &ir::Expression) -> &Typing {
        let node_id = node.node_id().expect("an expression has a node id");
        self.binder.node_typing(node_id)
    }

    fn type_of(&self, node: &ir::Expression) -> Option<&Type> {
        let type_id = self.typing_of(node).as_type_id()?;
        Some(self.types.get_type_by_id(type_id))
    }
}
