// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

#![allow(clippy::too_many_lines)]
#![allow(unused_variables)]

#[allow(clippy::wildcard_imports)]
use slang_solidity_v2_cst::structured_cst::nodes::*;

use crate::cst_renderer::{
    ChildrenAccumulator, RenderedOutput, format_label_kind, render_terminal,
};

//
// Sequences:
//

pub fn render_abicoder_pragma(source: &str, node: &AbicoderPragma, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let abicoder_keyword = &node.abicoder_keyword;

        let rendered = render_terminal(source, &abicoder_keyword.range);

        acc.add("abicoder_keyword", "AbicoderKeyword", rendered);
    }

    {
        let version = &node.version;

        let rendered = render_abicoder_version(source, version, depth + 1);

        acc.add("version", "AbicoderVersion", rendered);
    }

    acc.finish()
}

pub fn render_additive_expression(
    source: &str,
    node: &AdditiveExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_additive_expression_operator = &node.expression_additive_expression_operator;

        let rendered = render_expression_additive_expression_operator(
            source,
            expression_additive_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_additive_expression_operator",
            "Expression_AdditiveExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_address_type(source: &str, node: &AddressType, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let address_keyword = &node.address_keyword;

        let rendered = render_terminal(source, &address_keyword.range);

        acc.add("address_keyword", "AddressKeyword", rendered);
    }

    if let Some(ref payable_keyword) = node.payable_keyword {
        let rendered = render_terminal(source, &payable_keyword.range);

        acc.add("payable_keyword", "PayableKeyword", rendered);
    }

    acc.finish()
}

pub fn render_and_expression(source: &str, node: &AndExpression, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "AmpersandAmpersand", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_array_expression(
    source: &str,
    node: &ArrayExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_bracket = &node.open_bracket;

        let rendered = render_terminal(source, &open_bracket.range);

        acc.add("open_bracket", "OpenBracket", rendered);
    }

    {
        let items = &node.items;

        let rendered = render_array_values(source, items, depth + 1);

        acc.add("items", "ArrayValues", rendered);
    }

    {
        let close_bracket = &node.close_bracket;

        let rendered = render_terminal(source, &close_bracket.range);

        acc.add("close_bracket", "CloseBracket", rendered);
    }

    acc.finish()
}

pub fn render_array_type_name(source: &str, node: &ArrayTypeName, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_type_name(source, operand, depth + 1);

        acc.add("operand", "TypeName", rendered);
    }

    {
        let open_bracket = &node.open_bracket;

        let rendered = render_terminal(source, &open_bracket.range);

        acc.add("open_bracket", "OpenBracket", rendered);
    }

    if let Some(ref index) = node.index {
        let rendered = render_expression(source, index, depth + 1);

        acc.add("index", "Expression", rendered);
    }

    {
        let close_bracket = &node.close_bracket;

        let rendered = render_terminal(source, &close_bracket.range);

        acc.add("close_bracket", "CloseBracket", rendered);
    }

    acc.finish()
}

pub fn render_assembly_statement(
    source: &str,
    node: &AssemblyStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let assembly_keyword = &node.assembly_keyword;

        let rendered = render_terminal(source, &assembly_keyword.range);

        acc.add("assembly_keyword", "AssemblyKeyword", rendered);
    }

    if let Some(ref label) = node.label {
        let rendered = render_terminal(source, &label.range);

        acc.add("label", "YulStringLiteral", rendered);
    }

    if let Some(ref flags) = node.flags {
        let rendered = render_yul_flags_declaration(source, flags, depth + 1);

        acc.add("flags", "YulFlagsDeclaration", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_assignment_expression(
    source: &str,
    node: &AssignmentExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_assignment_expression_operator =
            &node.expression_assignment_expression_operator;

        let rendered = render_expression_assignment_expression_operator(
            source,
            expression_assignment_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_assignment_expression_operator",
            "Expression_AssignmentExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_bitwise_and_expression(
    source: &str,
    node: &BitwiseAndExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "Ampersand", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_bitwise_or_expression(
    source: &str,
    node: &BitwiseOrExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "Bar", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_bitwise_xor_expression(
    source: &str,
    node: &BitwiseXorExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "Caret", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_block(source: &str, node: &Block, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let statements = &node.statements;

        let rendered = render_statements(source, statements, depth + 1);

        acc.add("statements", "Statements", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_break_statement(source: &str, node: &BreakStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let break_keyword = &node.break_keyword;

        let rendered = render_terminal(source, &break_keyword.range);

        acc.add("break_keyword", "BreakKeyword", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_call_options_expression(
    source: &str,
    node: &CallOptionsExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let options = &node.options;

        let rendered = render_call_options(source, options, depth + 1);

        acc.add("options", "CallOptions", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_catch_clause(source: &str, node: &CatchClause, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let catch_keyword = &node.catch_keyword;

        let rendered = render_terminal(source, &catch_keyword.range);

        acc.add("catch_keyword", "CatchKeyword", rendered);
    }

    if let Some(ref error) = node.error {
        let rendered = render_catch_clause_error(source, error, depth + 1);

        acc.add("error", "CatchClauseError", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_block(source, body, depth + 1);

        acc.add("body", "Block", rendered);
    }

    acc.finish()
}

pub fn render_catch_clause_error(
    source: &str,
    node: &CatchClauseError,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_conditional_expression(
    source: &str,
    node: &ConditionalExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let question_mark = &node.question_mark;

        let rendered = render_terminal(source, &question_mark.range);

        acc.add("question_mark", "QuestionMark", rendered);
    }

    {
        let true_expression = &node.true_expression;

        let rendered = render_expression(source, true_expression, depth + 1);

        acc.add("true_expression", "Expression", rendered);
    }

    {
        let colon = &node.colon;

        let rendered = render_terminal(source, &colon.range);

        acc.add("colon", "Colon", rendered);
    }

    {
        let false_expression = &node.false_expression;

        let rendered = render_expression(source, false_expression, depth + 1);

        acc.add("false_expression", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_constant_definition(
    source: &str,
    node: &ConstantDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    {
        let constant_keyword = &node.constant_keyword;

        let rendered = render_terminal(source, &constant_keyword.range);

        acc.add("constant_keyword", "ConstantKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let equal = &node.equal;

        let rendered = render_terminal(source, &equal.range);

        acc.add("equal", "Equal", rendered);
    }

    {
        let value = &node.value;

        let rendered = render_expression(source, value, depth + 1);

        acc.add("value", "Expression", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_constructor_definition(
    source: &str,
    node: &ConstructorDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let constructor_keyword = &node.constructor_keyword;

        let rendered = render_terminal(source, &constructor_keyword.range);

        acc.add("constructor_keyword", "ConstructorKeyword", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_constructor_attributes(source, attributes, depth + 1);

        acc.add("attributes", "ConstructorAttributes", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_block(source, body, depth + 1);

        acc.add("body", "Block", rendered);
    }

    acc.finish()
}

pub fn render_continue_statement(
    source: &str,
    node: &ContinueStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let continue_keyword = &node.continue_keyword;

        let rendered = render_terminal(source, &continue_keyword.range);

        acc.add("continue_keyword", "ContinueKeyword", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_contract_definition(
    source: &str,
    node: &ContractDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    if let Some(ref abstract_keyword) = node.abstract_keyword {
        let rendered = render_terminal(source, &abstract_keyword.range);

        acc.add("abstract_keyword", "AbstractKeyword", rendered);
    }

    {
        let contract_keyword = &node.contract_keyword;

        let rendered = render_terminal(source, &contract_keyword.range);

        acc.add("contract_keyword", "ContractKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let specifiers = &node.specifiers;

        let rendered = render_contract_specifiers(source, specifiers, depth + 1);

        acc.add("specifiers", "ContractSpecifiers", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_contract_members(source, members, depth + 1);

        acc.add("members", "ContractMembers", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_decimal_number_expression(
    source: &str,
    node: &DecimalNumberExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let literal = &node.literal;

        let rendered = render_terminal(source, &literal.range);

        acc.add("literal", "DecimalLiteral", rendered);
    }

    if let Some(ref unit) = node.unit {
        let rendered = render_number_unit(source, unit, depth + 1);

        acc.add("unit", "NumberUnit", rendered);
    }

    acc.finish()
}

pub fn render_do_while_statement(
    source: &str,
    node: &DoWhileStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let do_keyword = &node.do_keyword;

        let rendered = render_terminal(source, &do_keyword.range);

        acc.add("do_keyword", "DoKeyword", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_statement(source, body, depth + 1);

        acc.add("body", "Statement", rendered);
    }

    {
        let while_keyword = &node.while_keyword;

        let rendered = render_terminal(source, &while_keyword.range);

        acc.add("while_keyword", "WhileKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_expression(source, condition, depth + 1);

        acc.add("condition", "Expression", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_else_branch(source: &str, node: &ElseBranch, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let else_keyword = &node.else_keyword;

        let rendered = render_terminal(source, &else_keyword.range);

        acc.add("else_keyword", "ElseKeyword", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_statement(source, body, depth + 1);

        acc.add("body", "Statement", rendered);
    }

    acc.finish()
}

pub fn render_emit_statement(source: &str, node: &EmitStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let emit_keyword = &node.emit_keyword;

        let rendered = render_terminal(source, &emit_keyword.range);

        acc.add("emit_keyword", "EmitKeyword", rendered);
    }

    {
        let event = &node.event;

        let rendered = render_identifier_path(source, event, depth + 1);

        acc.add("event", "IdentifierPath", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_arguments_declaration(source, arguments, depth + 1);

        acc.add("arguments", "ArgumentsDeclaration", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_enum_definition(source: &str, node: &EnumDefinition, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let enum_keyword = &node.enum_keyword;

        let rendered = render_terminal(source, &enum_keyword.range);

        acc.add("enum_keyword", "EnumKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_enum_members(source, members, depth + 1);

        acc.add("members", "EnumMembers", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_equality_expression(
    source: &str,
    node: &EqualityExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_equality_expression_operator = &node.expression_equality_expression_operator;

        let rendered = render_expression_equality_expression_operator(
            source,
            expression_equality_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_equality_expression_operator",
            "Expression_EqualityExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_error_definition(
    source: &str,
    node: &ErrorDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let error_keyword = &node.error_keyword;

        let rendered = render_terminal(source, &error_keyword.range);

        acc.add("error_keyword", "ErrorKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_error_parameters_declaration(source, members, depth + 1);

        acc.add("members", "ErrorParametersDeclaration", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_error_parameter(source: &str, node: &ErrorParameter, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_error_parameters_declaration(
    source: &str,
    node: &ErrorParametersDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_error_parameters(source, parameters, depth + 1);

        acc.add("parameters", "ErrorParameters", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_event_definition(
    source: &str,
    node: &EventDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let event_keyword = &node.event_keyword;

        let rendered = render_terminal(source, &event_keyword.range);

        acc.add("event_keyword", "EventKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_event_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "EventParametersDeclaration", rendered);
    }

    if let Some(ref anonymous_keyword) = node.anonymous_keyword {
        let rendered = render_terminal(source, &anonymous_keyword.range);

        acc.add("anonymous_keyword", "AnonymousKeyword", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_event_parameter(source: &str, node: &EventParameter, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    if let Some(ref indexed_keyword) = node.indexed_keyword {
        let rendered = render_terminal(source, &indexed_keyword.range);

        acc.add("indexed_keyword", "IndexedKeyword", rendered);
    }

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_event_parameters_declaration(
    source: &str,
    node: &EventParametersDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_event_parameters(source, parameters, depth + 1);

        acc.add("parameters", "EventParameters", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_experimental_pragma(
    source: &str,
    node: &ExperimentalPragma,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let experimental_keyword = &node.experimental_keyword;

        let rendered = render_terminal(source, &experimental_keyword.range);

        acc.add("experimental_keyword", "ExperimentalKeyword", rendered);
    }

    {
        let feature = &node.feature;

        let rendered = render_experimental_feature(source, feature, depth + 1);

        acc.add("feature", "ExperimentalFeature", rendered);
    }

    acc.finish()
}

pub fn render_exponentiation_expression(
    source: &str,
    node: &ExponentiationExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "AsteriskAsterisk", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_expression_statement(
    source: &str,
    node: &ExpressionStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let expression = &node.expression;

        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_fallback_function_definition(
    source: &str,
    node: &FallbackFunctionDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let fallback_keyword = &node.fallback_keyword;

        let rendered = render_terminal(source, &fallback_keyword.range);

        acc.add("fallback_keyword", "FallbackKeyword", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_fallback_function_attributes(source, attributes, depth + 1);

        acc.add("attributes", "FallbackFunctionAttributes", rendered);
    }

    if let Some(ref returns) = node.returns {
        let rendered = render_returns_declaration(source, returns, depth + 1);

        acc.add("returns", "ReturnsDeclaration", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_function_body(source, body, depth + 1);

        acc.add("body", "FunctionBody", rendered);
    }

    acc.finish()
}

pub fn render_for_statement(source: &str, node: &ForStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let for_keyword = &node.for_keyword;

        let rendered = render_terminal(source, &for_keyword.range);

        acc.add("for_keyword", "ForKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let initialization = &node.initialization;

        let rendered = render_for_statement_initialization(source, initialization, depth + 1);

        acc.add("initialization", "ForStatementInitialization", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_for_statement_condition(source, condition, depth + 1);

        acc.add("condition", "ForStatementCondition", rendered);
    }

    if let Some(ref iterator) = node.iterator {
        let rendered = render_expression(source, iterator, depth + 1);

        acc.add("iterator", "Expression", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_statement(source, body, depth + 1);

        acc.add("body", "Statement", rendered);
    }

    acc.finish()
}

pub fn render_function_call_expression(
    source: &str,
    node: &FunctionCallExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_arguments_declaration(source, arguments, depth + 1);

        acc.add("arguments", "ArgumentsDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_function_definition(
    source: &str,
    node: &FunctionDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let function_keyword = &node.function_keyword;

        let rendered = render_terminal(source, &function_keyword.range);

        acc.add("function_keyword", "FunctionKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_function_name(source, name, depth + 1);

        acc.add("name", "FunctionName", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_function_attributes(source, attributes, depth + 1);

        acc.add("attributes", "FunctionAttributes", rendered);
    }

    if let Some(ref returns) = node.returns {
        let rendered = render_returns_declaration(source, returns, depth + 1);

        acc.add("returns", "ReturnsDeclaration", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_function_body(source, body, depth + 1);

        acc.add("body", "FunctionBody", rendered);
    }

    acc.finish()
}

pub fn render_function_type(source: &str, node: &FunctionType, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let function_keyword = &node.function_keyword;

        let rendered = render_terminal(source, &function_keyword.range);

        acc.add("function_keyword", "FunctionKeyword", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_function_type_attributes(source, attributes, depth + 1);

        acc.add("attributes", "FunctionTypeAttributes", rendered);
    }

    if let Some(ref returns) = node.returns {
        let rendered = render_returns_declaration(source, returns, depth + 1);

        acc.add("returns", "ReturnsDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_hex_number_expression(
    source: &str,
    node: &HexNumberExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let literal = &node.literal;

        let rendered = render_terminal(source, &literal.range);

        acc.add("literal", "HexLiteral", rendered);
    }

    acc.finish()
}

pub fn render_if_statement(source: &str, node: &IfStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let if_keyword = &node.if_keyword;

        let rendered = render_terminal(source, &if_keyword.range);

        acc.add("if_keyword", "IfKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_expression(source, condition, depth + 1);

        acc.add("condition", "Expression", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_statement(source, body, depth + 1);

        acc.add("body", "Statement", rendered);
    }

    if let Some(ref else_branch) = node.else_branch {
        let rendered = render_else_branch(source, else_branch, depth + 1);

        acc.add("else_branch", "ElseBranch", rendered);
    }

    acc.finish()
}

pub fn render_import_alias(source: &str, node: &ImportAlias, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let as_keyword = &node.as_keyword;

        let rendered = render_terminal(source, &as_keyword.range);

        acc.add("as_keyword", "AsKeyword", rendered);
    }

    {
        let identifier = &node.identifier;

        let rendered = render_terminal(source, &identifier.range);

        acc.add("identifier", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_import_deconstruction(
    source: &str,
    node: &ImportDeconstruction,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let symbols = &node.symbols;

        let rendered = render_import_deconstruction_symbols(source, symbols, depth + 1);

        acc.add("symbols", "ImportDeconstructionSymbols", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    {
        let from_keyword = &node.from_keyword;

        let rendered = render_terminal(source, &from_keyword.range);

        acc.add("from_keyword", "FromKeyword", rendered);
    }

    {
        let path = &node.path;

        let rendered = render_terminal(source, &path.range);

        acc.add("path", "StringLiteral", rendered);
    }

    acc.finish()
}

pub fn render_import_deconstruction_symbol(
    source: &str,
    node: &ImportDeconstructionSymbol,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    if let Some(ref alias) = node.alias {
        let rendered = render_import_alias(source, alias, depth + 1);

        acc.add("alias", "ImportAlias", rendered);
    }

    acc.finish()
}

pub fn render_import_directive(
    source: &str,
    node: &ImportDirective,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let import_keyword = &node.import_keyword;

        let rendered = render_terminal(source, &import_keyword.range);

        acc.add("import_keyword", "ImportKeyword", rendered);
    }

    {
        let clause = &node.clause;

        let rendered = render_import_clause(source, clause, depth + 1);

        acc.add("clause", "ImportClause", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_index_access_end(
    source: &str,
    node: &IndexAccessEnd,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let colon = &node.colon;

        let rendered = render_terminal(source, &colon.range);

        acc.add("colon", "Colon", rendered);
    }

    if let Some(ref end) = node.end {
        let rendered = render_expression(source, end, depth + 1);

        acc.add("end", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_index_access_expression(
    source: &str,
    node: &IndexAccessExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let open_bracket = &node.open_bracket;

        let rendered = render_terminal(source, &open_bracket.range);

        acc.add("open_bracket", "OpenBracket", rendered);
    }

    if let Some(ref start) = node.start {
        let rendered = render_expression(source, start, depth + 1);

        acc.add("start", "Expression", rendered);
    }

    if let Some(ref end) = node.end {
        let rendered = render_index_access_end(source, end, depth + 1);

        acc.add("end", "IndexAccessEnd", rendered);
    }

    {
        let close_bracket = &node.close_bracket;

        let rendered = render_terminal(source, &close_bracket.range);

        acc.add("close_bracket", "CloseBracket", rendered);
    }

    acc.finish()
}

pub fn render_inequality_expression(
    source: &str,
    node: &InequalityExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_inequality_expression_operator =
            &node.expression_inequality_expression_operator;

        let rendered = render_expression_inequality_expression_operator(
            source,
            expression_inequality_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_inequality_expression_operator",
            "Expression_InequalityExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_inheritance_specifier(
    source: &str,
    node: &InheritanceSpecifier,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let is_keyword = &node.is_keyword;

        let rendered = render_terminal(source, &is_keyword.range);

        acc.add("is_keyword", "IsKeyword", rendered);
    }

    {
        let types = &node.types;

        let rendered = render_inheritance_types(source, types, depth + 1);

        acc.add("types", "InheritanceTypes", rendered);
    }

    acc.finish()
}

pub fn render_inheritance_type(
    source: &str,
    node: &InheritanceType,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_identifier_path(source, type_name, depth + 1);

        acc.add("type_name", "IdentifierPath", rendered);
    }

    if let Some(ref arguments) = node.arguments {
        let rendered = render_arguments_declaration(source, arguments, depth + 1);

        acc.add("arguments", "ArgumentsDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_interface_definition(
    source: &str,
    node: &InterfaceDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let interface_keyword = &node.interface_keyword;

        let rendered = render_terminal(source, &interface_keyword.range);

        acc.add("interface_keyword", "InterfaceKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    if let Some(ref inheritance) = node.inheritance {
        let rendered = render_inheritance_specifier(source, inheritance, depth + 1);

        acc.add("inheritance", "InheritanceSpecifier", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_interface_members(source, members, depth + 1);

        acc.add("members", "InterfaceMembers", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_library_definition(
    source: &str,
    node: &LibraryDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let library_keyword = &node.library_keyword;

        let rendered = render_terminal(source, &library_keyword.range);

        acc.add("library_keyword", "LibraryKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_library_members(source, members, depth + 1);

        acc.add("members", "LibraryMembers", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_mapping_key(source: &str, node: &MappingKey, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let key_type = &node.key_type;

        let rendered = render_mapping_key_type(source, key_type, depth + 1);

        acc.add("key_type", "MappingKeyType", rendered);
    }

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_mapping_type(source: &str, node: &MappingType, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let mapping_keyword = &node.mapping_keyword;

        let rendered = render_terminal(source, &mapping_keyword.range);

        acc.add("mapping_keyword", "MappingKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let key_type = &node.key_type;

        let rendered = render_mapping_key(source, key_type, depth + 1);

        acc.add("key_type", "MappingKey", rendered);
    }

    {
        let equal_greater_than = &node.equal_greater_than;

        let rendered = render_terminal(source, &equal_greater_than.range);

        acc.add("equal_greater_than", "EqualGreaterThan", rendered);
    }

    {
        let value_type = &node.value_type;

        let rendered = render_mapping_value(source, value_type, depth + 1);

        acc.add("value_type", "MappingValue", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_mapping_value(source: &str, node: &MappingValue, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_member_access_expression(
    source: &str,
    node: &MemberAccessExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let period = &node.period;

        let rendered = render_terminal(source, &period.range);

        acc.add("period", "Period", rendered);
    }

    {
        let member = &node.member;

        let rendered = render_identifier_path_element(source, member, depth + 1);

        acc.add("member", "IdentifierPathElement", rendered);
    }

    acc.finish()
}

pub fn render_modifier_definition(
    source: &str,
    node: &ModifierDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let modifier_keyword = &node.modifier_keyword;

        let rendered = render_terminal(source, &modifier_keyword.range);

        acc.add("modifier_keyword", "ModifierKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    if let Some(ref parameters) = node.parameters {
        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_modifier_attributes(source, attributes, depth + 1);

        acc.add("attributes", "ModifierAttributes", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_modifier_body(source, body, depth + 1);

        acc.add("body", "ModifierBody", rendered);
    }

    acc.finish()
}

pub fn render_modifier_invocation(
    source: &str,
    node: &ModifierInvocation,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let name = &node.name;

        let rendered = render_identifier_path(source, name, depth + 1);

        acc.add("name", "IdentifierPath", rendered);
    }

    if let Some(ref arguments) = node.arguments {
        let rendered = render_arguments_declaration(source, arguments, depth + 1);

        acc.add("arguments", "ArgumentsDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_multi_typed_declaration(
    source: &str,
    node: &MultiTypedDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let elements = &node.elements;

        let rendered = render_multi_typed_declaration_elements(source, elements, depth + 1);

        acc.add("elements", "MultiTypedDeclarationElements", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    {
        let value = &node.value;

        let rendered = render_variable_declaration_value(source, value, depth + 1);

        acc.add("value", "VariableDeclarationValue", rendered);
    }

    acc.finish()
}

pub fn render_multi_typed_declaration_element(
    source: &str,
    node: &MultiTypedDeclarationElement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    if let Some(ref member) = node.member {
        let rendered = render_variable_declaration(source, member, depth + 1);

        acc.add("member", "VariableDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_multiplicative_expression(
    source: &str,
    node: &MultiplicativeExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_multiplicative_expression_operator =
            &node.expression_multiplicative_expression_operator;

        let rendered = render_expression_multiplicative_expression_operator(
            source,
            expression_multiplicative_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_multiplicative_expression_operator",
            "Expression_MultiplicativeExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_named_argument(source: &str, node: &NamedArgument, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let colon = &node.colon;

        let rendered = render_terminal(source, &colon.range);

        acc.add("colon", "Colon", rendered);
    }

    {
        let value = &node.value;

        let rendered = render_expression(source, value, depth + 1);

        acc.add("value", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_named_argument_group(
    source: &str,
    node: &NamedArgumentGroup,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_named_arguments(source, arguments, depth + 1);

        acc.add("arguments", "NamedArguments", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_named_arguments_declaration(
    source: &str,
    node: &NamedArgumentsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_named_argument_group(source, arguments, depth + 1);

        acc.add("arguments", "NamedArgumentGroup", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_named_import(source: &str, node: &NamedImport, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let asterisk = &node.asterisk;

        let rendered = render_terminal(source, &asterisk.range);

        acc.add("asterisk", "Asterisk", rendered);
    }

    {
        let alias = &node.alias;

        let rendered = render_import_alias(source, alias, depth + 1);

        acc.add("alias", "ImportAlias", rendered);
    }

    {
        let from_keyword = &node.from_keyword;

        let rendered = render_terminal(source, &from_keyword.range);

        acc.add("from_keyword", "FromKeyword", rendered);
    }

    {
        let path = &node.path;

        let rendered = render_terminal(source, &path.range);

        acc.add("path", "StringLiteral", rendered);
    }

    acc.finish()
}

pub fn render_new_expression(source: &str, node: &NewExpression, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let new_keyword = &node.new_keyword;

        let rendered = render_terminal(source, &new_keyword.range);

        acc.add("new_keyword", "NewKeyword", rendered);
    }

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    acc.finish()
}

pub fn render_or_expression(source: &str, node: &OrExpression, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_terminal(source, &operator.range);

        acc.add("operator", "BarBar", rendered);
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_override_paths_declaration(
    source: &str,
    node: &OverridePathsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let paths = &node.paths;

        let rendered = render_override_paths(source, paths, depth + 1);

        acc.add("paths", "OverridePaths", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_override_specifier(
    source: &str,
    node: &OverrideSpecifier,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let override_keyword = &node.override_keyword;

        let rendered = render_terminal(source, &override_keyword.range);

        acc.add("override_keyword", "OverrideKeyword", rendered);
    }

    if let Some(ref overridden) = node.overridden {
        let rendered = render_override_paths_declaration(source, overridden, depth + 1);

        acc.add("overridden", "OverridePathsDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_parameter(source: &str, node: &Parameter, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    if let Some(ref storage_location) = node.storage_location {
        let rendered = render_storage_location(source, storage_location, depth + 1);

        acc.add("storage_location", "StorageLocation", rendered);
    }

    if let Some(ref name) = node.name {
        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_parameters_declaration(
    source: &str,
    node: &ParametersDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters(source, parameters, depth + 1);

        acc.add("parameters", "Parameters", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_path_import(source: &str, node: &PathImport, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let path = &node.path;

        let rendered = render_terminal(source, &path.range);

        acc.add("path", "StringLiteral", rendered);
    }

    if let Some(ref alias) = node.alias {
        let rendered = render_import_alias(source, alias, depth + 1);

        acc.add("alias", "ImportAlias", rendered);
    }

    acc.finish()
}

pub fn render_positional_arguments_declaration(
    source: &str,
    node: &PositionalArgumentsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_positional_arguments(source, arguments, depth + 1);

        acc.add("arguments", "PositionalArguments", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_postfix_expression(
    source: &str,
    node: &PostfixExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    {
        let expression_postfix_expression_operator = &node.expression_postfix_expression_operator;

        let rendered = render_expression_postfix_expression_operator(
            source,
            expression_postfix_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_postfix_expression_operator",
            "Expression_PostfixExpression_Operator",
            rendered,
        );
    }

    acc.finish()
}

pub fn render_pragma_directive(
    source: &str,
    node: &PragmaDirective,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let pragma_keyword = &node.pragma_keyword;

        let rendered = render_terminal(source, &pragma_keyword.range);

        acc.add("pragma_keyword", "PragmaKeyword", rendered);
    }

    {
        let pragma = &node.pragma;

        let rendered = render_pragma(source, pragma, depth + 1);

        acc.add("pragma", "Pragma", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "PragmaSemicolon", rendered);
    }

    acc.finish()
}

pub fn render_prefix_expression(
    source: &str,
    node: &PrefixExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let expression_prefix_expression_operator = &node.expression_prefix_expression_operator;

        let rendered = render_expression_prefix_expression_operator(
            source,
            expression_prefix_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_prefix_expression_operator",
            "Expression_PrefixExpression_Operator",
            rendered,
        );
    }

    {
        let operand = &node.operand;

        let rendered = render_expression(source, operand, depth + 1);

        acc.add("operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_receive_function_definition(
    source: &str,
    node: &ReceiveFunctionDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let receive_keyword = &node.receive_keyword;

        let rendered = render_terminal(source, &receive_keyword.range);

        acc.add("receive_keyword", "ReceiveKeyword", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "ParametersDeclaration", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_receive_function_attributes(source, attributes, depth + 1);

        acc.add("attributes", "ReceiveFunctionAttributes", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_function_body(source, body, depth + 1);

        acc.add("body", "FunctionBody", rendered);
    }

    acc.finish()
}

pub fn render_return_statement(
    source: &str,
    node: &ReturnStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let return_keyword = &node.return_keyword;

        let rendered = render_terminal(source, &return_keyword.range);

        acc.add("return_keyword", "ReturnKeyword", rendered);
    }

    if let Some(ref expression) = node.expression {
        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_returns_declaration(
    source: &str,
    node: &ReturnsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let returns_keyword = &node.returns_keyword;

        let rendered = render_terminal(source, &returns_keyword.range);

        acc.add("returns_keyword", "ReturnsKeyword", rendered);
    }

    {
        let variables = &node.variables;

        let rendered = render_parameters_declaration(source, variables, depth + 1);

        acc.add("variables", "ParametersDeclaration", rendered);
    }

    acc.finish()
}

pub fn render_revert_statement(
    source: &str,
    node: &RevertStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let revert_keyword = &node.revert_keyword;

        let rendered = render_terminal(source, &revert_keyword.range);

        acc.add("revert_keyword", "RevertKeyword", rendered);
    }

    {
        let error = &node.error;

        let rendered = render_identifier_path(source, error, depth + 1);

        acc.add("error", "IdentifierPath", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_arguments_declaration(source, arguments, depth + 1);

        acc.add("arguments", "ArgumentsDeclaration", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_shift_expression(
    source: &str,
    node: &ShiftExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let left_operand = &node.left_operand;

        let rendered = render_expression(source, left_operand, depth + 1);

        acc.add("left_operand", "Expression", rendered);
    }

    {
        let expression_shift_expression_operator = &node.expression_shift_expression_operator;

        let rendered = render_expression_shift_expression_operator(
            source,
            expression_shift_expression_operator,
            depth + 1,
        );

        acc.add(
            "expression_shift_expression_operator",
            "Expression_ShiftExpression_Operator",
            rendered,
        );
    }

    {
        let right_operand = &node.right_operand;

        let rendered = render_expression(source, right_operand, depth + 1);

        acc.add("right_operand", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_single_typed_declaration(
    source: &str,
    node: &SingleTypedDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let declaration = &node.declaration;

        let rendered = render_variable_declaration(source, declaration, depth + 1);

        acc.add("declaration", "VariableDeclaration", rendered);
    }

    if let Some(ref value) = node.value {
        let rendered = render_variable_declaration_value(source, value, depth + 1);

        acc.add("value", "VariableDeclarationValue", rendered);
    }

    acc.finish()
}

pub fn render_source_unit(source: &str, node: &SourceUnit, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let members = &node.members;

        let rendered = render_source_unit_members(source, members, depth + 1);

        acc.add("members", "SourceUnitMembers", rendered);
    }

    acc.finish()
}

pub fn render_state_variable_definition(
    source: &str,
    node: &StateVariableDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    {
        let attributes = &node.attributes;

        let rendered = render_state_variable_attributes(source, attributes, depth + 1);

        acc.add("attributes", "StateVariableAttributes", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    if let Some(ref value) = node.value {
        let rendered = render_state_variable_definition_value(source, value, depth + 1);

        acc.add("value", "StateVariableDefinitionValue", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_state_variable_definition_value(
    source: &str,
    node: &StateVariableDefinitionValue,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let equal = &node.equal;

        let rendered = render_terminal(source, &equal.range);

        acc.add("equal", "Equal", rendered);
    }

    {
        let value = &node.value;

        let rendered = render_expression(source, value, depth + 1);

        acc.add("value", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_storage_layout_specifier(
    source: &str,
    node: &StorageLayoutSpecifier,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let layout_keyword = &node.layout_keyword;

        let rendered = render_terminal(source, &layout_keyword.range);

        acc.add("layout_keyword", "LayoutKeyword", rendered);
    }

    {
        let at_keyword = &node.at_keyword;

        let rendered = render_terminal(source, &at_keyword.range);

        acc.add("at_keyword", "AtKeyword", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_struct_definition(
    source: &str,
    node: &StructDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let struct_keyword = &node.struct_keyword;

        let rendered = render_terminal(source, &struct_keyword.range);

        acc.add("struct_keyword", "StructKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let members = &node.members;

        let rendered = render_struct_members(source, members, depth + 1);

        acc.add("members", "StructMembers", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_struct_member(source: &str, node: &StructMember, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_try_statement(source: &str, node: &TryStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let try_keyword = &node.try_keyword;

        let rendered = render_terminal(source, &try_keyword.range);

        acc.add("try_keyword", "TryKeyword", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    if let Some(ref returns) = node.returns {
        let rendered = render_returns_declaration(source, returns, depth + 1);

        acc.add("returns", "ReturnsDeclaration", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_block(source, body, depth + 1);

        acc.add("body", "Block", rendered);
    }

    {
        let catch_clauses = &node.catch_clauses;

        let rendered = render_catch_clauses(source, catch_clauses, depth + 1);

        acc.add("catch_clauses", "CatchClauses", rendered);
    }

    acc.finish()
}

pub fn render_tuple_expression(
    source: &str,
    node: &TupleExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let items = &node.items;

        let rendered = render_tuple_values(source, items, depth + 1);

        acc.add("items", "TupleValues", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_tuple_value(source: &str, node: &TupleValue, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    if let Some(ref expression) = node.expression {
        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_type_expression(source: &str, node: &TypeExpression, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_keyword = &node.type_keyword;

        let rendered = render_terminal(source, &type_keyword.range);

        acc.add("type_keyword", "TypeKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    acc.finish()
}

pub fn render_unchecked_block(source: &str, node: &UncheckedBlock, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let unchecked_keyword = &node.unchecked_keyword;

        let rendered = render_terminal(source, &unchecked_keyword.range);

        acc.add("unchecked_keyword", "UncheckedKeyword", rendered);
    }

    {
        let block = &node.block;

        let rendered = render_block(source, block, depth + 1);

        acc.add("block", "Block", rendered);
    }

    acc.finish()
}

pub fn render_user_defined_value_type_definition(
    source: &str,
    node: &UserDefinedValueTypeDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_keyword = &node.type_keyword;

        let rendered = render_terminal(source, &type_keyword.range);

        acc.add("type_keyword", "TypeKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    {
        let is_keyword = &node.is_keyword;

        let rendered = render_terminal(source, &is_keyword.range);

        acc.add("is_keyword", "IsKeyword", rendered);
    }

    {
        let value_type = &node.value_type;

        let rendered = render_elementary_type(source, value_type, depth + 1);

        acc.add("value_type", "ElementaryType", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_using_alias(source: &str, node: &UsingAlias, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let as_keyword = &node.as_keyword;

        let rendered = render_terminal(source, &as_keyword.range);

        acc.add("as_keyword", "AsKeyword", rendered);
    }

    {
        let operator = &node.operator;

        let rendered = render_using_operator(source, operator, depth + 1);

        acc.add("operator", "UsingOperator", rendered);
    }

    acc.finish()
}

pub fn render_using_deconstruction(
    source: &str,
    node: &UsingDeconstruction,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "OpenBrace", rendered);
    }

    {
        let symbols = &node.symbols;

        let rendered = render_using_deconstruction_symbols(source, symbols, depth + 1);

        acc.add("symbols", "UsingDeconstructionSymbols", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "CloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_using_deconstruction_symbol(
    source: &str,
    node: &UsingDeconstructionSymbol,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let name = &node.name;

        let rendered = render_identifier_path(source, name, depth + 1);

        acc.add("name", "IdentifierPath", rendered);
    }

    if let Some(ref alias) = node.alias {
        let rendered = render_using_alias(source, alias, depth + 1);

        acc.add("alias", "UsingAlias", rendered);
    }

    acc.finish()
}

pub fn render_using_directive(source: &str, node: &UsingDirective, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let using_keyword = &node.using_keyword;

        let rendered = render_terminal(source, &using_keyword.range);

        acc.add("using_keyword", "UsingKeyword", rendered);
    }

    {
        let clause = &node.clause;

        let rendered = render_using_clause(source, clause, depth + 1);

        acc.add("clause", "UsingClause", rendered);
    }

    {
        let for_keyword = &node.for_keyword;

        let rendered = render_terminal(source, &for_keyword.range);

        acc.add("for_keyword", "ForKeyword", rendered);
    }

    {
        let target = &node.target;

        let rendered = render_using_target(source, target, depth + 1);

        acc.add("target", "UsingTarget", rendered);
    }

    if let Some(ref global_keyword) = node.global_keyword {
        let rendered = render_terminal(source, &global_keyword.range);

        acc.add("global_keyword", "GlobalKeyword", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_variable_declaration(
    source: &str,
    node: &VariableDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let type_name = &node.type_name;

        let rendered = render_type_name(source, type_name, depth + 1);

        acc.add("type_name", "TypeName", rendered);
    }

    if let Some(ref storage_location) = node.storage_location {
        let rendered = render_storage_location(source, storage_location, depth + 1);

        acc.add("storage_location", "StorageLocation", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "Identifier", rendered);
    }

    acc.finish()
}

pub fn render_variable_declaration_statement(
    source: &str,
    node: &VariableDeclarationStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let target = &node.target;

        let rendered = render_variable_declaration_target(source, target, depth + 1);

        acc.add("target", "VariableDeclarationTarget", rendered);
    }

    {
        let semicolon = &node.semicolon;

        let rendered = render_terminal(source, &semicolon.range);

        acc.add("semicolon", "Semicolon", rendered);
    }

    acc.finish()
}

pub fn render_variable_declaration_value(
    source: &str,
    node: &VariableDeclarationValue,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let equal = &node.equal;

        let rendered = render_terminal(source, &equal.range);

        acc.add("equal", "Equal", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_expression(source, expression, depth + 1);

        acc.add("expression", "Expression", rendered);
    }

    acc.finish()
}

pub fn render_version_pragma(source: &str, node: &VersionPragma, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let solidity_keyword = &node.solidity_keyword;

        let rendered = render_terminal(source, &solidity_keyword.range);

        acc.add("solidity_keyword", "SolidityKeyword", rendered);
    }

    {
        let sets = &node.sets;

        let rendered = render_version_pragma_expression_sets(source, sets, depth + 1);

        acc.add("sets", "VersionPragmaExpressionSets", rendered);
    }

    acc.finish()
}

pub fn render_version_pragma_range(
    source: &str,
    node: &VersionPragmaRange,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let start = &node.start;

        let rendered = render_version_pragma_specifier(source, start, depth + 1);

        acc.add("start", "VersionPragmaSpecifier", rendered);
    }

    {
        let minus = &node.minus;

        let rendered = render_terminal(source, &minus.range);

        acc.add("minus", "PragmaMinus", rendered);
    }

    {
        let end = &node.end;

        let rendered = render_version_pragma_specifier(source, end, depth + 1);

        acc.add("end", "VersionPragmaSpecifier", rendered);
    }

    acc.finish()
}

pub fn render_version_pragma_term(
    source: &str,
    node: &VersionPragmaTerm,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    if let Some(ref operator) = node.operator {
        let rendered = render_version_pragma_operator(source, operator, depth + 1);

        acc.add("operator", "VersionPragmaOperator", rendered);
    }

    {
        let specifier = &node.specifier;

        let rendered = render_version_pragma_specifier(source, specifier, depth + 1);

        acc.add("specifier", "VersionPragmaSpecifier", rendered);
    }

    acc.finish()
}

pub fn render_while_statement(source: &str, node: &WhileStatement, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let while_keyword = &node.while_keyword;

        let rendered = render_terminal(source, &while_keyword.range);

        acc.add("while_keyword", "WhileKeyword", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "OpenParen", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_expression(source, condition, depth + 1);

        acc.add("condition", "Expression", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "CloseParen", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_statement(source, body, depth + 1);

        acc.add("body", "Statement", rendered);
    }

    acc.finish()
}

pub fn render_yul_block(source: &str, node: &YulBlock, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_brace = &node.open_brace;

        let rendered = render_terminal(source, &open_brace.range);

        acc.add("open_brace", "YulOpenBrace", rendered);
    }

    {
        let statements = &node.statements;

        let rendered = render_yul_statements(source, statements, depth + 1);

        acc.add("statements", "YulStatements", rendered);
    }

    {
        let close_brace = &node.close_brace;

        let rendered = render_terminal(source, &close_brace.range);

        acc.add("close_brace", "YulCloseBrace", rendered);
    }

    acc.finish()
}

pub fn render_yul_break_statement(
    source: &str,
    node: &YulBreakStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let break_keyword = &node.break_keyword;

        let rendered = render_terminal(source, &break_keyword.range);

        acc.add("break_keyword", "YulBreakKeyword", rendered);
    }

    acc.finish()
}

pub fn render_yul_continue_statement(
    source: &str,
    node: &YulContinueStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let continue_keyword = &node.continue_keyword;

        let rendered = render_terminal(source, &continue_keyword.range);

        acc.add("continue_keyword", "YulContinueKeyword", rendered);
    }

    acc.finish()
}

pub fn render_yul_default_case(
    source: &str,
    node: &YulDefaultCase,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let default_keyword = &node.default_keyword;

        let rendered = render_terminal(source, &default_keyword.range);

        acc.add("default_keyword", "YulDefaultKeyword", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_yul_flags_declaration(
    source: &str,
    node: &YulFlagsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "YulOpenParen", rendered);
    }

    {
        let flags = &node.flags;

        let rendered = render_yul_flags(source, flags, depth + 1);

        acc.add("flags", "YulFlags", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "YulCloseParen", rendered);
    }

    acc.finish()
}

pub fn render_yul_for_statement(
    source: &str,
    node: &YulForStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let for_keyword = &node.for_keyword;

        let rendered = render_terminal(source, &for_keyword.range);

        acc.add("for_keyword", "YulForKeyword", rendered);
    }

    {
        let initialization = &node.initialization;

        let rendered = render_yul_block(source, initialization, depth + 1);

        acc.add("initialization", "YulBlock", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_yul_expression(source, condition, depth + 1);

        acc.add("condition", "YulExpression", rendered);
    }

    {
        let iterator = &node.iterator;

        let rendered = render_yul_block(source, iterator, depth + 1);

        acc.add("iterator", "YulBlock", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_yul_function_call_expression(
    source: &str,
    node: &YulFunctionCallExpression,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let operand = &node.operand;

        let rendered = render_yul_expression(source, operand, depth + 1);

        acc.add("operand", "YulExpression", rendered);
    }

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "YulOpenParen", rendered);
    }

    {
        let arguments = &node.arguments;

        let rendered = render_yul_arguments(source, arguments, depth + 1);

        acc.add("arguments", "YulArguments", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "YulCloseParen", rendered);
    }

    acc.finish()
}

pub fn render_yul_function_definition(
    source: &str,
    node: &YulFunctionDefinition,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let function_keyword = &node.function_keyword;

        let rendered = render_terminal(source, &function_keyword.range);

        acc.add("function_keyword", "YulFunctionKeyword", rendered);
    }

    {
        let name = &node.name;

        let rendered = render_terminal(source, &name.range);

        acc.add("name", "YulIdentifier", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_yul_parameters_declaration(source, parameters, depth + 1);

        acc.add("parameters", "YulParametersDeclaration", rendered);
    }

    if let Some(ref returns) = node.returns {
        let rendered = render_yul_returns_declaration(source, returns, depth + 1);

        acc.add("returns", "YulReturnsDeclaration", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_yul_if_statement(
    source: &str,
    node: &YulIfStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let if_keyword = &node.if_keyword;

        let rendered = render_terminal(source, &if_keyword.range);

        acc.add("if_keyword", "YulIfKeyword", rendered);
    }

    {
        let condition = &node.condition;

        let rendered = render_yul_expression(source, condition, depth + 1);

        acc.add("condition", "YulExpression", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_yul_leave_statement(
    source: &str,
    node: &YulLeaveStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let leave_keyword = &node.leave_keyword;

        let rendered = render_terminal(source, &leave_keyword.range);

        acc.add("leave_keyword", "YulLeaveKeyword", rendered);
    }

    acc.finish()
}

pub fn render_yul_parameters_declaration(
    source: &str,
    node: &YulParametersDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let open_paren = &node.open_paren;

        let rendered = render_terminal(source, &open_paren.range);

        acc.add("open_paren", "YulOpenParen", rendered);
    }

    {
        let parameters = &node.parameters;

        let rendered = render_yul_parameters(source, parameters, depth + 1);

        acc.add("parameters", "YulParameters", rendered);
    }

    {
        let close_paren = &node.close_paren;

        let rendered = render_terminal(source, &close_paren.range);

        acc.add("close_paren", "YulCloseParen", rendered);
    }

    acc.finish()
}

pub fn render_yul_returns_declaration(
    source: &str,
    node: &YulReturnsDeclaration,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let minus_greater_than = &node.minus_greater_than;

        let rendered = render_terminal(source, &minus_greater_than.range);

        acc.add("minus_greater_than", "YulMinusGreaterThan", rendered);
    }

    {
        let variables = &node.variables;

        let rendered = render_yul_variable_names(source, variables, depth + 1);

        acc.add("variables", "YulVariableNames", rendered);
    }

    acc.finish()
}

pub fn render_yul_switch_statement(
    source: &str,
    node: &YulSwitchStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let switch_keyword = &node.switch_keyword;

        let rendered = render_terminal(source, &switch_keyword.range);

        acc.add("switch_keyword", "YulSwitchKeyword", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_yul_expression(source, expression, depth + 1);

        acc.add("expression", "YulExpression", rendered);
    }

    {
        let cases = &node.cases;

        let rendered = render_yul_switch_cases(source, cases, depth + 1);

        acc.add("cases", "YulSwitchCases", rendered);
    }

    acc.finish()
}

pub fn render_yul_value_case(source: &str, node: &YulValueCase, depth: usize) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let case_keyword = &node.case_keyword;

        let rendered = render_terminal(source, &case_keyword.range);

        acc.add("case_keyword", "YulCaseKeyword", rendered);
    }

    {
        let value = &node.value;

        let rendered = render_yul_literal(source, value, depth + 1);

        acc.add("value", "YulLiteral", rendered);
    }

    {
        let body = &node.body;

        let rendered = render_yul_block(source, body, depth + 1);

        acc.add("body", "YulBlock", rendered);
    }

    acc.finish()
}

pub fn render_yul_variable_assignment_statement(
    source: &str,
    node: &YulVariableAssignmentStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let variables = &node.variables;

        let rendered = render_yul_paths(source, variables, depth + 1);

        acc.add("variables", "YulPaths", rendered);
    }

    {
        let assignment = &node.assignment;

        let rendered = render_terminal(source, &assignment.range);

        acc.add("assignment", "YulColonEqual", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_yul_expression(source, expression, depth + 1);

        acc.add("expression", "YulExpression", rendered);
    }

    acc.finish()
}

pub fn render_yul_variable_declaration_statement(
    source: &str,
    node: &YulVariableDeclarationStatement,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let let_keyword = &node.let_keyword;

        let rendered = render_terminal(source, &let_keyword.range);

        acc.add("let_keyword", "YulLetKeyword", rendered);
    }

    {
        let variables = &node.variables;

        let rendered = render_yul_variable_names(source, variables, depth + 1);

        acc.add("variables", "YulVariableNames", rendered);
    }

    if let Some(ref value) = node.value {
        let rendered = render_yul_variable_declaration_value(source, value, depth + 1);

        acc.add("value", "YulVariableDeclarationValue", rendered);
    }

    acc.finish()
}

pub fn render_yul_variable_declaration_value(
    source: &str,
    node: &YulVariableDeclarationValue,
    depth: usize,
) -> RenderedOutput {
    let mut acc = ChildrenAccumulator::new(source, depth + 1);

    {
        let assignment = &node.assignment;

        let rendered = render_terminal(source, &assignment.range);

        acc.add("assignment", "YulColonEqual", rendered);
    }

    {
        let expression = &node.expression;

        let rendered = render_yul_expression(source, expression, depth + 1);

        acc.add("expression", "YulExpression", rendered);
    }

    acc.finish()
}

//
// Choices:
//

pub fn render_abicoder_version(
    source: &str,
    node: &AbicoderVersion,
    depth: usize,
) -> RenderedOutput {
    match node {
        AbicoderVersion::AbicoderV1Keyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("abicoder_v1_keyword", "AbicoderV1Keyword")
                ),
            );
            (range, frags)
        }

        AbicoderVersion::AbicoderV2Keyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("abicoder_v2_keyword", "AbicoderV2Keyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_arguments_declaration(
    source: &str,
    node: &ArgumentsDeclaration,
    depth: usize,
) -> RenderedOutput {
    match node {
        ArgumentsDeclaration::PositionalArgumentsDeclaration(element) => {
            let (range, mut frags) =
                render_positional_arguments_declaration(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "positional_arguments_declaration",
                        "PositionalArgumentsDeclaration"
                    )
                ),
            );
            (range, frags)
        }

        ArgumentsDeclaration::NamedArgumentsDeclaration(element) => {
            let (range, mut frags) = render_named_arguments_declaration(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("named_arguments_declaration", "NamedArgumentsDeclaration")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_constructor_attribute(
    source: &str,
    node: &ConstructorAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        ConstructorAttribute::ModifierInvocation(element) => {
            let (range, mut frags) = render_modifier_invocation(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("modifier_invocation", "ModifierInvocation")
                ),
            );
            (range, frags)
        }

        ConstructorAttribute::InternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("internal_keyword", "InternalKeyword")
                ),
            );
            (range, frags)
        }

        ConstructorAttribute::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }

        ConstructorAttribute::PublicKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("public_keyword", "PublicKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_contract_member(source: &str, node: &ContractMember, depth: usize) -> RenderedOutput {
    match node {
        ContractMember::UsingDirective(element) => {
            let (range, mut frags) = render_using_directive(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("using_directive", "UsingDirective")
                ),
            );
            (range, frags)
        }

        ContractMember::FunctionDefinition(element) => {
            let (range, mut frags) = render_function_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("function_definition", "FunctionDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::ConstructorDefinition(element) => {
            let (range, mut frags) = render_constructor_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("constructor_definition", "ConstructorDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::ReceiveFunctionDefinition(element) => {
            let (range, mut frags) = render_receive_function_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("receive_function_definition", "ReceiveFunctionDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::FallbackFunctionDefinition(element) => {
            let (range, mut frags) = render_fallback_function_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("fallback_function_definition", "FallbackFunctionDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::ModifierDefinition(element) => {
            let (range, mut frags) = render_modifier_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("modifier_definition", "ModifierDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::StructDefinition(element) => {
            let (range, mut frags) = render_struct_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("struct_definition", "StructDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::EnumDefinition(element) => {
            let (range, mut frags) = render_enum_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("enum_definition", "EnumDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::EventDefinition(element) => {
            let (range, mut frags) = render_event_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("event_definition", "EventDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::ErrorDefinition(element) => {
            let (range, mut frags) = render_error_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("error_definition", "ErrorDefinition")
                ),
            );
            (range, frags)
        }

        ContractMember::UserDefinedValueTypeDefinition(element) => {
            let (range, mut frags) =
                render_user_defined_value_type_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "user_defined_value_type_definition",
                        "UserDefinedValueTypeDefinition"
                    )
                ),
            );
            (range, frags)
        }

        ContractMember::StateVariableDefinition(element) => {
            let (range, mut frags) = render_state_variable_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("state_variable_definition", "StateVariableDefinition")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_contract_specifier(
    source: &str,
    node: &ContractSpecifier,
    depth: usize,
) -> RenderedOutput {
    match node {
        ContractSpecifier::InheritanceSpecifier(element) => {
            let (range, mut frags) = render_inheritance_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("inheritance_specifier", "InheritanceSpecifier")
                ),
            );
            (range, frags)
        }

        ContractSpecifier::StorageLayoutSpecifier(element) => {
            let (range, mut frags) = render_storage_layout_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("storage_layout_specifier", "StorageLayoutSpecifier")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_elementary_type(source: &str, node: &ElementaryType, depth: usize) -> RenderedOutput {
    match node {
        ElementaryType::BoolKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("bool_keyword", "BoolKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::StringKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("string_keyword", "StringKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::AddressType(element) => {
            let (range, mut frags) = render_address_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("address_type", "AddressType")
                ),
            );
            (range, frags)
        }

        ElementaryType::BytesKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("bytes_keyword", "BytesKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::IntKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("int_keyword", "IntKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::UintKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("uint_keyword", "UintKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::FixedKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("fixed_keyword", "FixedKeyword")
                ),
            );
            (range, frags)
        }

        ElementaryType::UfixedKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("ufixed_keyword", "UfixedKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_experimental_feature(
    source: &str,
    node: &ExperimentalFeature,
    depth: usize,
) -> RenderedOutput {
    match node {
        ExperimentalFeature::ABIEncoderV2Keyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("abi_encoder_v2_keyword", "ABIEncoderV2Keyword")
                ),
            );
            (range, frags)
        }

        ExperimentalFeature::SMTCheckerKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("smt_checker_keyword", "SMTCheckerKeyword")
                ),
            );
            (range, frags)
        }

        ExperimentalFeature::SolidityKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("solidity_keyword", "SolidityKeyword")
                ),
            );
            (range, frags)
        }

        ExperimentalFeature::PragmaStringLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_string_literal", "PragmaStringLiteral")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_expression(source: &str, node: &Expression, depth: usize) -> RenderedOutput {
    match node {
        Expression::AssignmentExpression(element) => {
            let (range, mut frags) = render_assignment_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("assignment_expression", "AssignmentExpression")
                ),
            );
            (range, frags)
        }

        Expression::ConditionalExpression(element) => {
            let (range, mut frags) = render_conditional_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("conditional_expression", "ConditionalExpression")
                ),
            );
            (range, frags)
        }

        Expression::OrExpression(element) => {
            let (range, mut frags) = render_or_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("or_expression", "OrExpression")
                ),
            );
            (range, frags)
        }

        Expression::AndExpression(element) => {
            let (range, mut frags) = render_and_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("and_expression", "AndExpression")
                ),
            );
            (range, frags)
        }

        Expression::EqualityExpression(element) => {
            let (range, mut frags) = render_equality_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("equality_expression", "EqualityExpression")
                ),
            );
            (range, frags)
        }

        Expression::InequalityExpression(element) => {
            let (range, mut frags) = render_inequality_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("inequality_expression", "InequalityExpression")
                ),
            );
            (range, frags)
        }

        Expression::BitwiseOrExpression(element) => {
            let (range, mut frags) = render_bitwise_or_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("bitwise_or_expression", "BitwiseOrExpression")
                ),
            );
            (range, frags)
        }

        Expression::BitwiseXorExpression(element) => {
            let (range, mut frags) = render_bitwise_xor_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("bitwise_xor_expression", "BitwiseXorExpression")
                ),
            );
            (range, frags)
        }

        Expression::BitwiseAndExpression(element) => {
            let (range, mut frags) = render_bitwise_and_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("bitwise_and_expression", "BitwiseAndExpression")
                ),
            );
            (range, frags)
        }

        Expression::ShiftExpression(element) => {
            let (range, mut frags) = render_shift_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("shift_expression", "ShiftExpression")
                ),
            );
            (range, frags)
        }

        Expression::AdditiveExpression(element) => {
            let (range, mut frags) = render_additive_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("additive_expression", "AdditiveExpression")
                ),
            );
            (range, frags)
        }

        Expression::MultiplicativeExpression(element) => {
            let (range, mut frags) = render_multiplicative_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("multiplicative_expression", "MultiplicativeExpression")
                ),
            );
            (range, frags)
        }

        Expression::ExponentiationExpression(element) => {
            let (range, mut frags) = render_exponentiation_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("exponentiation_expression", "ExponentiationExpression")
                ),
            );
            (range, frags)
        }

        Expression::PostfixExpression(element) => {
            let (range, mut frags) = render_postfix_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("postfix_expression", "PostfixExpression")
                ),
            );
            (range, frags)
        }

        Expression::PrefixExpression(element) => {
            let (range, mut frags) = render_prefix_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("prefix_expression", "PrefixExpression")
                ),
            );
            (range, frags)
        }

        Expression::FunctionCallExpression(element) => {
            let (range, mut frags) = render_function_call_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("function_call_expression", "FunctionCallExpression")
                ),
            );
            (range, frags)
        }

        Expression::CallOptionsExpression(element) => {
            let (range, mut frags) = render_call_options_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("call_options_expression", "CallOptionsExpression")
                ),
            );
            (range, frags)
        }

        Expression::MemberAccessExpression(element) => {
            let (range, mut frags) = render_member_access_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("member_access_expression", "MemberAccessExpression")
                ),
            );
            (range, frags)
        }

        Expression::IndexAccessExpression(element) => {
            let (range, mut frags) = render_index_access_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("index_access_expression", "IndexAccessExpression")
                ),
            );
            (range, frags)
        }

        Expression::NewExpression(element) => {
            let (range, mut frags) = render_new_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("new_expression", "NewExpression")
                ),
            );
            (range, frags)
        }

        Expression::TupleExpression(element) => {
            let (range, mut frags) = render_tuple_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("tuple_expression", "TupleExpression")
                ),
            );
            (range, frags)
        }

        Expression::TypeExpression(element) => {
            let (range, mut frags) = render_type_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("type_expression", "TypeExpression")
                ),
            );
            (range, frags)
        }

        Expression::ArrayExpression(element) => {
            let (range, mut frags) = render_array_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("array_expression", "ArrayExpression")
                ),
            );
            (range, frags)
        }

        Expression::HexNumberExpression(element) => {
            let (range, mut frags) = render_hex_number_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("hex_number_expression", "HexNumberExpression")
                ),
            );
            (range, frags)
        }

        Expression::DecimalNumberExpression(element) => {
            let (range, mut frags) = render_decimal_number_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("decimal_number_expression", "DecimalNumberExpression")
                ),
            );
            (range, frags)
        }

        Expression::StringExpression(element) => {
            let (range, mut frags) = render_string_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("string_expression", "StringExpression")
                ),
            );
            (range, frags)
        }

        Expression::ElementaryType(element) => {
            let (range, mut frags) = render_elementary_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("elementary_type", "ElementaryType")
                ),
            );
            (range, frags)
        }

        Expression::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }

        Expression::ThisKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("this_keyword", "ThisKeyword")
                ),
            );
            (range, frags)
        }

        Expression::SuperKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("super_keyword", "SuperKeyword")
                ),
            );
            (range, frags)
        }

        Expression::TrueKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("true_keyword", "TrueKeyword")
                ),
            );
            (range, frags)
        }

        Expression::FalseKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("false_keyword", "FalseKeyword")
                ),
            );
            (range, frags)
        }

        Expression::Identifier(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier", "Identifier")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_additive_expression_operator(
    source: &str,
    node: &Expression_AdditiveExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_AdditiveExpression_Operator::Minus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("minus", "Minus")),
            );
            (range, frags)
        }

        Expression_AdditiveExpression_Operator::Plus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("plus", "Plus")),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_assignment_expression_operator(
    source: &str,
    node: &Expression_AssignmentExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_AssignmentExpression_Operator::AmpersandEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("ampersand_equal", "AmpersandEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::AsteriskEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("asterisk_equal", "AsteriskEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::BarEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("bar_equal", "BarEqual")),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::CaretEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("caret_equal", "CaretEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::Equal(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("equal", "Equal")),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::GreaterThanGreaterThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "greater_than_greater_than_equal",
                        "GreaterThanGreaterThanEqual"
                    )
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::GreaterThanGreaterThanGreaterThanEqual(
            element,
        ) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "greater_than_greater_than_greater_than_equal",
                        "GreaterThanGreaterThanGreaterThanEqual"
                    )
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::LessThanLessThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("less_than_less_than_equal", "LessThanLessThanEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::MinusEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("minus_equal", "MinusEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::PercentEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("percent_equal", "PercentEqual")
                ),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::PlusEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("plus_equal", "PlusEqual")),
            );
            (range, frags)
        }

        Expression_AssignmentExpression_Operator::SlashEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("slash_equal", "SlashEqual")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_equality_expression_operator(
    source: &str,
    node: &Expression_EqualityExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_EqualityExpression_Operator::BangEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("bang_equal", "BangEqual")),
            );
            (range, frags)
        }

        Expression_EqualityExpression_Operator::EqualEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("equal_equal", "EqualEqual")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_inequality_expression_operator(
    source: &str,
    node: &Expression_InequalityExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_InequalityExpression_Operator::GreaterThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("greater_than", "GreaterThan")
                ),
            );
            (range, frags)
        }

        Expression_InequalityExpression_Operator::GreaterThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("greater_than_equal", "GreaterThanEqual")
                ),
            );
            (range, frags)
        }

        Expression_InequalityExpression_Operator::LessThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("less_than", "LessThan")),
            );
            (range, frags)
        }

        Expression_InequalityExpression_Operator::LessThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("less_than_equal", "LessThanEqual")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_multiplicative_expression_operator(
    source: &str,
    node: &Expression_MultiplicativeExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_MultiplicativeExpression_Operator::Asterisk(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("asterisk", "Asterisk")),
            );
            (range, frags)
        }

        Expression_MultiplicativeExpression_Operator::Percent(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("percent", "Percent")),
            );
            (range, frags)
        }

        Expression_MultiplicativeExpression_Operator::Slash(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("slash", "Slash")),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_postfix_expression_operator(
    source: &str,
    node: &Expression_PostfixExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_PostfixExpression_Operator::MinusMinus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("minus_minus", "MinusMinus")
                ),
            );
            (range, frags)
        }

        Expression_PostfixExpression_Operator::PlusPlus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("plus_plus", "PlusPlus")),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_prefix_expression_operator(
    source: &str,
    node: &Expression_PrefixExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_PrefixExpression_Operator::Bang(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("bang", "Bang")),
            );
            (range, frags)
        }

        Expression_PrefixExpression_Operator::DeleteKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("delete_keyword", "DeleteKeyword")
                ),
            );
            (range, frags)
        }

        Expression_PrefixExpression_Operator::Minus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("minus", "Minus")),
            );
            (range, frags)
        }

        Expression_PrefixExpression_Operator::MinusMinus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("minus_minus", "MinusMinus")
                ),
            );
            (range, frags)
        }

        Expression_PrefixExpression_Operator::PlusPlus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("plus_plus", "PlusPlus")),
            );
            (range, frags)
        }

        Expression_PrefixExpression_Operator::Tilde(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("tilde", "Tilde")),
            );
            (range, frags)
        }
    }
}

pub fn render_expression_shift_expression_operator(
    source: &str,
    node: &Expression_ShiftExpression_Operator,
    depth: usize,
) -> RenderedOutput {
    match node {
        Expression_ShiftExpression_Operator::GreaterThanGreaterThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("greater_than_greater_than", "GreaterThanGreaterThan")
                ),
            );
            (range, frags)
        }

        Expression_ShiftExpression_Operator::GreaterThanGreaterThanGreaterThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "greater_than_greater_than_greater_than",
                        "GreaterThanGreaterThanGreaterThan"
                    )
                ),
            );
            (range, frags)
        }

        Expression_ShiftExpression_Operator::LessThanLessThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("less_than_less_than", "LessThanLessThan")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_fallback_function_attribute(
    source: &str,
    node: &FallbackFunctionAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        FallbackFunctionAttribute::ModifierInvocation(element) => {
            let (range, mut frags) = render_modifier_invocation(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("modifier_invocation", "ModifierInvocation")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::OverrideSpecifier(element) => {
            let (range, mut frags) = render_override_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("override_specifier", "OverrideSpecifier")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::ExternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("external_keyword", "ExternalKeyword")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::PureKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pure_keyword", "PureKeyword")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::ViewKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("view_keyword", "ViewKeyword")
                ),
            );
            (range, frags)
        }

        FallbackFunctionAttribute::VirtualKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("virtual_keyword", "VirtualKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_for_statement_condition(
    source: &str,
    node: &ForStatementCondition,
    depth: usize,
) -> RenderedOutput {
    match node {
        ForStatementCondition::ExpressionStatement(element) => {
            let (range, mut frags) = render_expression_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("expression_statement", "ExpressionStatement")
                ),
            );
            (range, frags)
        }

        ForStatementCondition::Semicolon(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("semicolon", "Semicolon")),
            );
            (range, frags)
        }
    }
}

pub fn render_for_statement_initialization(
    source: &str,
    node: &ForStatementInitialization,
    depth: usize,
) -> RenderedOutput {
    match node {
        ForStatementInitialization::VariableDeclarationStatement(element) => {
            let (range, mut frags) = render_variable_declaration_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "variable_declaration_statement",
                        "VariableDeclarationStatement"
                    )
                ),
            );
            (range, frags)
        }

        ForStatementInitialization::ExpressionStatement(element) => {
            let (range, mut frags) = render_expression_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("expression_statement", "ExpressionStatement")
                ),
            );
            (range, frags)
        }

        ForStatementInitialization::Semicolon(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("semicolon", "Semicolon")),
            );
            (range, frags)
        }
    }
}

pub fn render_function_attribute(
    source: &str,
    node: &FunctionAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        FunctionAttribute::ModifierInvocation(element) => {
            let (range, mut frags) = render_modifier_invocation(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("modifier_invocation", "ModifierInvocation")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::OverrideSpecifier(element) => {
            let (range, mut frags) = render_override_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("override_specifier", "OverrideSpecifier")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::ExternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("external_keyword", "ExternalKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::InternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("internal_keyword", "InternalKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::PrivateKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("private_keyword", "PrivateKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::PublicKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("public_keyword", "PublicKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::PureKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pure_keyword", "PureKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::ViewKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("view_keyword", "ViewKeyword")
                ),
            );
            (range, frags)
        }

        FunctionAttribute::VirtualKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("virtual_keyword", "VirtualKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_function_body(source: &str, node: &FunctionBody, depth: usize) -> RenderedOutput {
    match node {
        FunctionBody::Block(element) => {
            let (range, mut frags) = render_block(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("block", "Block")),
            );
            (range, frags)
        }

        FunctionBody::Semicolon(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("semicolon", "Semicolon")),
            );
            (range, frags)
        }
    }
}

pub fn render_function_name(source: &str, node: &FunctionName, depth: usize) -> RenderedOutput {
    match node {
        FunctionName::Identifier(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier", "Identifier")
                ),
            );
            (range, frags)
        }

        FunctionName::FallbackKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("fallback_keyword", "FallbackKeyword")
                ),
            );
            (range, frags)
        }

        FunctionName::ReceiveKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("receive_keyword", "ReceiveKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_function_type_attribute(
    source: &str,
    node: &FunctionTypeAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        FunctionTypeAttribute::InternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("internal_keyword", "InternalKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::ExternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("external_keyword", "ExternalKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::PrivateKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("private_keyword", "PrivateKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::PublicKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("public_keyword", "PublicKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::PureKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pure_keyword", "PureKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::ViewKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("view_keyword", "ViewKeyword")
                ),
            );
            (range, frags)
        }

        FunctionTypeAttribute::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_identifier_path_element(
    source: &str,
    node: &IdentifierPathElement,
    depth: usize,
) -> RenderedOutput {
    match node {
        IdentifierPathElement::Identifier(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier", "Identifier")
                ),
            );
            (range, frags)
        }

        IdentifierPathElement::AddressKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("address_keyword", "AddressKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_import_clause(source: &str, node: &ImportClause, depth: usize) -> RenderedOutput {
    match node {
        ImportClause::PathImport(element) => {
            let (range, mut frags) = render_path_import(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("path_import", "PathImport")
                ),
            );
            (range, frags)
        }

        ImportClause::NamedImport(element) => {
            let (range, mut frags) = render_named_import(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("named_import", "NamedImport")
                ),
            );
            (range, frags)
        }

        ImportClause::ImportDeconstruction(element) => {
            let (range, mut frags) = render_import_deconstruction(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("import_deconstruction", "ImportDeconstruction")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_mapping_key_type(
    source: &str,
    node: &MappingKeyType,
    depth: usize,
) -> RenderedOutput {
    match node {
        MappingKeyType::ElementaryType(element) => {
            let (range, mut frags) = render_elementary_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("elementary_type", "ElementaryType")
                ),
            );
            (range, frags)
        }

        MappingKeyType::IdentifierPath(element) => {
            let (range, mut frags) = render_identifier_path(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier_path", "IdentifierPath")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_modifier_attribute(
    source: &str,
    node: &ModifierAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        ModifierAttribute::OverrideSpecifier(element) => {
            let (range, mut frags) = render_override_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("override_specifier", "OverrideSpecifier")
                ),
            );
            (range, frags)
        }

        ModifierAttribute::VirtualKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("virtual_keyword", "VirtualKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_modifier_body(source: &str, node: &ModifierBody, depth: usize) -> RenderedOutput {
    match node {
        ModifierBody::Block(element) => {
            let (range, mut frags) = render_block(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("block", "Block")),
            );
            (range, frags)
        }

        ModifierBody::Semicolon(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("semicolon", "Semicolon")),
            );
            (range, frags)
        }
    }
}

pub fn render_number_unit(source: &str, node: &NumberUnit, depth: usize) -> RenderedOutput {
    match node {
        NumberUnit::WeiKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("wei_keyword", "WeiKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::GweiKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("gwei_keyword", "GweiKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::EtherKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("ether_keyword", "EtherKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::SecondsKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("seconds_keyword", "SecondsKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::MinutesKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("minutes_keyword", "MinutesKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::HoursKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("hours_keyword", "HoursKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::DaysKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("days_keyword", "DaysKeyword")
                ),
            );
            (range, frags)
        }

        NumberUnit::WeeksKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("weeks_keyword", "WeeksKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_pragma(source: &str, node: &Pragma, depth: usize) -> RenderedOutput {
    match node {
        Pragma::VersionPragma(element) => {
            let (range, mut frags) = render_version_pragma(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("version_pragma", "VersionPragma")
                ),
            );
            (range, frags)
        }

        Pragma::AbicoderPragma(element) => {
            let (range, mut frags) = render_abicoder_pragma(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("abicoder_pragma", "AbicoderPragma")
                ),
            );
            (range, frags)
        }

        Pragma::ExperimentalPragma(element) => {
            let (range, mut frags) = render_experimental_pragma(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("experimental_pragma", "ExperimentalPragma")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_receive_function_attribute(
    source: &str,
    node: &ReceiveFunctionAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        ReceiveFunctionAttribute::ModifierInvocation(element) => {
            let (range, mut frags) = render_modifier_invocation(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("modifier_invocation", "ModifierInvocation")
                ),
            );
            (range, frags)
        }

        ReceiveFunctionAttribute::OverrideSpecifier(element) => {
            let (range, mut frags) = render_override_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("override_specifier", "OverrideSpecifier")
                ),
            );
            (range, frags)
        }

        ReceiveFunctionAttribute::ExternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("external_keyword", "ExternalKeyword")
                ),
            );
            (range, frags)
        }

        ReceiveFunctionAttribute::PayableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("payable_keyword", "PayableKeyword")
                ),
            );
            (range, frags)
        }

        ReceiveFunctionAttribute::VirtualKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("virtual_keyword", "VirtualKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_source_unit_member(
    source: &str,
    node: &SourceUnitMember,
    depth: usize,
) -> RenderedOutput {
    match node {
        SourceUnitMember::PragmaDirective(element) => {
            let (range, mut frags) = render_pragma_directive(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_directive", "PragmaDirective")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::ImportDirective(element) => {
            let (range, mut frags) = render_import_directive(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("import_directive", "ImportDirective")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::ContractDefinition(element) => {
            let (range, mut frags) = render_contract_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("contract_definition", "ContractDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::InterfaceDefinition(element) => {
            let (range, mut frags) = render_interface_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("interface_definition", "InterfaceDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::LibraryDefinition(element) => {
            let (range, mut frags) = render_library_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("library_definition", "LibraryDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::StructDefinition(element) => {
            let (range, mut frags) = render_struct_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("struct_definition", "StructDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::EnumDefinition(element) => {
            let (range, mut frags) = render_enum_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("enum_definition", "EnumDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::FunctionDefinition(element) => {
            let (range, mut frags) = render_function_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("function_definition", "FunctionDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::ErrorDefinition(element) => {
            let (range, mut frags) = render_error_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("error_definition", "ErrorDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::UserDefinedValueTypeDefinition(element) => {
            let (range, mut frags) =
                render_user_defined_value_type_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "user_defined_value_type_definition",
                        "UserDefinedValueTypeDefinition"
                    )
                ),
            );
            (range, frags)
        }

        SourceUnitMember::UsingDirective(element) => {
            let (range, mut frags) = render_using_directive(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("using_directive", "UsingDirective")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::EventDefinition(element) => {
            let (range, mut frags) = render_event_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("event_definition", "EventDefinition")
                ),
            );
            (range, frags)
        }

        SourceUnitMember::ConstantDefinition(element) => {
            let (range, mut frags) = render_constant_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("constant_definition", "ConstantDefinition")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_state_variable_attribute(
    source: &str,
    node: &StateVariableAttribute,
    depth: usize,
) -> RenderedOutput {
    match node {
        StateVariableAttribute::OverrideSpecifier(element) => {
            let (range, mut frags) = render_override_specifier(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("override_specifier", "OverrideSpecifier")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::ConstantKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("constant_keyword", "ConstantKeyword")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::InternalKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("internal_keyword", "InternalKeyword")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::PrivateKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("private_keyword", "PrivateKeyword")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::PublicKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("public_keyword", "PublicKeyword")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::ImmutableKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("immutable_keyword", "ImmutableKeyword")
                ),
            );
            (range, frags)
        }

        StateVariableAttribute::TransientKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("transient_keyword", "TransientKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_statement(source: &str, node: &Statement, depth: usize) -> RenderedOutput {
    match node {
        Statement::IfStatement(element) => {
            let (range, mut frags) = render_if_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("if_statement", "IfStatement")
                ),
            );
            (range, frags)
        }

        Statement::ForStatement(element) => {
            let (range, mut frags) = render_for_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("for_statement", "ForStatement")
                ),
            );
            (range, frags)
        }

        Statement::WhileStatement(element) => {
            let (range, mut frags) = render_while_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("while_statement", "WhileStatement")
                ),
            );
            (range, frags)
        }

        Statement::DoWhileStatement(element) => {
            let (range, mut frags) = render_do_while_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("do_while_statement", "DoWhileStatement")
                ),
            );
            (range, frags)
        }

        Statement::ContinueStatement(element) => {
            let (range, mut frags) = render_continue_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("continue_statement", "ContinueStatement")
                ),
            );
            (range, frags)
        }

        Statement::BreakStatement(element) => {
            let (range, mut frags) = render_break_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("break_statement", "BreakStatement")
                ),
            );
            (range, frags)
        }

        Statement::ReturnStatement(element) => {
            let (range, mut frags) = render_return_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("return_statement", "ReturnStatement")
                ),
            );
            (range, frags)
        }

        Statement::EmitStatement(element) => {
            let (range, mut frags) = render_emit_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("emit_statement", "EmitStatement")
                ),
            );
            (range, frags)
        }

        Statement::TryStatement(element) => {
            let (range, mut frags) = render_try_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("try_statement", "TryStatement")
                ),
            );
            (range, frags)
        }

        Statement::RevertStatement(element) => {
            let (range, mut frags) = render_revert_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("revert_statement", "RevertStatement")
                ),
            );
            (range, frags)
        }

        Statement::AssemblyStatement(element) => {
            let (range, mut frags) = render_assembly_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("assembly_statement", "AssemblyStatement")
                ),
            );
            (range, frags)
        }

        Statement::Block(element) => {
            let (range, mut frags) = render_block(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("block", "Block")),
            );
            (range, frags)
        }

        Statement::UncheckedBlock(element) => {
            let (range, mut frags) = render_unchecked_block(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("unchecked_block", "UncheckedBlock")
                ),
            );
            (range, frags)
        }

        Statement::VariableDeclarationStatement(element) => {
            let (range, mut frags) = render_variable_declaration_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "variable_declaration_statement",
                        "VariableDeclarationStatement"
                    )
                ),
            );
            (range, frags)
        }

        Statement::ExpressionStatement(element) => {
            let (range, mut frags) = render_expression_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("expression_statement", "ExpressionStatement")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_storage_location(
    source: &str,
    node: &StorageLocation,
    depth: usize,
) -> RenderedOutput {
    match node {
        StorageLocation::MemoryKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("memory_keyword", "MemoryKeyword")
                ),
            );
            (range, frags)
        }

        StorageLocation::StorageKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("storage_keyword", "StorageKeyword")
                ),
            );
            (range, frags)
        }

        StorageLocation::CallDataKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("call_data_keyword", "CallDataKeyword")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_string_expression(
    source: &str,
    node: &StringExpression,
    depth: usize,
) -> RenderedOutput {
    match node {
        StringExpression::StringLiterals(element) => {
            let (range, mut frags) = render_string_literals(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("string_literals", "StringLiterals")
                ),
            );
            (range, frags)
        }

        StringExpression::HexStringLiterals(element) => {
            let (range, mut frags) = render_hex_string_literals(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("hex_string_literals", "HexStringLiterals")
                ),
            );
            (range, frags)
        }

        StringExpression::UnicodeStringLiterals(element) => {
            let (range, mut frags) = render_unicode_string_literals(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("unicode_string_literals", "UnicodeStringLiterals")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_type_name(source: &str, node: &TypeName, depth: usize) -> RenderedOutput {
    match node {
        TypeName::ArrayTypeName(element) => {
            let (range, mut frags) = render_array_type_name(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("array_type_name", "ArrayTypeName")
                ),
            );
            (range, frags)
        }

        TypeName::FunctionType(element) => {
            let (range, mut frags) = render_function_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("function_type", "FunctionType")
                ),
            );
            (range, frags)
        }

        TypeName::MappingType(element) => {
            let (range, mut frags) = render_mapping_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("mapping_type", "MappingType")
                ),
            );
            (range, frags)
        }

        TypeName::ElementaryType(element) => {
            let (range, mut frags) = render_elementary_type(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("elementary_type", "ElementaryType")
                ),
            );
            (range, frags)
        }

        TypeName::IdentifierPath(element) => {
            let (range, mut frags) = render_identifier_path(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier_path", "IdentifierPath")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_using_clause(source: &str, node: &UsingClause, depth: usize) -> RenderedOutput {
    match node {
        UsingClause::IdentifierPath(element) => {
            let (range, mut frags) = render_identifier_path(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("identifier_path", "IdentifierPath")
                ),
            );
            (range, frags)
        }

        UsingClause::UsingDeconstruction(element) => {
            let (range, mut frags) = render_using_deconstruction(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("using_deconstruction", "UsingDeconstruction")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_using_operator(source: &str, node: &UsingOperator, depth: usize) -> RenderedOutput {
    match node {
        UsingOperator::Ampersand(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("ampersand", "Ampersand")),
            );
            (range, frags)
        }

        UsingOperator::Asterisk(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("asterisk", "Asterisk")),
            );
            (range, frags)
        }

        UsingOperator::BangEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("bang_equal", "BangEqual")),
            );
            (range, frags)
        }

        UsingOperator::Bar(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(0, format!(" \u{25ba} {}", format_label_kind("bar", "Bar")));
            (range, frags)
        }

        UsingOperator::Caret(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("caret", "Caret")),
            );
            (range, frags)
        }

        UsingOperator::EqualEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("equal_equal", "EqualEqual")
                ),
            );
            (range, frags)
        }

        UsingOperator::GreaterThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("greater_than", "GreaterThan")
                ),
            );
            (range, frags)
        }

        UsingOperator::GreaterThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("greater_than_equal", "GreaterThanEqual")
                ),
            );
            (range, frags)
        }

        UsingOperator::LessThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("less_than", "LessThan")),
            );
            (range, frags)
        }

        UsingOperator::LessThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("less_than_equal", "LessThanEqual")
                ),
            );
            (range, frags)
        }

        UsingOperator::Minus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("minus", "Minus")),
            );
            (range, frags)
        }

        UsingOperator::Percent(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("percent", "Percent")),
            );
            (range, frags)
        }

        UsingOperator::Plus(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("plus", "Plus")),
            );
            (range, frags)
        }

        UsingOperator::Slash(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("slash", "Slash")),
            );
            (range, frags)
        }

        UsingOperator::Tilde(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("tilde", "Tilde")),
            );
            (range, frags)
        }
    }
}

pub fn render_using_target(source: &str, node: &UsingTarget, depth: usize) -> RenderedOutput {
    match node {
        UsingTarget::TypeName(element) => {
            let (range, mut frags) = render_type_name(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("type_name", "TypeName")),
            );
            (range, frags)
        }

        UsingTarget::Asterisk(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("asterisk", "Asterisk")),
            );
            (range, frags)
        }
    }
}

pub fn render_variable_declaration_target(
    source: &str,
    node: &VariableDeclarationTarget,
    depth: usize,
) -> RenderedOutput {
    match node {
        VariableDeclarationTarget::SingleTypedDeclaration(element) => {
            let (range, mut frags) = render_single_typed_declaration(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("single_typed_declaration", "SingleTypedDeclaration")
                ),
            );
            (range, frags)
        }

        VariableDeclarationTarget::MultiTypedDeclaration(element) => {
            let (range, mut frags) = render_multi_typed_declaration(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("multi_typed_declaration", "MultiTypedDeclaration")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_version_pragma_expression(
    source: &str,
    node: &VersionPragmaExpression,
    depth: usize,
) -> RenderedOutput {
    match node {
        VersionPragmaExpression::VersionPragmaRange(element) => {
            let (range, mut frags) = render_version_pragma_range(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("version_pragma_range", "VersionPragmaRange")
                ),
            );
            (range, frags)
        }

        VersionPragmaExpression::VersionPragmaTerm(element) => {
            let (range, mut frags) = render_version_pragma_term(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("version_pragma_term", "VersionPragmaTerm")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_version_pragma_operator(
    source: &str,
    node: &VersionPragmaOperator,
    depth: usize,
) -> RenderedOutput {
    match node {
        VersionPragmaOperator::PragmaCaret(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_caret", "PragmaCaret")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaTilde(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_tilde", "PragmaTilde")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_equal", "PragmaEqual")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaLessThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_less_than", "PragmaLessThan")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaGreaterThan(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_greater_than", "PragmaGreaterThan")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaLessThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_less_than_equal", "PragmaLessThanEqual")
                ),
            );
            (range, frags)
        }

        VersionPragmaOperator::PragmaGreaterThanEqual(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_greater_than_equal", "PragmaGreaterThanEqual")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_version_pragma_specifier(
    source: &str,
    node: &VersionPragmaSpecifier,
    depth: usize,
) -> RenderedOutput {
    match node {
        VersionPragmaSpecifier::VersionPragmaComponents(element) => {
            let (range, mut frags) = render_version_pragma_components(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("version_pragma_components", "VersionPragmaComponents")
                ),
            );
            (range, frags)
        }

        VersionPragmaSpecifier::PragmaStringLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("pragma_string_literal", "PragmaStringLiteral")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_yul_expression(source: &str, node: &YulExpression, depth: usize) -> RenderedOutput {
    match node {
        YulExpression::YulFunctionCallExpression(element) => {
            let (range, mut frags) = render_yul_function_call_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_function_call_expression", "YulFunctionCallExpression")
                ),
            );
            (range, frags)
        }

        YulExpression::YulLiteral(element) => {
            let (range, mut frags) = render_yul_literal(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_literal", "YulLiteral")
                ),
            );
            (range, frags)
        }

        YulExpression::YulPath(element) => {
            let (range, mut frags) = render_yul_path(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("yul_path", "YulPath")),
            );
            (range, frags)
        }
    }
}

pub fn render_yul_literal(source: &str, node: &YulLiteral, depth: usize) -> RenderedOutput {
    match node {
        YulLiteral::YulTrueKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_true_keyword", "YulTrueKeyword")
                ),
            );
            (range, frags)
        }

        YulLiteral::YulFalseKeyword(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_false_keyword", "YulFalseKeyword")
                ),
            );
            (range, frags)
        }

        YulLiteral::YulDecimalLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_decimal_literal", "YulDecimalLiteral")
                ),
            );
            (range, frags)
        }

        YulLiteral::YulHexLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_hex_literal", "YulHexLiteral")
                ),
            );
            (range, frags)
        }

        YulLiteral::YulHexStringLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_hex_string_literal", "YulHexStringLiteral")
                ),
            );
            (range, frags)
        }

        YulLiteral::YulStringLiteral(element) => {
            let (range, mut frags) = render_terminal(source, &element.range);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_string_literal", "YulStringLiteral")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_yul_statement(source: &str, node: &YulStatement, depth: usize) -> RenderedOutput {
    match node {
        YulStatement::YulBlock(element) => {
            let (range, mut frags) = render_yul_block(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(" \u{25ba} {}", format_label_kind("yul_block", "YulBlock")),
            );
            (range, frags)
        }

        YulStatement::YulFunctionDefinition(element) => {
            let (range, mut frags) = render_yul_function_definition(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_function_definition", "YulFunctionDefinition")
                ),
            );
            (range, frags)
        }

        YulStatement::YulIfStatement(element) => {
            let (range, mut frags) = render_yul_if_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_if_statement", "YulIfStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulForStatement(element) => {
            let (range, mut frags) = render_yul_for_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_for_statement", "YulForStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulSwitchStatement(element) => {
            let (range, mut frags) = render_yul_switch_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_switch_statement", "YulSwitchStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulLeaveStatement(element) => {
            let (range, mut frags) = render_yul_leave_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_leave_statement", "YulLeaveStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulBreakStatement(element) => {
            let (range, mut frags) = render_yul_break_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_break_statement", "YulBreakStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulContinueStatement(element) => {
            let (range, mut frags) = render_yul_continue_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_continue_statement", "YulContinueStatement")
                ),
            );
            (range, frags)
        }

        YulStatement::YulVariableAssignmentStatement(element) => {
            let (range, mut frags) =
                render_yul_variable_assignment_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "yul_variable_assignment_statement",
                        "YulVariableAssignmentStatement"
                    )
                ),
            );
            (range, frags)
        }

        YulStatement::YulVariableDeclarationStatement(element) => {
            let (range, mut frags) =
                render_yul_variable_declaration_statement(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind(
                        "yul_variable_declaration_statement",
                        "YulVariableDeclarationStatement"
                    )
                ),
            );
            (range, frags)
        }

        YulStatement::YulExpression(element) => {
            let (range, mut frags) = render_yul_expression(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_expression", "YulExpression")
                ),
            );
            (range, frags)
        }
    }
}

pub fn render_yul_switch_case(source: &str, node: &YulSwitchCase, depth: usize) -> RenderedOutput {
    match node {
        YulSwitchCase::YulDefaultCase(element) => {
            let (range, mut frags) = render_yul_default_case(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_default_case", "YulDefaultCase")
                ),
            );
            (range, frags)
        }

        YulSwitchCase::YulValueCase(element) => {
            let (range, mut frags) = render_yul_value_case(source, element, depth);

            // U+25BA (►) marks the selected variant of this choice node (see mod.rs legend).
            frags.insert(
                0,
                format!(
                    " \u{25ba} {}",
                    format_label_kind("yul_value_case", "YulValueCase")
                ),
            );
            (range, frags)
        }
    }
}

//
// Repeated & Separated
//

pub fn render_array_values(source: &str, node: &ArrayValues, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_expression(source, element, depth + 1);

        acc.add("item", "Expression", rendered);
    }
    acc.finish()
}

pub fn render_call_options(source: &str, node: &CallOptions, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_named_argument(source, element, depth + 1);

        acc.add("item", "NamedArgument", rendered);
    }
    acc.finish()
}

pub fn render_catch_clauses(source: &str, node: &CatchClauses, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_catch_clause(source, element, depth + 1);

        acc.add("item", "CatchClause", rendered);
    }
    acc.finish()
}

pub fn render_constructor_attributes(
    source: &str,
    node: &ConstructorAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_constructor_attribute(source, element, depth + 1);

        acc.add("item", "ConstructorAttribute", rendered);
    }
    acc.finish()
}

pub fn render_contract_members(
    source: &str,
    node: &ContractMembers,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_contract_member(source, element, depth + 1);

        acc.add("item", "ContractMember", rendered);
    }
    acc.finish()
}

pub fn render_contract_specifiers(
    source: &str,
    node: &ContractSpecifiers,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_contract_specifier(source, element, depth + 1);

        acc.add("item", "ContractSpecifier", rendered);
    }
    acc.finish()
}

pub fn render_enum_members(source: &str, node: &EnumMembers, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "Identifier", rendered);
    }
    acc.finish()
}

pub fn render_error_parameters(
    source: &str,
    node: &ErrorParameters,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_error_parameter(source, element, depth + 1);

        acc.add("item", "ErrorParameter", rendered);
    }
    acc.finish()
}

pub fn render_event_parameters(
    source: &str,
    node: &EventParameters,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_event_parameter(source, element, depth + 1);

        acc.add("item", "EventParameter", rendered);
    }
    acc.finish()
}

pub fn render_fallback_function_attributes(
    source: &str,
    node: &FallbackFunctionAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_fallback_function_attribute(source, element, depth + 1);

        acc.add("item", "FallbackFunctionAttribute", rendered);
    }
    acc.finish()
}

pub fn render_function_attributes(
    source: &str,
    node: &FunctionAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_function_attribute(source, element, depth + 1);

        acc.add("item", "FunctionAttribute", rendered);
    }
    acc.finish()
}

pub fn render_function_type_attributes(
    source: &str,
    node: &FunctionTypeAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_function_type_attribute(source, element, depth + 1);

        acc.add("item", "FunctionTypeAttribute", rendered);
    }
    acc.finish()
}

pub fn render_hex_string_literals(
    source: &str,
    node: &HexStringLiterals,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "HexStringLiteral", rendered);
    }
    acc.finish()
}

pub fn render_identifier_path(source: &str, node: &IdentifierPath, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_identifier_path_element(source, element, depth + 1);

        acc.add("item", "IdentifierPathElement", rendered);
    }
    acc.finish()
}

pub fn render_import_deconstruction_symbols(
    source: &str,
    node: &ImportDeconstructionSymbols,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_import_deconstruction_symbol(source, element, depth + 1);

        acc.add("item", "ImportDeconstructionSymbol", rendered);
    }
    acc.finish()
}

pub fn render_inheritance_types(
    source: &str,
    node: &InheritanceTypes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_inheritance_type(source, element, depth + 1);

        acc.add("item", "InheritanceType", rendered);
    }
    acc.finish()
}

pub fn render_interface_members(
    source: &str,
    node: &InterfaceMembers,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_contract_member(source, element, depth + 1);

        acc.add("item", "ContractMember", rendered);
    }
    acc.finish()
}

pub fn render_library_members(source: &str, node: &LibraryMembers, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_contract_member(source, element, depth + 1);

        acc.add("item", "ContractMember", rendered);
    }
    acc.finish()
}

pub fn render_modifier_attributes(
    source: &str,
    node: &ModifierAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_modifier_attribute(source, element, depth + 1);

        acc.add("item", "ModifierAttribute", rendered);
    }
    acc.finish()
}

pub fn render_multi_typed_declaration_elements(
    source: &str,
    node: &MultiTypedDeclarationElements,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_multi_typed_declaration_element(source, element, depth + 1);

        acc.add("item", "MultiTypedDeclarationElement", rendered);
    }
    acc.finish()
}

pub fn render_named_arguments(source: &str, node: &NamedArguments, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_named_argument(source, element, depth + 1);

        acc.add("item", "NamedArgument", rendered);
    }
    acc.finish()
}

pub fn render_override_paths(source: &str, node: &OverridePaths, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_identifier_path(source, element, depth + 1);

        acc.add("item", "IdentifierPath", rendered);
    }
    acc.finish()
}

pub fn render_parameters(source: &str, node: &Parameters, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_parameter(source, element, depth + 1);

        acc.add("item", "Parameter", rendered);
    }
    acc.finish()
}

pub fn render_positional_arguments(
    source: &str,
    node: &PositionalArguments,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_expression(source, element, depth + 1);

        acc.add("item", "Expression", rendered);
    }
    acc.finish()
}

pub fn render_receive_function_attributes(
    source: &str,
    node: &ReceiveFunctionAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_receive_function_attribute(source, element, depth + 1);

        acc.add("item", "ReceiveFunctionAttribute", rendered);
    }
    acc.finish()
}

pub fn render_source_unit_members(
    source: &str,
    node: &SourceUnitMembers,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_source_unit_member(source, element, depth + 1);

        acc.add("item", "SourceUnitMember", rendered);
    }
    acc.finish()
}

pub fn render_state_variable_attributes(
    source: &str,
    node: &StateVariableAttributes,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_state_variable_attribute(source, element, depth + 1);

        acc.add("item", "StateVariableAttribute", rendered);
    }
    acc.finish()
}

pub fn render_statements(source: &str, node: &Statements, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_statement(source, element, depth + 1);

        acc.add("item", "Statement", rendered);
    }
    acc.finish()
}

pub fn render_string_literals(source: &str, node: &StringLiterals, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "StringLiteral", rendered);
    }
    acc.finish()
}

pub fn render_struct_members(source: &str, node: &StructMembers, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_struct_member(source, element, depth + 1);

        acc.add("item", "StructMember", rendered);
    }
    acc.finish()
}

pub fn render_tuple_values(source: &str, node: &TupleValues, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_tuple_value(source, element, depth + 1);

        acc.add("item", "TupleValue", rendered);
    }
    acc.finish()
}

pub fn render_unicode_string_literals(
    source: &str,
    node: &UnicodeStringLiterals,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "UnicodeStringLiteral", rendered);
    }
    acc.finish()
}

pub fn render_using_deconstruction_symbols(
    source: &str,
    node: &UsingDeconstructionSymbols,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_using_deconstruction_symbol(source, element, depth + 1);

        acc.add("item", "UsingDeconstructionSymbol", rendered);
    }
    acc.finish()
}

pub fn render_version_pragma_components(
    source: &str,
    node: &VersionPragmaComponents,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "VersionPragmaComponent", rendered);
    }
    acc.finish()
}

pub fn render_version_pragma_expression_set(
    source: &str,
    node: &VersionPragmaExpressionSet,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_version_pragma_expression(source, element, depth + 1);

        acc.add("item", "VersionPragmaExpression", rendered);
    }
    acc.finish()
}

pub fn render_version_pragma_expression_sets(
    source: &str,
    node: &VersionPragmaExpressionSets,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_version_pragma_expression_set(source, element, depth + 1);

        acc.add("item", "VersionPragmaExpressionSet", rendered);
    }
    acc.finish()
}

pub fn render_yul_arguments(source: &str, node: &YulArguments, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_yul_expression(source, element, depth + 1);

        acc.add("item", "YulExpression", rendered);
    }
    acc.finish()
}

pub fn render_yul_flags(source: &str, node: &YulFlags, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "YulStringLiteral", rendered);
    }
    acc.finish()
}

pub fn render_yul_parameters(source: &str, node: &YulParameters, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "YulIdentifier", rendered);
    }
    acc.finish()
}

pub fn render_yul_path(source: &str, node: &YulPath, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "YulIdentifier", rendered);
    }
    acc.finish()
}

pub fn render_yul_paths(source: &str, node: &YulPaths, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_yul_path(source, element, depth + 1);

        acc.add("item", "YulPath", rendered);
    }
    acc.finish()
}

pub fn render_yul_statements(source: &str, node: &YulStatements, depth: usize) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_yul_statement(source, element, depth + 1);

        acc.add("item", "YulStatement", rendered);
    }
    acc.finish()
}

pub fn render_yul_switch_cases(
    source: &str,
    node: &YulSwitchCases,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_yul_switch_case(source, element, depth + 1);

        acc.add("item", "YulSwitchCase", rendered);
    }
    acc.finish()
}

pub fn render_yul_variable_names(
    source: &str,
    node: &YulVariableNames,
    depth: usize,
) -> RenderedOutput {
    if node.elements.is_empty() {
        return (None, vec![": []\n".to_string()]);
    }
    let mut acc = ChildrenAccumulator::new(source, depth + 1);
    for element in &node.elements {
        let rendered = render_terminal(source, &element.range);

        acc.add("item", "YulIdentifier", rendered);
    }
    acc.finish()
}
