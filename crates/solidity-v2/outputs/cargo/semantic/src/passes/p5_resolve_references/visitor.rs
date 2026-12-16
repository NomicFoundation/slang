use std::sync::Arc;

use slang_solidity_v2_common::collections::{DefaultWithCapacity, Set};
use slang_solidity_v2_common::diagnostics::kinds::resolution::{
    IdentifierNotFound, MemberNotFound,
};
use slang_solidity_v2_common::diagnostics::kinds::structure::{
    DuplicateNamedArgument, ReturnValueInModifier,
};
use slang_solidity_v2_common::diagnostics::kinds::type_system::{
    CallOptionsAlreadySet, CallOptionsNotAllowed, ComponentKind, ComponentWithoutValue,
    CompoundAssignmentToTuple, EmptyArrayLiteral, LiteralTooLarge, ModifierOutsideFunctionHeader,
    NumberLiteralBeyondPrecision, WrongReturnValueCount,
};
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::NodeIdentity;
use slang_solidity_v2_ir::ir::visitor::Visitor;

use super::Pass;
use crate::binder::{Definition, Reference, Resolution, Typing, UsingOperator};
use crate::built_ins::InternalBuiltIn;
use crate::passes::common::{IdentifierPathContext, filter_overridden_definitions};
use crate::types::{AddressType, CallMode, Number, TupleType, Type};

impl Visitor for Pass<'_> {
    fn enter_source_unit(&mut self, node: &ir::SourceUnit) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_source_unit(&mut self, node: &ir::SourceUnit) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_contract_definition(&mut self, node: &ir::ContractDefinition) -> bool {
        // Push the contract scope to visit the contract members
        self.enter_scope_for_node_id(node.id());
        ir::visitor::accept_contract_members(&node.members, self);
        self.leave_scope_for_node_id(node.id());

        // But any reference in the inheritance types and the storage layout
        // specifier should resolve in the parent scope.
        //
        // Both still need the contract to be visible *structurally* though: a
        // base-constructor argument may call a base function through its
        // qualified name (eg. `is Base(Base.g())`), and a base slot may name a
        // base constant (eg. `layout at Base.X`), which is only legal because
        // the enclosing contract derives from `Base`. So `is_foreign_contract`
        // has to be able to see which contract is being defined, even while
        // names resolve outside of it.
        self.enter_structural_scope_for_node_id(node.id());
        ir::visitor::accept_inheritance_types(&node.inheritance_types, self);
        if let Some(ref storage_layout) = node.storage_layout {
            // TODO(validation) SDR[56]: check that the expression is not binding constant variables up until 0.8.31
            // https://www.soliditylang.org/blog/2025/12/03/solidity-0.8.31-release-announcement
            ir::visitor::accept_expression(storage_layout, self);
            // TODO(validation) SDR[743]: check that the base slot expression's
            // type, known from this point, is implicitly convertible to `uint256`.
        }
        self.leave_scope_for_node_id(node.id());

        // We already visited the contract definition's children above to be
        // able to better control the scope stack, so don't recurse again
        false
    }

    fn leave_inheritance_type(&mut self, node: &ir::InheritanceType) {
        // The arguments of a base contract (eg. `is Base(1)`) are its
        // constructor's, so they are values.
        // Without parentheses, the arguments are given elsewhere.
        if let Some(arguments) = &node.arguments {
            let argument_types = self.collect_positional_argument_types(arguments);
            self.check_arguments_of_inheritance_type(node, arguments, argument_types.as_deref());
        }
    }

    fn enter_interface_definition(&mut self, node: &ir::InterfaceDefinition) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_interface_definition(&mut self, node: &ir::InterfaceDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_library_definition(&mut self, node: &ir::LibraryDefinition) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_library_definition(&mut self, node: &ir::LibraryDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_function_definition(&mut self, node: &ir::FunctionDefinition) -> bool {
        let is_constructor = matches!(node.kind, ir::FunctionKind::Constructor);
        for modifier_invocation in node.attributes.modifier_invocations.iter() {
            self.resolve_modifier_invocation(modifier_invocation, is_constructor);
        }

        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_function_definition(&mut self, node: &ir::FunctionDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_modifier_definition(&mut self, node: &ir::ModifierDefinition) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_modifier_definition(&mut self, node: &ir::ModifierDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_event_definition(&mut self, node: &ir::EventDefinition) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_event_definition(&mut self, node: &ir::EventDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_error_definition(&mut self, node: &ir::ErrorDefinition) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_error_definition(&mut self, node: &ir::ErrorDefinition) {
        self.leave_scope_for_node_id(node.id());
    }

    fn leave_modifier_invocation(&mut self, node: &ir::ModifierInvocation) {
        // Both a modifier's arguments and, on a constructor, a base
        // constructor's are values. A bare invocation passes none.
        let arguments = node.arguments.as_deref().unwrap_or_default();
        let argument_types = self.collect_positional_argument_types(arguments);
        self.check_arguments_of_modifier_invocation(node, arguments, argument_types.as_deref());
    }

    fn leave_state_variable_definition(&mut self, node: &ir::StateVariableDefinition) {
        // The initialiser's value is bound to the declared variable, as in
        // `leave_variable_declaration_statement`.
        if let Some(value) = &node.value {
            self.check_type_of_value_expression(value);
        }
    }

    fn leave_constant_definition(&mut self, node: &ir::ConstantDefinition) {
        if let Some(value) = &node.value {
            self.check_type_of_value_expression(value);
        }
    }

    fn enter_block(&mut self, node: &ir::Block) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_block(&mut self, node: &ir::Block) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_for_statement(&mut self, node: &ir::ForStatement) -> bool {
        self.enter_scope_for_node_id(node.id());
        true
    }

    fn leave_for_statement(&mut self, node: &ir::ForStatement) {
        // The initialisation and the condition are expression statements, so
        // they are already handled by [`Self::leave_expression_statement`],
        // which does not require a value. That is right for the initialisation
        // but not for the condition. Keep in sync.
        // __SLANG_EXPRESSION_STATEMENT_TYPE__
        //
        // TODO(validation): the condition does require a value, of a type
        // convertible to boolean. Caveat: using
        // `check_type_of_value_expression` here would report an ambiguous
        // reference a second time, since the expression statement it is written
        // as has already checked (and reported) the same node.
        if let Some(iterator) = &node.iterator {
            // Check that the iterator expression type resolves unambiguously
            self.check_typing_of_expression(iterator);
        }
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_try_statement(&mut self, node: &ir::TryStatement) -> bool {
        ir::visitor::accept_expression(&node.expression, self);

        // Return types may name the return variables, which are also visible
        // in the body.
        self.enter_scope_for_node_id(node.id());
        if let Some(returns) = &node.returns {
            ir::visitor::accept_parameters(returns, self);
        }
        ir::visitor::accept_block(&node.body, self);
        self.leave_scope_for_node_id(node.id());

        ir::visitor::accept_catch_clauses(&node.catch_clauses, self);

        // We've driven recursion into the children ourselves.
        false
    }

    fn enter_expression(&mut self, node: &ir::Expression) -> bool {
        match node {
            ir::Expression::Identifier(identifier) => {
                let symbol = identifier.unparse();
                let resolution = if symbol == "_" && self.is_in_modifier_scope() {
                    Resolution::BuiltIn(InternalBuiltIn::ModifierUnderscore)
                } else {
                    let scope_id = self.current_scope_id();
                    let resolution = self.resolve_symbol_in_scope(scope_id, symbol);
                    filter_overridden_definitions(self.binder, self.types, resolution)
                };
                if matches!(resolution, Resolution::Unresolved) {
                    self.push_diagnostic(identifier, IdentifierNotFound);
                }

                // Set the typing for the `Identifier` node.
                // The resolution may point to an imported symbol, so we need to
                // follow through in order to get to the actual typing.
                let followed_resolution = self.binder.follow_symbol_aliases(resolution.clone());
                let typing = self.typing_of_resolution(&followed_resolution);
                if matches!(typing, Typing::Unresolved)
                    && self.resolves_to_modifier(&followed_resolution)
                {
                    self.push_diagnostic(identifier, ModifierOutsideFunctionHeader);
                }
                self.binder.set_node_typing(identifier.id(), typing);

                // Finally, create the reference for the identifier.
                let reference = Reference::new(Arc::clone(identifier), resolution);
                self.binder.insert_reference(reference);
            }
            // An elementary type keyword in expression position denotes a
            // type, so it types as the meta-type of that type (eg. `uint`
            // types as `type(uint256)`). This is handled here rather than in
            // `leave_elementary_type` because elementary types in type
            // positions (which vastly outnumber expression uses) don't need a
            // typing registered.
            ir::Expression::ElementaryType(elementary_type) => {
                let typing = self.meta_typing_of(Self::type_of_elementary_type(elementary_type));
                let node_id = elementary_type
                    .node_id()
                    .expect("ElementaryType should have a node id");
                self.binder.set_node_typing(node_id, typing);
            }
            // A standalone `payable` (the operand of a `payable(x)` cast)
            // denotes the `address payable` type, so it types as its
            // meta-type.
            ir::Expression::PayableKeyword(payable_keyword) => {
                let typing = self.meta_typing_of(Type::Address(AddressType { is_payable: true }));
                self.binder.set_node_typing(payable_keyword.id(), typing);
            }
            _ => {}
        }
        true
    }

    fn leave_hex_number_expression(&mut self, node: &ir::HexNumberExpression) {
        let type_id =
            Self::type_of_hex_number_expression(node).map(|type_| self.types.register_type(type_));
        self.binder.set_node_type(node.id(), type_id);
    }

    fn leave_decimal_number_expression(&mut self, node: &ir::DecimalNumberExpression) {
        let Some(number) = Number::from_decimal_number_expression(node) else {
            // Beyond the limits.
            self.push_diagnostic(node, NumberLiteralBeyondPrecision);
            self.binder.set_node_type(node.id(), None);
            return;
        };

        let type_id = self
            .types
            .register_type(Type::Literal(number.to_literal_kind()));
        self.binder.set_node_type(node.id(), Some(type_id));
    }

    fn leave_string_expression(&mut self, node: &ir::StringExpression) {
        let type_id = self
            .types
            .register_type(Self::type_of_string_expression(node));
        let node_id = node
            .node_id()
            .expect("StringExpression should have a NodeId");
        self.binder.set_node_type(node_id, Some(type_id));
    }

    fn enter_assignment_expression(&mut self, node: &ir::AssignmentExpression) -> bool {
        self.mark_written(&node.left_operand);
        true
    }

    fn leave_assignment_expression(&mut self, node: &ir::AssignmentExpression) {
        let target_type_id = self.check_type_of_assignment_target(&node.left_operand);
        self.check_lvalues_under(&node.left_operand);

        // A target that failed to type has been reported already.
        let target_is_tuple = target_type_id
            .is_some_and(|type_id| matches!(self.types.get_type_by_id(type_id), Type::Tuple(_)));

        // Only a plain assignment destructures a tuple.
        if target_is_tuple && !matches!(node.operator, ir::AssignmentExpressionOperator::Equal(_)) {
            self.push_diagnostic(node, CompoundAssignmentToTuple);
        }

        self.check_type_of_value_expression(&node.right_operand);
        // TODO(validation) SDR[59]: check that the type of right_operand can be applied
        // to the left by means of the operator

        // An assignment has the type of its target, except that an assignment
        // to a tuple has the empty tuple type, whatever the tuple's components.
        let type_id = if target_is_tuple {
            Some(self.types.void())
        } else {
            target_type_id
        };
        self.binder.set_node_type(node.id(), type_id);
    }

    fn leave_conditional_expression(&mut self, node: &ir::ConditionalExpression) {
        self.check_type_of_value_expression(&node.operand);
        let type_id = self.type_of_conditional_expression(node);
        self.binder.set_node_type(node.id(), type_id);
    }

    fn leave_or_expression(&mut self, node: &ir::OrExpression) {
        // TODO(validation) SDR[57]: check that both operands are boolean
        self.check_type_of_value_expression(&node.left_operand);
        self.check_type_of_value_expression(&node.right_operand);
        self.binder
            .set_node_type(node.id(), Some(self.types.boolean()));
    }

    fn leave_and_expression(&mut self, node: &ir::AndExpression) {
        // TODO(validation) SDR[57]: check that both operands are boolean
        self.check_type_of_value_expression(&node.left_operand);
        self.check_type_of_value_expression(&node.right_operand);
        self.binder
            .set_node_type(node.id(), Some(self.types.boolean()));
    }

    fn leave_equality_expression(&mut self, node: &ir::EqualityExpression) {
        // TODO(validation) SDR[55]: check that both operands have a compatible type
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        self.record_comparison_common_operand_type(node.id(), left, right);
        self.binder
            .set_node_type(node.id(), Some(self.types.boolean()));
        self.resolve_operator_function(node.id(), (&node.operator).into(), left, 2);
    }

    fn leave_inequality_expression(&mut self, node: &ir::InequalityExpression) {
        // TODO(validation) SDR[55]: check that both operands have a compatible type
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        self.record_comparison_common_operand_type(node.id(), left, right);
        self.binder
            .set_node_type(node.id(), Some(self.types.boolean()));
        self.resolve_operator_function(node.id(), (&node.operator).into(), left, 2);
    }

    fn leave_bitwise_or_expression(&mut self, node: &ir::BitwiseOrExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id = self.type_of_binary_operator_expression(left, right, |l, r| l.bit_or(r));
        self.binder.set_node_type(node.id(), type_id);
        self.resolve_operator_function(node.id(), UsingOperator::Bar, left, 2);
    }

    fn leave_bitwise_xor_expression(&mut self, node: &ir::BitwiseXorExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id = self.type_of_binary_operator_expression(left, right, |l, r| l.bit_xor(r));
        self.binder.set_node_type(node.id(), type_id);
        self.resolve_operator_function(node.id(), UsingOperator::Caret, left, 2);
    }

    fn leave_bitwise_and_expression(&mut self, node: &ir::BitwiseAndExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id = self.type_of_binary_operator_expression(left, right, |l, r| l.bit_and(r));
        self.binder.set_node_type(node.id(), type_id);
        self.resolve_operator_function(node.id(), UsingOperator::Ampersand, left, 2);
    }

    fn leave_shift_expression(&mut self, node: &ir::ShiftExpression) {
        // TODO(validation) SDR[54]: check that the left operand is an integer and the
        // right operand is an _unsigned_ integer
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id = self.type_of_left_typed_binary_operator_expression(left, right, |l, r| {
            match &node.operator {
                ir::ShiftExpressionOperator::LessThanLessThan(_) => l.shl(r),
                ir::ShiftExpressionOperator::GreaterThanGreaterThan(_) => l.shr(r),
                ir::ShiftExpressionOperator::GreaterThanGreaterThanGreaterThan(_) => None,
            }
        });
        self.binder.set_node_type(node.id(), type_id);
    }

    fn leave_additive_expression(&mut self, node: &ir::AdditiveExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id =
            self.type_of_binary_operator_expression(left, right, |l, r| match &node.operator {
                ir::AdditiveExpressionOperator::Plus(_) => Some(l.add(r)),
                ir::AdditiveExpressionOperator::Minus(_) => Some(l.sub(r)),
            });
        self.binder.set_node_type(node.id(), type_id);
        self.resolve_operator_function(node.id(), (&node.operator).into(), left, 2);
    }

    fn leave_multiplicative_expression(&mut self, node: &ir::MultiplicativeExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id =
            self.type_of_binary_operator_expression(left, right, |l, r| match &node.operator {
                ir::MultiplicativeExpressionOperator::Asterisk(_) => Some(l.mul(r)),
                ir::MultiplicativeExpressionOperator::Slash(_) => l.div(r),
                ir::MultiplicativeExpressionOperator::Percent(_) => l.rem(r),
            });
        self.binder.set_node_type(node.id(), type_id);
        self.resolve_operator_function(node.id(), (&node.operator).into(), left, 2);
    }

    fn leave_exponentiation_expression(&mut self, node: &ir::ExponentiationExpression) {
        let left = self.check_type_of_value_expression(&node.left_operand);
        let right = self.check_type_of_value_expression(&node.right_operand);
        let type_id =
            self.type_of_left_typed_binary_operator_expression(left, right, |l, r| l.pow(r));
        self.binder.set_node_type(node.id(), type_id);
    }

    fn enter_postfix_expression(&mut self, node: &ir::PostfixExpression) -> bool {
        self.mark_written(&node.operand);
        true
    }

    fn leave_postfix_expression(&mut self, node: &ir::PostfixExpression) {
        // `++` and `--` write back to their operand, which therefore has to be
        // a location.
        // TODO(validation) SDR[52]: check that the operand is an integer
        let type_id = self.check_type_of_value_expression(&node.operand);
        self.check_lvalues_under(&node.operand);
        self.binder.set_node_type(node.id(), type_id);
    }

    fn enter_prefix_expression(&mut self, node: &ir::PrefixExpression) -> bool {
        if writes_to_operand(&node.operator) {
            self.mark_written(&node.operand);
        }
        true
    }

    fn leave_prefix_expression(&mut self, node: &ir::PrefixExpression) {
        let operand = self.check_type_of_value_expression(&node.operand);
        // `delete`, `++` and `--` write to their operand, which therefore has
        // to be a location; the other prefix operators only read it.
        if writes_to_operand(&node.operator) {
            self.check_lvalues_under(&node.operand);
        }
        let type_id = self.type_of_prefix_expression(node, operand);
        self.binder.set_node_type(node.id(), type_id);
        if let Ok(operator) = UsingOperator::try_from(&node.operator) {
            self.resolve_operator_function(node.id(), operator, operand, 1);
        }
    }

    fn leave_tuple_expression(&mut self, node: &ir::TupleExpression) {
        // The components of a tuple that is written to, by an assignment,
        // `delete`, `++` or `--`, are only checked for whether they can be
        // written to.
        let is_written = self.written.remove(&node.id());
        let typing = if node.items.len() == 1 {
            // Parentheses are transparent: the typing passes through untouched,
            // except for overload sets which are not allowed, so `(super).f()`
            // and `(abi).encode()` resolve as the unwrapped form does. Whether
            // a value is required is for the enclosing context to decide, and
            // it sees this same typing.
            let Some(expression) = &node.items.first().unwrap().expression else {
                unreachable!("the parser never produces a single omitted component");
            };
            let typing = self.check_typing_of_expression(expression).clone();
            // A parenthesized component still has to have a value.
            if !is_written
                && let Some(type_id) = typing.as_type_id()
                && !self.has_value(type_id)
            {
                self.push_diagnostic(
                    expression,
                    ComponentWithoutValue {
                        kind: ComponentKind::TupleComponent,
                    },
                );
                Typing::Unresolved
            } else {
                typing
            }
        } else {
            let mut types = Vec::with_capacity(node.items.len());
            let mut all_typed = true;
            for item in node.items.iter() {
                // A component may name a type, as every component of the
                // second argument of `abi.decode` does. The tuple then denotes
                // a type rather than a value, which the enclosing context
                // rejects where it requires one.
                match &item.expression {
                    Some(expression) => {
                        match self.check_type_of_value_or_type_name_expression(expression) {
                            Some(type_id) => {
                                if !is_written {
                                    if !self.has_value(type_id) {
                                        self.push_diagnostic(
                                            expression,
                                            ComponentWithoutValue {
                                                kind: ComponentKind::TupleComponent,
                                            },
                                        );
                                        all_typed = false;
                                    } else if self.is_literal_too_large(type_id) {
                                        self.push_diagnostic(expression, LiteralTooLarge);
                                        all_typed = false;
                                    }
                                }
                                types.push(type_id);
                            }
                            None => all_typed = false,
                        }
                    }
                    // An omitted component, as in `(x, ) = f()`, holds nothing.
                    None => types.push(self.types.void()),
                }
            }
            // A component that has no type, or one that cannot be a component,
            // is already reported, so the tuple is left unresolved rather than
            // judged again where it is used.
            if all_typed {
                let type_id = self.types.register_type(Type::Tuple(TupleType { types }));
                Typing::Resolved(type_id)
            } else {
                Typing::Unresolved
            }
        };
        self.binder.set_node_typing(node.id(), typing);
    }

    fn leave_member_access_expression(&mut self, node: &ir::MemberAccessExpression) {
        // we need to resolve the identifier at this point that we already have
        // typing information of the operand expression
        let operand_typing = self.check_typing_of_expression(&node.operand).clone();
        let operand_is_unresolved = matches!(operand_typing, Typing::Unresolved);
        let context = self.member_context(&operand_typing);
        let resolution = self.resolve_member(context, node.member.unparse());
        let typing = self.typing_of_member(context, &resolution);
        if matches!(typing, Typing::Unresolved) && self.resolves_to_modifier(&resolution) {
            self.push_diagnostic(node, ModifierOutsideFunctionHeader);
        }
        self.binder.set_node_typing(node.id(), typing);

        // A member the operand's type does not provide. An operand that did
        // not resolve is already reported, so it is not reported again here.
        if matches!(resolution, Resolution::Unresolved) && !operand_is_unresolved {
            let name = node.member.unparse().to_owned();
            self.push_diagnostic(&node.member, MemberNotFound { name });
        }

        // And create the reference for the member identifier.
        let reference = Reference::new(Arc::clone(&node.member), resolution);
        self.binder.insert_reference(reference);
    }

    fn leave_index_access_expression(&mut self, node: &ir::IndexAccessExpression) {
        // The index (or the slice bounds) is a value, even where the operand is
        // a type name and the index is its array length.
        for index in [node.start.as_ref(), node.end.as_ref()]
            .into_iter()
            .flatten()
        {
            self.check_type_of_value_expression(index);
        }

        // The operand may name a type, in which case indexing it names the
        // array type of it (eg. the `uint[]` in `abi.decode(data, (uint[]))`).
        let typing = match self.check_type_of_value_or_type_name_expression(&node.operand) {
            Some(operand_type_id) if node.is_slice => {
                self.typing_of_slice_expression(node, operand_type_id)
            }
            Some(operand_type_id) => self.typing_of_index_expression(node, operand_type_id),
            None => Typing::Unresolved,
        };
        self.binder.set_node_typing(node.id(), typing);
    }

    fn leave_array_expression(&mut self, node: &ir::ArrayExpression) {
        // An array literal that is written to is reported where it is written,
        // and its items are not checked.
        let type_id = if self.written.remove(&node.id()) {
            None
        } else if node.items.is_empty() {
            self.push_diagnostic(node, EmptyArrayLiteral);
            None
        } else {
            self.type_of_array_expression(node)
        };
        self.binder.set_node_type(node.id(), type_id);
    }

    fn leave_function_call_expression(&mut self, node: &ir::FunctionCallExpression) {
        let typing = match &node.arguments {
            ir::ArgumentsDeclaration::PositionalArguments(positional_arguments) => {
                self.typing_of_function_call_with_positional_arguments(node, positional_arguments)
            }
            ir::ArgumentsDeclaration::NamedArguments(named_arguments) => {
                self.typing_of_function_call_with_named_arguments(node, named_arguments)
            }
        };
        self.binder.set_node_typing(node.id(), typing);
    }

    fn enter_call_options_expression(&mut self, node: &ir::CallOptionsExpression) -> bool {
        for option in node.options.iter() {
            let identifier = &option.name;
            let resolution =
                crate::built_ins::BuiltInsResolver::lookup_call_option(identifier.unparse()).into();
            let reference = Reference::new(Arc::clone(identifier), resolution);
            self.binder.insert_reference(reference);
        }
        true
    }

    fn leave_call_options_expression(&mut self, node: &ir::CallOptionsExpression) {
        // Each option is passed to the call (eg. the ether `foo{value: 3}`
        // sends), so it is a value.
        for option in node.options.iter() {
            self.check_type_of_value_expression(&option.value);
        }

        // `foo{value: 3}` partially applies but is still a callee, so an
        // overload set has to survive to the enclosing call.
        let operand_typing = self.raw_typing_of_expression(&node.operand).clone();

        let operand_typing = match self.call_options_allowed(&operand_typing) {
            Some(true) => {
                if is_call_options_expression(&node.operand) {
                    self.push_diagnostic(node, CallOptionsAlreadySet);
                }
                operand_typing
            }
            Some(false) => {
                self.push_diagnostic(node, CallOptionsNotAllowed);
                operand_typing
            }
            // The operand is not a function at all (eg. `a{gas: 1}` on a value).
            // It is not passed on, or the enclosing call would report it again.
            None if !matches!(operand_typing, Typing::Unresolved) => {
                self.push_diagnostic(node, CallOptionsNotAllowed);
                Typing::Unresolved
            }
            None => operand_typing,
        };

        // Pre-applying call options to an external function (eg. `c.f{value: 3}`)
        // partially applies it. Any other operand keeps its typing.
        let typing = match operand_typing
            .as_type_id()
            .map(|type_id| self.types.get_type_by_id(type_id))
        {
            Some(Type::Function(function_type))
                if function_type.call_mode == CallMode::External =>
            {
                let function_type = function_type.clone();
                Typing::Resolved(
                    self.types
                        .function_type_with_call_options_applied(function_type),
                )
            }
            _ => operand_typing,
        };
        self.binder.set_node_typing(node.id(), typing);
    }

    fn visit_true_keyword(&mut self, node: &ir::TrueKeyword) {
        self.binder
            .set_node_typing(node.id(), Typing::Resolved(self.types.boolean()));
    }

    fn visit_false_keyword(&mut self, node: &ir::FalseKeyword) {
        self.binder
            .set_node_typing(node.id(), Typing::Resolved(self.types.boolean()));
    }

    fn visit_super_keyword(&mut self, node: &ir::SuperKeyword) {
        // `super` is anchored at the contract it is written in, which is the
        // lexical one here; the contract being compiled decides the
        // linearisation the enclosing contract is searched in. A library can't
        // be inherited from, so it encloses nothing.
        let enclosing_contract = self.current_contract_node_id().filter(|node_id| {
            matches!(
                self.binder
                    .find_definition_by_id(*node_id)
                    .expect("a contract scope belongs to a definition"),
                Definition::Contract(_)
            )
        });
        match enclosing_contract {
            Some(node_id) => self
                .binder
                .set_node_typing(node.id(), Typing::Super(node_id)),
            None => self.push_diagnostic(node, IdentifierNotFound),
        }
    }

    fn visit_this_keyword(&mut self, node: &ir::ThisKeyword) {
        // `this` is a special keyword that resolves to the current contract or library type
        if let Some(node_id) = self.current_contract_node_id() {
            let type_ = self
                .type_of_definition(node_id)
                .expect("a contract scope belongs to a contract, interface or library definition");
            let type_id = self.types.register_type(type_);
            self.binder
                .set_node_typing(node.id(), Typing::This(type_id));
        } else {
            // Outside a contract, interface or library, `this` names nothing.
            self.push_diagnostic(node, IdentifierNotFound);
        }
    }

    fn enter_emit_statement(&mut self, node: &ir::EmitStatement) -> bool {
        // Resolved on entering, since leaving reads the event's reference.
        self.resolve_emit_or_revert_target(&node.event, IdentifierPathContext::Event);
        true
    }

    fn leave_emit_statement(&mut self, node: &ir::EmitStatement) {
        // TODO(validation) SDR[1657]: an `emit` has to name an event. The
        // arguments of anything else are not checked.
        let event_name = node.event.last().unwrap();
        let event_reference_id = event_name.id();
        let event_resolution = self.followed_resolution_of_reference(event_reference_id);
        match &node.arguments {
            ir::ArgumentsDeclaration::PositionalArguments(positional_arguments) => {
                // Collected for every emit, not just an ambiguous one, so that
                // an argument value is checked either way. An argument without a
                // type cannot select an overload, so disambiguation is skipped
                // rather than reported on top of the argument's own failure.
                let argument_types = self.collect_positional_argument_types(positional_arguments);
                match (&event_resolution, &argument_types) {
                    (Some(Resolution::Ambiguous(definition_ids)), Some(argument_types)) => {
                        // An overload is only selected if it accepts the
                        // arguments, so they need no further checks.
                        let overload_match = self.lookup_event_matching_positional_arguments(
                            definition_ids,
                            argument_types,
                        );
                        let candidate = self.select_event_overload(event_name, overload_match);
                        if let Some(candidate) = candidate {
                            // update resolved definition
                            self.binder.fixup_reference(
                                event_reference_id,
                                Resolution::Definition(candidate),
                            );
                        }
                    }
                    (Some(Resolution::Definition(definition_id)), _)
                        if self.is_event_definition(*definition_id) =>
                    {
                        self.check_positional_arguments_of_event_or_error(
                            event_name,
                            *definition_id,
                            positional_arguments,
                            argument_types.as_deref(),
                        );
                    }
                    _ => {}
                }
            }
            ir::ArgumentsDeclaration::NamedArguments(named_arguments) => {
                // For named arguments, we need to resolve ambiguity and the named arguments
                let argument_types = self.collect_named_argument_types(named_arguments);
                let definition_id = match (&event_resolution, &argument_types) {
                    (Some(Resolution::Ambiguous(definition_ids)), Some(argument_types)) => {
                        // An overload is only selected if it accepts the
                        // arguments, so they need no further checks.
                        let overload_match = self
                            .lookup_event_matching_named_arguments(definition_ids, argument_types);
                        let candidate = self.select_event_overload(event_name, overload_match);
                        if let Some(candidate) = candidate {
                            // update resolved definition
                            self.binder.fixup_reference(
                                event_reference_id,
                                Resolution::Definition(candidate),
                            );
                        }
                        candidate
                    }
                    (Some(Resolution::Definition(definition_id)), _) => {
                        if self.is_event_definition(*definition_id) {
                            self.check_named_arguments_of_event_or_error(
                                event_name,
                                *definition_id,
                                named_arguments,
                                argument_types.as_deref(),
                            );
                        }
                        Some(*definition_id)
                    }
                    _ => None,
                };
                // resolve names in named arguments
                self.resolve_named_arguments(named_arguments, definition_id);
            }
        }
    }

    fn enter_revert_statement(&mut self, node: &ir::RevertStatement) -> bool {
        // Resolved on entering, since leaving reads the error's reference.
        self.resolve_emit_or_revert_target(&node.error, IdentifierPathContext::Error);
        true
    }

    fn leave_revert_statement(&mut self, node: &ir::RevertStatement) {
        let error_name = node.error.last().unwrap();
        let definition_id = self
            .followed_resolution_of_reference(error_name.id())
            .and_then(|resolution| resolution.as_definition_id());
        // TODO(validation) SDR[802]: a `revert` has to name an error. The
        // arguments of anything else are not checked.
        let error_id = definition_id.filter(|&id| self.is_error_definition(id));
        match &node.arguments {
            ir::ArgumentsDeclaration::PositionalArguments(positional_arguments) => {
                let argument_types = self.collect_positional_argument_types(positional_arguments);
                if let Some(error_id) = error_id {
                    self.check_positional_arguments_of_event_or_error(
                        error_name,
                        error_id,
                        positional_arguments,
                        argument_types.as_deref(),
                    );
                }
            }
            ir::ArgumentsDeclaration::NamedArguments(named_arguments) => {
                let argument_types = self.collect_named_argument_types(named_arguments);
                self.resolve_named_arguments(named_arguments, definition_id);
                if let Some(error_id) = error_id {
                    self.check_named_arguments_of_event_or_error(
                        error_name,
                        error_id,
                        named_arguments,
                        argument_types.as_deref(),
                    );
                }
            }
        }
    }

    fn leave_variable_declaration_statement(&mut self, node: &ir::VariableDeclarationStatement) {
        // The initialiser's value is bound to the declared variable(s).
        match &node.target {
            ir::VariableDeclarationTarget::SingleTypedDeclaration(declaration) => {
                if let Some(value) = &declaration.value {
                    self.check_type_of_value_expression(value);
                }
            }
            ir::VariableDeclarationTarget::MultiTypedDeclaration(declaration) => {
                self.check_type_of_value_expression(&declaration.value);
            }
        }

        // update the scope so further resolutions can access this variable definition
        self.replace_scope_for_node_id(node.id());
        // NOTE: ensure following code does not need to perform resolution
    }

    fn leave_return_statement(&mut self, node: &ir::ReturnStatement) {
        let returned_type_id = if let Some(expression) = &node.expression {
            let type_id = self.check_type_of_value_expression(expression);
            if self.is_in_modifier_scope() {
                self.push_diagnostic(node, ReturnValueInModifier);
            }
            type_id
        } else {
            Some(self.types.void())
        };
        if let Some(returned_type_id) = returned_type_id
            && let Some(function_id) = self.current_function_node_id()
            && let Some(type_id) = self.binder.node_typing(function_id).as_type_id()
            && let Type::Function(function_type) = self.types.get_type_by_id(type_id)
        {
            let value_count = |type_id| match self.types.get_type_by_id(type_id) {
                Type::Tuple(tuple) => tuple.types.len(),
                _ => 1,
            };
            let given = value_count(returned_type_id);
            let expected = value_count(function_type.return_type);
            if given != expected {
                self.push_diagnostic(node, WrongReturnValueCount { given, expected });
            }
        }
    }

    fn leave_expression_statement(&mut self, node: &ir::ExpressionStatement) {
        // A statement consumes nothing, so naming something other than a value
        // is allowed here: a modifier's `_` placeholder is a statement in its
        // own right, and `super;` or `data.pop;` are accepted as statements
        // with no effect. So this only checks the expression, without requiring
        // it to be a value.
        // NOTE: initializer and condition of a for statement are expression
        // statements, so keep the behaviour in sync with
        // [`Self::leave_for_statement`]. __SLANG_EXPRESSION_STATEMENT_TYPE__
        self.check_typing_of_expression(&node.expression);
    }

    fn leave_if_statement(&mut self, node: &ir::IfStatement) {
        self.check_type_of_value_expression(&node.condition);
    }

    fn leave_while_statement(&mut self, node: &ir::WhileStatement) {
        self.check_type_of_value_expression(&node.condition);
    }

    fn leave_do_while_statement(&mut self, node: &ir::DoWhileStatement) {
        self.check_type_of_value_expression(&node.condition);
    }

    fn enter_yul_block(&mut self, _node: &ir::YulBlock) -> bool {
        // All Yul is collected and resolved in `p6_resolve_yul`; this pass does
        // not resolve Yul references, so skip the assembly body entirely.
        false
    }

    fn enter_named_arguments(&mut self, items: &ir::NamedArguments) -> bool {
        // A function call's named-argument list must not repeat a name. This is
        // a purely structural check, but it's done here because this pass is
        // the one that reliably visits every expression.
        let mut seen = Set::default_with_capacity(items.len());
        for argument in items.iter() {
            let name = argument.name.unparse();
            if !seen.insert(name) {
                self.push_diagnostic(
                    &argument.name,
                    DuplicateNamedArgument {
                        name: name.to_owned(),
                    },
                );
            }
        }
        true
    }
}

/// Whether a prefix `operator` writes to its operand, as `delete`, `++` and
/// `--` do.
fn writes_to_operand(operator: &ir::PrefixExpressionOperator) -> bool {
    matches!(
        operator,
        ir::PrefixExpressionOperator::DeleteKeyword(_)
            | ir::PrefixExpressionOperator::PlusPlus(_)
            | ir::PrefixExpressionOperator::MinusMinus(_)
    )
}

/// Whether `node` is a call options expression, seen through parentheses.
fn is_call_options_expression(node: &ir::Expression) -> bool {
    match node {
        ir::Expression::CallOptionsExpression(_) => true,
        ir::Expression::TupleExpression(tuple) if tuple.items.len() == 1 => tuple.items[0]
            .expression
            .as_ref()
            .is_some_and(is_call_options_expression),
        _ => false,
    }
}
