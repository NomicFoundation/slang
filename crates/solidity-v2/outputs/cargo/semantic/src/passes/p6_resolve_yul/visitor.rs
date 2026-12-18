use std::sync::Arc;

use slang_solidity_v2_common::diagnostics::kinds::resolution::AmbiguousYulReference;
use slang_solidity_v2_common::diagnostics::kinds::semantic::YulMultipleSuffixes;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::visitor::Visitor;

use super::Pass;
use super::reference_checks::AccessKind;
use super::structure_checks::YulForLoopClause;
use super::values::YulNameValues;
use crate::binder::{Definition, Reference, Resolution, Scope};

impl Visitor for Pass<'_> {
    // Yul handling: collection + resolution in a single traversal.
    //
    // The pass is entered directly at an assembly block's Yul body (see
    // `Pass::process`), with the enclosing Solidity scope already seeded on the
    // stack. Hence only Yul nodes are visited here; there is no Solidity-scope
    // scaffolding to maintain and no non-Yul subtrees to prune.

    fn enter_yul_block(&mut self, node: &ir::YulBlock) -> bool {
        let scope = Scope::new_yul_block(node.id(), self.current_scope_id());
        self.enter_scope(scope);

        // Yul function definitions are hoisted: their names are visible in the
        // entire enclosing block, even before their definition statement. Insert
        // them before descending so later references resolve.
        for statement in node.statements.iter() {
            if let ir::YulStatement::YulFunctionDefinition(function) = statement {
                let definition = Definition::new_yul_function(function);
                self.insert_definition_in_current_scope(definition);
            }
        }

        true
    }

    fn leave_yul_block(&mut self, node: &ir::YulBlock) {
        self.leave_scope_for_node_id(node.id());
    }

    fn enter_yul_function_definition(&mut self, node: &ir::YulFunctionDefinition) -> bool {
        // A function definition is not allowed in a for-loop init block. This
        // must be checked before the clause is reset below.
        self.check_function_definition_position(node);

        // A for-loop does not extend into functions declared inside it, so
        // entering a function resets the for-loop context. It's restored when
        // leaving the function.
        self.function_clause_stack.push(self.for_loop_clause);
        self.for_loop_clause = YulForLoopClause::None;

        // The function name definition was already inserted (hoisted) when
        // entering the enclosing Yul block.
        let scope = Scope::new_yul_function(node.id(), self.current_scope_id());
        let scope_id = self.enter_scope(scope);

        for parameter in node.parameters.iter() {
            let definition = Definition::new_yul_parameter(parameter);
            self.insert_definition_in_scope(definition, scope_id);
        }
        if let Some(returns) = &node.returns {
            for parameter in returns.iter() {
                let definition = Definition::new_yul_variable(parameter);
                self.insert_definition_in_scope(definition, scope_id);
            }
        }

        true
    }

    fn leave_yul_function_definition(&mut self, node: &ir::YulFunctionDefinition) {
        self.leave_scope_for_node_id(node.id());
        self.for_loop_clause = self
            .function_clause_stack
            .pop()
            .expect("unbalanced function definition enter/leave");
    }

    fn enter_yul_variable_declaration_statement(
        &mut self,
        node: &ir::YulVariableDeclarationStatement,
    ) -> bool {
        // Resolve the initializer value (`let v := <value>`) before declaring
        // the variables: the value cannot read the variables it declares.
        //
        // Contrary to Solidity variable declarations that need chained scopes
        // to ensure they are only visible after their declaration, we don't
        // need that here because we're collecting definitions and resolving
        // references on the same pass.
        if let Some(value) = &node.value {
            ir::visitor::accept_yul_expression(&value.expression, self);
        }
        for variable in node.variables.iter() {
            let definition = Definition::new_yul_variable(variable);
            self.insert_definition_in_current_scope(definition);
        }
        false
    }

    fn enter_yul_for_statement(&mut self, node: &ir::YulForStatement) -> bool {
        // Track which for-loop clause we're in so that `break`/`continue`
        // placement can be validated. The clause is restored to the enclosing
        // loop's context once we're done.
        let outer_clause = self.for_loop_clause;

        // Visit the initialization block first. Because collection and
        // resolution now happen in the same traversal, this both creates the
        // initialization scope and resolves references inside it.
        self.for_loop_clause = YulForLoopClause::Init;
        ir::visitor::accept_yul_block(&node.initialization, self);

        // Visit the rest of the children, but in the scope of the
        // initialization block such that condition/iterator/body link to it.
        self.enter_scope_for_node_id(node.initialization.id());
        // The condition is an expression and cannot contain `break`/`continue`,
        // but reset the clause to match the parser's context anyway.
        self.for_loop_clause = YulForLoopClause::None;
        ir::visitor::accept_yul_expression(&node.condition, self);
        self.for_loop_clause = YulForLoopClause::Post;
        ir::visitor::accept_yul_block(&node.iterator, self);
        self.for_loop_clause = YulForLoopClause::Body;
        ir::visitor::accept_yul_block(&node.body, self);
        self.leave_scope_for_node_id(node.initialization.id());

        self.for_loop_clause = outer_clause;

        // We already visited our children
        false
    }

    fn enter_yul_break_statement(&mut self, node: &ir::YulBreakStatement) -> bool {
        self.check_break_continue_position("break", node);
        true
    }

    fn enter_yul_continue_statement(&mut self, node: &ir::YulContinueStatement) -> bool {
        self.check_break_continue_position("continue", node);
        true
    }

    fn enter_yul_leave_statement(&mut self, node: &ir::YulLeaveStatement) -> bool {
        self.check_leave_position(node);
        true
    }

    fn enter_yul_switch_statement(&mut self, node: &ir::YulSwitchStatement) -> bool {
        self.check_duplicate_switch_cases(node);

        // Continue descending so the switch expression and case bodies are
        // resolved as usual.
        true
    }

    fn enter_yul_literal(&mut self, node: &ir::YulLiteral) -> bool {
        self.check_yul_literal(node);
        true
    }

    fn enter_yul_variable_assignment_statement(
        &mut self,
        node: &ir::YulVariableAssignmentStatement,
    ) -> bool {
        self.check_duplicate_assignment_targets(node);

        // Only the paths on the left are assigned to, so visit them and the
        // assigned expression separately.
        for path in node.variables.iter() {
            self.resolve_yul_path(path, AccessKind::Write);
        }
        ir::visitor::accept_yul_expression(&node.expression, self);

        // We already visited our children
        false
    }

    fn enter_yul_function_call_expression(&mut self, node: &ir::YulFunctionCallExpression) -> bool {
        let callee = match &node.operand {
            ir::YulExpression::YulPath(path) => self.resolve_yul_path(path, AccessKind::Call),
            operand => {
                ir::visitor::accept_yul_expression(operand, self);
                // Only a name gives a function to check the call against.
                self.expression_values.pop();
                YulNameValues::Unresolved
            }
        };
        ir::visitor::accept_yul_arguments(&node.arguments, self);
        self.check_call_values(node, callee);

        // We already visited our children
        false
    }

    fn leave_yul_expression(&mut self, node: &ir::YulExpression) {
        self.record_literal_values(node);
    }

    fn leave_yul_statement(&mut self, node: &ir::YulStatement) {
        self.check_statement_values(node);
    }

    fn enter_yul_path(&mut self, items: &ir::YulPath) -> bool {
        let name = self.resolve_yul_path(items, AccessKind::Read);
        self.record_path_values(items, name);

        // We already visited our children
        false
    }
}

impl Pass<'_> {
    // Resolves the identifiers of a Yul path and records a reference for each
    // one. Returns what its name gives when read or called.
    fn resolve_yul_path(&mut self, items: &ir::YulPath, access: AccessKind) -> YulNameValues {
        if items.is_empty() {
            return YulNameValues::Unresolved;
        }

        let mut item_iter = items.iter().peekable();

        let identifier = item_iter.next().expect("items is not empty");
        let suffix = item_iter.next();

        // A path holds a name and at most one suffix.
        if item_iter.peek().is_some() {
            self.push_diagnostic(items, YulMultipleSuffixes);
        }

        let resolution = if suffix.is_none() {
            let scope_id = self.current_scope_id();

            match access {
                AccessKind::Call => {
                    self.resolve_called_symbol_in_yul_scope(scope_id, identifier.unparse())
                }
                AccessKind::Read | AccessKind::Write => {
                    self.resolve_symbol_in_yul_scope(scope_id, identifier.unparse())
                }
            }
        } else {
            // If there is a suffix, we're looking for Solidity definitions
            // (state variables or functions) and we can skip the Yul scopes
            // entirely.
            // NOTE: this is the only case where we can reference a Solidity
            // identifier named after a Yul built-in.
            self.resolve_symbol_in_enclosing_solidity_scope(identifier.unparse())
        };

        // Yul performs no overload resolution, so a name matching several
        // declarations can't be narrowed down, not even when it's being called.
        if matches!(resolution, Resolution::Ambiguous(_)) {
            self.push_diagnostic(
                identifier,
                AmbiguousYulReference {
                    name: identifier.unparse().to_string(),
                },
            );
        }
        if suffix.is_none() && matches!(resolution, Resolution::Unresolved) {
            self.unresolved_identifiers.push((
                Arc::clone(identifier),
                self.current_scope_id(),
                access,
            ));
        }
        // A name with a suffix resolves in the Solidity scope, so a built-in
        // found there is a Solidity global: the suffix is what is wrong with it.
        let is_solidity_global = suffix.is_some() && matches!(resolution, Resolution::BuiltIn(_));
        let values = if is_solidity_global {
            YulNameValues::Unresolved
        } else {
            self.name_values(&resolution, access)
        };
        self.check_yul_identifier_access(identifier, &resolution, values, access);

        self.record_solidity_reference(&resolution);
        let reference = Reference::new(Arc::clone(identifier), resolution.clone());
        self.binder.insert_reference(reference);

        let suffix = suffix.map(|suffix| {
            let suffix_resolution = self.resolve_yul_suffix(suffix.unparse(), &resolution);
            self.record_solidity_reference(&suffix_resolution);
            Reference::new(Arc::clone(suffix), suffix_resolution)
        });

        // A callee that is not a Yul function is reported by
        // `check_yul_identifier_access` alone.
        if access != AccessKind::Call || is_solidity_global {
            self.check_solidity_reference(identifier, &resolution, suffix.as_ref(), access);
        }

        if let Some(suffix) = suffix {
            self.binder.insert_reference(suffix);
        }

        // any remaining identifiers cannot be resolved, but we still want to
        // emit a reference for each of them
        for identifier in item_iter {
            self.binder.insert_reference(Reference::new(
                Arc::clone(identifier),
                Resolution::Unresolved,
            ));
        }

        values
    }
}
