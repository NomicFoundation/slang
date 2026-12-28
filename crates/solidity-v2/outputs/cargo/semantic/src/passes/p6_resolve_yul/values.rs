//! Checks that each expression in an assembly block gives as many values as
//! its use needs, from call arguments to assigned variables.
//!
//! The traversal records the number of values of each expression it leaves
//! on `expression_values`, where the call or statement using it takes it
//! from, so no name is looked up twice.

use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    YulAssignmentCountMismatch, YulDeclarationCountMismatch, YulExpectedSingleValue,
    YulUnusedValues, YulWrongArgumentCount,
};
use slang_solidity_v2_ir::ir;

use super::Pass;
use super::reference_checks::AccessKind;
use crate::binder::{Definition, Resolution};
use crate::built_ins::{BuiltInArity, is_built_in_available};

/// What a resolved Yul name gives when it is read or called.
#[derive(Clone, Copy)]
pub(super) enum YulNameValues {
    /// A function taking and returning that many values.
    Function { parameters: usize, returns: usize },
    /// A single value, held in a Yul variable or parameter.
    YulVariable,
    /// A single value, from anything else.
    Value,
    /// Nothing, as it resolved to nothing, to an unavailable built-in or to a
    /// Solidity global.
    Unresolved,
}

impl Pass<'_> {
    /// What the name resolved to `resolution` gives when accessed as `access`.
    pub(super) fn name_values(&self, resolution: &Resolution, access: AccessKind) -> YulNameValues {
        match resolution {
            // A call to an unavailable built-in is reported as such, so its
            // arguments and values are not checked on top.
            Resolution::BuiltIn(built_in)
                if access == AccessKind::Call
                    && !is_built_in_available(
                        *built_in,
                        self.binder.language_version(),
                        self.evm_target,
                    ) =>
            {
                YulNameValues::Unresolved
            }
            Resolution::BuiltIn(built_in) => match built_in.arity() {
                Some(BuiltInArity::Fixed {
                    parameters,
                    returns,
                }) => YulNameValues::Function {
                    parameters,
                    returns,
                },
                Some(BuiltInArity::Variadic | BuiltInArity::Overloaded) => {
                    unreachable!("the Yul function {built_in:?} has no fixed arity")
                }
                None => YulNameValues::Value,
            },
            Resolution::Definition(definition_id) => {
                match self.binder.find_definition_by_id(*definition_id) {
                    Some(Definition::YulFunction(function)) => YulNameValues::Function {
                        parameters: function.ir_node.parameters.len(),
                        returns: function
                            .ir_node
                            .returns
                            .as_ref()
                            .map_or(0, |returns| returns.len()),
                    },
                    Some(Definition::YulVariable(_) | Definition::YulParameter(_)) => {
                        YulNameValues::YulVariable
                    }
                    _ => YulNameValues::Value,
                }
            }
            Resolution::Ambiguous(_) => YulNameValues::Value,
            Resolution::Unresolved => YulNameValues::Unresolved,
        }
    }

    /// Records the one value `node` gives when it is a literal. A path or a
    /// call records its values as it is resolved.
    pub(super) fn record_literal_values(&mut self, node: &ir::YulExpression) {
        if let ir::YulExpression::YulLiteral(_) = node {
            self.expression_values.push(Some(1));
        }
    }

    /// Records the values the path `path`, read as a value and resolved to
    /// `name`, gives: `None` for a function or built-in.
    pub(super) fn record_path_values(&mut self, path: &ir::YulPath, name: YulNameValues) {
        // A suffixed path names a Solidity variable's slot or offset, checked
        // with the Solidity references.
        let values = if path.len() > 1 {
            Some(1)
        } else {
            match name {
                YulNameValues::YulVariable | YulNameValues::Value => Some(1),
                YulNameValues::Function { .. } | YulNameValues::Unresolved => None,
            }
        };
        self.expression_values.push(values);
    }

    /// Checks that each argument of `call`, whose callee resolved to
    /// `callee`, gives one value, and that there is one argument per
    /// parameter. Then records the values the call gives.
    pub(super) fn check_call_values(
        &mut self,
        call: &ir::YulFunctionCallExpression,
        callee: YulNameValues,
    ) {
        let first = self.expression_values.len() - call.arguments.len();
        for (argument, index) in call.arguments.iter().zip(first..) {
            let count = self.expression_values[index];
            self.expect_single_value(argument, count);
        }
        self.expression_values.truncate(first);

        let YulNameValues::Function {
            parameters,
            returns,
        } = callee
        else {
            self.expression_values.push(None);
            return;
        };
        if parameters != call.arguments.len()
            && let ir::YulExpression::YulPath(path) = &call.operand
            && let Some(identifier) = path.first()
        {
            self.push_diagnostic(
                identifier,
                YulWrongArgumentCount {
                    name: identifier.unparse().to_owned(),
                    expected: parameters,
                    given: call.arguments.len(),
                },
            );
        }
        self.expression_values.push(Some(returns));
    }

    /// Checks that the expressions of `node` give as many values as it needs.
    pub(super) fn check_statement_values(&mut self, node: &ir::YulStatement) {
        match node {
            ir::YulStatement::YulExpression(expression) => {
                if let Some(count) = self.take_expression_values()
                    && count > 0
                {
                    self.push_diagnostic(expression, YulUnusedValues { count });
                }
            }
            ir::YulStatement::YulVariableDeclarationStatement(declaration) => {
                if declaration.value.is_some()
                    && let Some(values) = self.take_expression_values()
                    && values != declaration.variables.len()
                {
                    self.push_diagnostic(
                        declaration,
                        YulDeclarationCountMismatch {
                            variables: declaration.variables.len(),
                            values,
                        },
                    );
                }
            }
            ir::YulStatement::YulVariableAssignmentStatement(assignment) => {
                if let Some(values) = self.take_expression_values()
                    && values != assignment.variables.len()
                {
                    self.push_diagnostic(
                        assignment,
                        YulAssignmentCountMismatch {
                            variables: assignment.variables.len(),
                            values,
                        },
                    );
                }
            }
            ir::YulStatement::YulIfStatement(if_statement) => {
                let count = self.take_expression_values();
                self.expect_single_value(&if_statement.condition, count);
            }
            ir::YulStatement::YulSwitchStatement(switch) => {
                let count = self.take_expression_values();
                self.expect_single_value(&switch.expression, count);
            }
            ir::YulStatement::YulForStatement(for_statement) => {
                let count = self.take_expression_values();
                self.expect_single_value(&for_statement.condition, count);
            }
            ir::YulStatement::YulBlock(_)
            | ir::YulStatement::YulFunctionDefinition(_)
            | ir::YulStatement::YulLeaveStatement(_)
            | ir::YulStatement::YulBreakStatement(_)
            | ir::YulStatement::YulContinueStatement(_) => {}
        }
    }

    /// Reports `node`, which gives `count` values, unless that is exactly
    /// one. `None` is no value, which resolution reports.
    fn expect_single_value(&mut self, node: &ir::YulExpression, count: Option<usize>) {
        if let Some(count) = count
            && count != 1
        {
            self.push_diagnostic(node, YulExpectedSingleValue { count });
        }
    }

    /// Takes the values of the last expression recorded.
    fn take_expression_values(&mut self) -> Option<usize> {
        self.expression_values
            .pop()
            .expect("each expression records its values")
    }
}
