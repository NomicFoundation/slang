use ruint::aliases::U256;
use slang_solidity_v2_common::collections::Set;
use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::semantic::YulDuplicateAssignmentTarget;
use slang_solidity_v2_common::diagnostics::kinds::structure::{
    DuplicateYulSwitchCase, YulBreakContinueOutsideForLoop, YulFunctionInForLoopInit,
    YulLeaveOutsideFunction,
};
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::{NodeIdentity, TextRange};

use super::Pass;
use crate::types::literals::{
    value_of_hex_string_literals, value_of_string_literals, yul_literal_value,
};

/// Which clause of a Yul for-loop the traversal is currently inside.
///
/// `break`/`continue` are only allowed in the loop body; a function definition
/// resets the context to [`YulForLoopClause::None`] because a loop does not
/// extend into functions declared inside it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum YulForLoopClause {
    /// Not inside any for-loop clause (or past a function boundary).
    None,
    /// Inside the init block (the first block of the for-loop).
    Init,
    /// Inside the post block (the third block of the for-loop).
    Post,
    /// Inside the body block (the fourth block of the for-loop).
    Body,
}

impl Pass<'_> {
    /// Reports every `case` in a Yul `switch` whose value duplicates an earlier
    /// one. Cases are compared by the 256-bit word each literal evaluates to,
    /// so `0`, `0x0` and `""` all collide.
    pub(super) fn check_duplicate_switch_cases(&mut self, node: &ir::YulSwitchStatement) {
        let mut seen: Set<U256> = Set::default();
        for value_case in node.value_cases.iter() {
            let Some(value) = yul_literal_value(&value_case.value) else {
                continue;
            };
            if !seen.insert(value) {
                self.push_diagnostic(
                    value_case,
                    DuplicateYulSwitchCase {
                        value: format_yul_literal(&value_case.value),
                    },
                );
            }
        }
    }

    /// Reports every variable that an assignment names more than once on its
    /// left-hand side.
    pub(super) fn check_duplicate_assignment_targets(
        &mut self,
        node: &ir::YulVariableAssignmentStatement,
    ) {
        // Assignments name few variables, so comparing each with the ones
        // before it costs less than collecting the names.
        let variables = &node.variables;
        for (index, path) in variables.iter().enumerate().skip(1) {
            if !variables[..index]
                .iter()
                .any(|earlier| is_same_yul_path(earlier, path))
            {
                continue;
            }
            let name = path
                .iter()
                .map(|identifier| identifier.unparse())
                .collect::<Vec<_>>()
                .join(".");
            self.push_diagnostic(node, YulDuplicateAssignmentTarget { name });
        }
    }

    /// Reports a `break`/`continue` keyword that is not directly inside a
    /// for-loop body, according to the current [`YulForLoopClause`].
    pub(super) fn check_break_continue_position(
        &mut self,
        keyword: &'static str,
        node: &(impl NodeIdentity + TextRange),
    ) {
        let kind: Option<DiagnosticKind> = match self.for_loop_clause {
            YulForLoopClause::Body => None,
            YulForLoopClause::None => Some(YulBreakContinueOutsideForLoop { keyword }.into()),
            YulForLoopClause::Init => Some(YulBreakContinueOutsideForLoop { keyword }.into()),
            YulForLoopClause::Post => Some(YulBreakContinueOutsideForLoop { keyword }.into()),
        };

        if let Some(kind) = kind {
            self.push_diagnostic(node, kind);
        }
    }

    /// Reports a Yul function definition declared directly in a for-loop init
    /// block (i.e. when the current clause is [`YulForLoopClause::Init`]).
    pub(super) fn check_function_definition_position(
        &mut self,
        node: &(impl NodeIdentity + TextRange),
    ) {
        if self.for_loop_clause == YulForLoopClause::Init {
            self.push_diagnostic(node, YulFunctionInForLoopInit);
        }
    }

    /// Reports a `leave` keyword that is not inside any function.
    pub(super) fn check_leave_position(&mut self, node: &(impl NodeIdentity + TextRange)) {
        if self.function_clause_stack.is_empty() {
            self.push_diagnostic(node, YulLeaveOutsideFunction);
        }
    }
}

/// Whether two Yul paths spell the same name.
fn is_same_yul_path(left: &ir::YulPath, right: &ir::YulPath) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right.iter())
            .all(|(left, right)| left.unparse() == right.unparse())
}

/// Formats a Yul literal for the duplicate-case message: the original source
/// text for numbers and booleans, and the decoded content (without quotes) for
/// strings.
fn format_yul_literal(literal: &ir::YulLiteral) -> String {
    match literal {
        ir::YulLiteral::TrueKeyword(_)
        | ir::YulLiteral::FalseKeyword(_)
        | ir::YulLiteral::DecimalLiteral(_)
        | ir::YulLiteral::HexLiteral(_) => literal.unparse().to_owned(),
        ir::YulLiteral::StringLiteral(literal) => {
            String::from_utf8_lossy(&value_of_string_literals(std::slice::from_ref(literal)))
                .into_owned()
        }
        ir::YulLiteral::HexStringLiteral(literal) => {
            String::from_utf8_lossy(&value_of_hex_string_literals(std::slice::from_ref(literal)))
                .into_owned()
        }
    }
}
