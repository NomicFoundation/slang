// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

#[allow(clippy::wildcard_imports)]
use super::nodes::*;

pub trait Visitor<'a> {
    fn enter_abicoder_pragma(&mut self, _node: &AbicoderPragma<'a>) -> bool {
        true
    }
    fn leave_abicoder_pragma(&mut self, _node: &AbicoderPragma<'a>) {}

    fn enter_additive_expression(&mut self, _node: &AdditiveExpression<'a>) -> bool {
        true
    }
    fn leave_additive_expression(&mut self, _node: &AdditiveExpression<'a>) {}

    fn enter_address_type(&mut self, _node: &AddressType<'a>) -> bool {
        true
    }
    fn leave_address_type(&mut self, _node: &AddressType<'a>) {}

    fn enter_and_expression(&mut self, _node: &AndExpression<'a>) -> bool {
        true
    }
    fn leave_and_expression(&mut self, _node: &AndExpression<'a>) {}

    fn enter_array_expression(&mut self, _node: &ArrayExpression<'a>) -> bool {
        true
    }
    fn leave_array_expression(&mut self, _node: &ArrayExpression<'a>) {}

    fn enter_array_type_name(&mut self, _node: &ArrayTypeName<'a>) -> bool {
        true
    }
    fn leave_array_type_name(&mut self, _node: &ArrayTypeName<'a>) {}

    fn enter_assembly_statement(&mut self, _node: &AssemblyStatement<'a>) -> bool {
        true
    }
    fn leave_assembly_statement(&mut self, _node: &AssemblyStatement<'a>) {}

    fn enter_assignment_expression(&mut self, _node: &AssignmentExpression<'a>) -> bool {
        true
    }
    fn leave_assignment_expression(&mut self, _node: &AssignmentExpression<'a>) {}

    fn enter_bitwise_and_expression(&mut self, _node: &BitwiseAndExpression<'a>) -> bool {
        true
    }
    fn leave_bitwise_and_expression(&mut self, _node: &BitwiseAndExpression<'a>) {}

    fn enter_bitwise_or_expression(&mut self, _node: &BitwiseOrExpression<'a>) -> bool {
        true
    }
    fn leave_bitwise_or_expression(&mut self, _node: &BitwiseOrExpression<'a>) {}

    fn enter_bitwise_xor_expression(&mut self, _node: &BitwiseXorExpression<'a>) -> bool {
        true
    }
    fn leave_bitwise_xor_expression(&mut self, _node: &BitwiseXorExpression<'a>) {}

    fn enter_block(&mut self, _node: &Block<'a>) -> bool {
        true
    }
    fn leave_block(&mut self, _node: &Block<'a>) {}

    fn enter_break_statement(&mut self, _node: &BreakStatement<'a>) -> bool {
        true
    }
    fn leave_break_statement(&mut self, _node: &BreakStatement<'a>) {}

    fn enter_call_options_expression(&mut self, _node: &CallOptionsExpression<'a>) -> bool {
        true
    }
    fn leave_call_options_expression(&mut self, _node: &CallOptionsExpression<'a>) {}

    fn enter_catch_clause(&mut self, _node: &CatchClause<'a>) -> bool {
        true
    }
    fn leave_catch_clause(&mut self, _node: &CatchClause<'a>) {}

    fn enter_conditional_expression(&mut self, _node: &ConditionalExpression<'a>) -> bool {
        true
    }
    fn leave_conditional_expression(&mut self, _node: &ConditionalExpression<'a>) {}

    fn enter_constant_definition(&mut self, _node: &ConstantDefinition<'a>) -> bool {
        true
    }
    fn leave_constant_definition(&mut self, _node: &ConstantDefinition<'a>) {}

    fn enter_continue_statement(&mut self, _node: &ContinueStatement<'a>) -> bool {
        true
    }
    fn leave_continue_statement(&mut self, _node: &ContinueStatement<'a>) {}

    fn enter_contract_definition(&mut self, _node: &ContractDefinition<'a>) -> bool {
        true
    }
    fn leave_contract_definition(&mut self, _node: &ContractDefinition<'a>) {}

    fn enter_decimal_number_expression(&mut self, _node: &DecimalNumberExpression<'a>) -> bool {
        true
    }
    fn leave_decimal_number_expression(&mut self, _node: &DecimalNumberExpression<'a>) {}

    fn enter_do_while_statement(&mut self, _node: &DoWhileStatement<'a>) -> bool {
        true
    }
    fn leave_do_while_statement(&mut self, _node: &DoWhileStatement<'a>) {}

    fn enter_emit_statement(&mut self, _node: &EmitStatement<'a>) -> bool {
        true
    }
    fn leave_emit_statement(&mut self, _node: &EmitStatement<'a>) {}

    fn enter_enum_definition(&mut self, _node: &EnumDefinition<'a>) -> bool {
        true
    }
    fn leave_enum_definition(&mut self, _node: &EnumDefinition<'a>) {}

    fn enter_equality_expression(&mut self, _node: &EqualityExpression<'a>) -> bool {
        true
    }
    fn leave_equality_expression(&mut self, _node: &EqualityExpression<'a>) {}

    fn enter_error_definition(&mut self, _node: &ErrorDefinition<'a>) -> bool {
        true
    }
    fn leave_error_definition(&mut self, _node: &ErrorDefinition<'a>) {}

    fn enter_event_definition(&mut self, _node: &EventDefinition<'a>) -> bool {
        true
    }
    fn leave_event_definition(&mut self, _node: &EventDefinition<'a>) {}

    fn enter_experimental_pragma(&mut self, _node: &ExperimentalPragma<'a>) -> bool {
        true
    }
    fn leave_experimental_pragma(&mut self, _node: &ExperimentalPragma<'a>) {}

    fn enter_exponentiation_expression(&mut self, _node: &ExponentiationExpression<'a>) -> bool {
        true
    }
    fn leave_exponentiation_expression(&mut self, _node: &ExponentiationExpression<'a>) {}

    fn enter_expression_statement(&mut self, _node: &ExpressionStatement<'a>) -> bool {
        true
    }
    fn leave_expression_statement(&mut self, _node: &ExpressionStatement<'a>) {}

    fn enter_for_statement(&mut self, _node: &ForStatement<'a>) -> bool {
        true
    }
    fn leave_for_statement(&mut self, _node: &ForStatement<'a>) {}

    fn enter_function_attributes(&mut self, _node: &FunctionAttributes<'a>) -> bool {
        true
    }
    fn leave_function_attributes(&mut self, _node: &FunctionAttributes<'a>) {}

    fn enter_function_call_expression(&mut self, _node: &FunctionCallExpression<'a>) -> bool {
        true
    }
    fn leave_function_call_expression(&mut self, _node: &FunctionCallExpression<'a>) {}

    fn enter_function_definition(&mut self, _node: &FunctionDefinition<'a>) -> bool {
        true
    }
    fn leave_function_definition(&mut self, _node: &FunctionDefinition<'a>) {}

    fn enter_function_type(&mut self, _node: &FunctionType<'a>) -> bool {
        true
    }
    fn leave_function_type(&mut self, _node: &FunctionType<'a>) {}

    fn enter_function_type_attributes(&mut self, _node: &FunctionTypeAttributes<'a>) -> bool {
        true
    }
    fn leave_function_type_attributes(&mut self, _node: &FunctionTypeAttributes<'a>) {}

    fn enter_hex_number_expression(&mut self, _node: &HexNumberExpression<'a>) -> bool {
        true
    }
    fn leave_hex_number_expression(&mut self, _node: &HexNumberExpression<'a>) {}

    fn enter_if_statement(&mut self, _node: &IfStatement<'a>) -> bool {
        true
    }
    fn leave_if_statement(&mut self, _node: &IfStatement<'a>) {}

    fn enter_import_deconstruction(&mut self, _node: &ImportDeconstruction<'a>) -> bool {
        true
    }
    fn leave_import_deconstruction(&mut self, _node: &ImportDeconstruction<'a>) {}

    fn enter_import_deconstruction_symbol(
        &mut self,
        _node: &ImportDeconstructionSymbol<'a>,
    ) -> bool {
        true
    }
    fn leave_import_deconstruction_symbol(&mut self, _node: &ImportDeconstructionSymbol<'a>) {}

    fn enter_index_access_expression(&mut self, _node: &IndexAccessExpression<'a>) -> bool {
        true
    }
    fn leave_index_access_expression(&mut self, _node: &IndexAccessExpression<'a>) {}

    fn enter_inequality_expression(&mut self, _node: &InequalityExpression<'a>) -> bool {
        true
    }
    fn leave_inequality_expression(&mut self, _node: &InequalityExpression<'a>) {}

    fn enter_inheritance_type(&mut self, _node: &InheritanceType<'a>) -> bool {
        true
    }
    fn leave_inheritance_type(&mut self, _node: &InheritanceType<'a>) {}

    fn enter_interface_definition(&mut self, _node: &InterfaceDefinition<'a>) -> bool {
        true
    }
    fn leave_interface_definition(&mut self, _node: &InterfaceDefinition<'a>) {}

    fn enter_library_definition(&mut self, _node: &LibraryDefinition<'a>) -> bool {
        true
    }
    fn leave_library_definition(&mut self, _node: &LibraryDefinition<'a>) {}

    fn enter_mapping_type(&mut self, _node: &MappingType<'a>) -> bool {
        true
    }
    fn leave_mapping_type(&mut self, _node: &MappingType<'a>) {}

    fn enter_member_access_expression(&mut self, _node: &MemberAccessExpression<'a>) -> bool {
        true
    }
    fn leave_member_access_expression(&mut self, _node: &MemberAccessExpression<'a>) {}

    fn enter_modifier_attributes(&mut self, _node: &ModifierAttributes<'a>) -> bool {
        true
    }
    fn leave_modifier_attributes(&mut self, _node: &ModifierAttributes<'a>) {}

    fn enter_modifier_definition(&mut self, _node: &ModifierDefinition<'a>) -> bool {
        true
    }
    fn leave_modifier_definition(&mut self, _node: &ModifierDefinition<'a>) {}

    fn enter_modifier_invocation(&mut self, _node: &ModifierInvocation<'a>) -> bool {
        true
    }
    fn leave_modifier_invocation(&mut self, _node: &ModifierInvocation<'a>) {}

    fn enter_multi_typed_declaration(&mut self, _node: &MultiTypedDeclaration<'a>) -> bool {
        true
    }
    fn leave_multi_typed_declaration(&mut self, _node: &MultiTypedDeclaration<'a>) {}

    fn enter_multi_typed_declaration_element(
        &mut self,
        _node: &MultiTypedDeclarationElement<'a>,
    ) -> bool {
        true
    }
    fn leave_multi_typed_declaration_element(&mut self, _node: &MultiTypedDeclarationElement<'a>) {}

    fn enter_multiplicative_expression(&mut self, _node: &MultiplicativeExpression<'a>) -> bool {
        true
    }
    fn leave_multiplicative_expression(&mut self, _node: &MultiplicativeExpression<'a>) {}

    fn enter_named_argument(&mut self, _node: &NamedArgument<'a>) -> bool {
        true
    }
    fn leave_named_argument(&mut self, _node: &NamedArgument<'a>) {}

    fn enter_new_expression(&mut self, _node: &NewExpression<'a>) -> bool {
        true
    }
    fn leave_new_expression(&mut self, _node: &NewExpression<'a>) {}

    fn enter_or_expression(&mut self, _node: &OrExpression<'a>) -> bool {
        true
    }
    fn leave_or_expression(&mut self, _node: &OrExpression<'a>) {}

    fn enter_parameter(&mut self, _node: &Parameter<'a>) -> bool {
        true
    }
    fn leave_parameter(&mut self, _node: &Parameter<'a>) {}

    fn enter_path_import(&mut self, _node: &PathImport<'a>) -> bool {
        true
    }
    fn leave_path_import(&mut self, _node: &PathImport<'a>) {}

    fn enter_postfix_expression(&mut self, _node: &PostfixExpression<'a>) -> bool {
        true
    }
    fn leave_postfix_expression(&mut self, _node: &PostfixExpression<'a>) {}

    fn enter_pragma_directive(&mut self, _node: &PragmaDirective<'a>) -> bool {
        true
    }
    fn leave_pragma_directive(&mut self, _node: &PragmaDirective<'a>) {}

    fn enter_prefix_expression(&mut self, _node: &PrefixExpression<'a>) -> bool {
        true
    }
    fn leave_prefix_expression(&mut self, _node: &PrefixExpression<'a>) {}

    fn enter_return_statement(&mut self, _node: &ReturnStatement<'a>) -> bool {
        true
    }
    fn leave_return_statement(&mut self, _node: &ReturnStatement<'a>) {}

    fn enter_revert_statement(&mut self, _node: &RevertStatement<'a>) -> bool {
        true
    }
    fn leave_revert_statement(&mut self, _node: &RevertStatement<'a>) {}

    fn enter_shift_expression(&mut self, _node: &ShiftExpression<'a>) -> bool {
        true
    }
    fn leave_shift_expression(&mut self, _node: &ShiftExpression<'a>) {}

    fn enter_single_typed_declaration(&mut self, _node: &SingleTypedDeclaration<'a>) -> bool {
        true
    }
    fn leave_single_typed_declaration(&mut self, _node: &SingleTypedDeclaration<'a>) {}

    fn enter_source_unit(&mut self, _node: &SourceUnit<'a>) -> bool {
        true
    }
    fn leave_source_unit(&mut self, _node: &SourceUnit<'a>) {}

    fn enter_state_variable_attributes(&mut self, _node: &StateVariableAttributes<'a>) -> bool {
        true
    }
    fn leave_state_variable_attributes(&mut self, _node: &StateVariableAttributes<'a>) {}

    fn enter_state_variable_definition(&mut self, _node: &StateVariableDefinition<'a>) -> bool {
        true
    }
    fn leave_state_variable_definition(&mut self, _node: &StateVariableDefinition<'a>) {}

    fn enter_struct_definition(&mut self, _node: &StructDefinition<'a>) -> bool {
        true
    }
    fn leave_struct_definition(&mut self, _node: &StructDefinition<'a>) {}

    fn enter_struct_member(&mut self, _node: &StructMember<'a>) -> bool {
        true
    }
    fn leave_struct_member(&mut self, _node: &StructMember<'a>) {}

    fn enter_try_statement(&mut self, _node: &TryStatement<'a>) -> bool {
        true
    }
    fn leave_try_statement(&mut self, _node: &TryStatement<'a>) {}

    fn enter_tuple_expression(&mut self, _node: &TupleExpression<'a>) -> bool {
        true
    }
    fn leave_tuple_expression(&mut self, _node: &TupleExpression<'a>) {}

    fn enter_tuple_value(&mut self, _node: &TupleValue<'a>) -> bool {
        true
    }
    fn leave_tuple_value(&mut self, _node: &TupleValue<'a>) {}

    fn enter_type_expression(&mut self, _node: &TypeExpression<'a>) -> bool {
        true
    }
    fn leave_type_expression(&mut self, _node: &TypeExpression<'a>) {}

    fn enter_unchecked_block(&mut self, _node: &UncheckedBlock<'a>) -> bool {
        true
    }
    fn leave_unchecked_block(&mut self, _node: &UncheckedBlock<'a>) {}

    fn enter_user_defined_value_type_definition(
        &mut self,
        _node: &UserDefinedValueTypeDefinition<'a>,
    ) -> bool {
        true
    }
    fn leave_user_defined_value_type_definition(
        &mut self,
        _node: &UserDefinedValueTypeDefinition<'a>,
    ) {
    }

    fn enter_using_deconstruction(&mut self, _node: &UsingDeconstruction<'a>) -> bool {
        true
    }
    fn leave_using_deconstruction(&mut self, _node: &UsingDeconstruction<'a>) {}

    fn enter_using_deconstruction_symbol(&mut self, _node: &UsingDeconstructionSymbol<'a>) -> bool {
        true
    }
    fn leave_using_deconstruction_symbol(&mut self, _node: &UsingDeconstructionSymbol<'a>) {}

    fn enter_using_directive(&mut self, _node: &UsingDirective<'a>) -> bool {
        true
    }
    fn leave_using_directive(&mut self, _node: &UsingDirective<'a>) {}

    fn enter_variable_declaration(&mut self, _node: &VariableDeclaration<'a>) -> bool {
        true
    }
    fn leave_variable_declaration(&mut self, _node: &VariableDeclaration<'a>) {}

    fn enter_variable_declaration_statement(
        &mut self,
        _node: &VariableDeclarationStatement<'a>,
    ) -> bool {
        true
    }
    fn leave_variable_declaration_statement(&mut self, _node: &VariableDeclarationStatement<'a>) {}

    fn enter_version_pragma(&mut self, _node: &VersionPragma<'a>) -> bool {
        true
    }
    fn leave_version_pragma(&mut self, _node: &VersionPragma<'a>) {}

    fn enter_version_pragma_comparator(&mut self, _node: &VersionPragmaComparator<'a>) -> bool {
        true
    }
    fn leave_version_pragma_comparator(&mut self, _node: &VersionPragmaComparator<'a>) {}

    fn enter_while_statement(&mut self, _node: &WhileStatement<'a>) -> bool {
        true
    }
    fn leave_while_statement(&mut self, _node: &WhileStatement<'a>) {}

    fn enter_yul_block(&mut self, _node: &YulBlock<'a>) -> bool {
        true
    }
    fn leave_yul_block(&mut self, _node: &YulBlock<'a>) {}

    fn enter_yul_break_statement(&mut self, _node: &YulBreakStatement<'a>) -> bool {
        true
    }
    fn leave_yul_break_statement(&mut self, _node: &YulBreakStatement<'a>) {}

    fn enter_yul_continue_statement(&mut self, _node: &YulContinueStatement<'a>) -> bool {
        true
    }
    fn leave_yul_continue_statement(&mut self, _node: &YulContinueStatement<'a>) {}

    fn enter_yul_default_case(&mut self, _node: &YulDefaultCase<'a>) -> bool {
        true
    }
    fn leave_yul_default_case(&mut self, _node: &YulDefaultCase<'a>) {}

    fn enter_yul_for_statement(&mut self, _node: &YulForStatement<'a>) -> bool {
        true
    }
    fn leave_yul_for_statement(&mut self, _node: &YulForStatement<'a>) {}

    fn enter_yul_function_call_expression(
        &mut self,
        _node: &YulFunctionCallExpression<'a>,
    ) -> bool {
        true
    }
    fn leave_yul_function_call_expression(&mut self, _node: &YulFunctionCallExpression<'a>) {}

    fn enter_yul_function_definition(&mut self, _node: &YulFunctionDefinition<'a>) -> bool {
        true
    }
    fn leave_yul_function_definition(&mut self, _node: &YulFunctionDefinition<'a>) {}

    fn enter_yul_if_statement(&mut self, _node: &YulIfStatement<'a>) -> bool {
        true
    }
    fn leave_yul_if_statement(&mut self, _node: &YulIfStatement<'a>) {}

    fn enter_yul_leave_statement(&mut self, _node: &YulLeaveStatement<'a>) -> bool {
        true
    }
    fn leave_yul_leave_statement(&mut self, _node: &YulLeaveStatement<'a>) {}

    fn enter_yul_switch_statement(&mut self, _node: &YulSwitchStatement<'a>) -> bool {
        true
    }
    fn leave_yul_switch_statement(&mut self, _node: &YulSwitchStatement<'a>) {}

    fn enter_yul_value_case(&mut self, _node: &YulValueCase<'a>) -> bool {
        true
    }
    fn leave_yul_value_case(&mut self, _node: &YulValueCase<'a>) {}

    fn enter_yul_variable_assignment_statement(
        &mut self,
        _node: &YulVariableAssignmentStatement<'a>,
    ) -> bool {
        true
    }
    fn leave_yul_variable_assignment_statement(
        &mut self,
        _node: &YulVariableAssignmentStatement<'a>,
    ) {
    }

    fn enter_yul_variable_declaration_statement(
        &mut self,
        _node: &YulVariableDeclarationStatement<'a>,
    ) -> bool {
        true
    }
    fn leave_yul_variable_declaration_statement(
        &mut self,
        _node: &YulVariableDeclarationStatement<'a>,
    ) {
    }

    fn enter_yul_variable_declaration_value(
        &mut self,
        _node: &YulVariableDeclarationValue<'a>,
    ) -> bool {
        true
    }
    fn leave_yul_variable_declaration_value(&mut self, _node: &YulVariableDeclarationValue<'a>) {}

    fn enter_abicoder_version(&mut self, _node: &AbicoderVersion) -> bool {
        true
    }
    fn leave_abicoder_version(&mut self, _node: &AbicoderVersion) {}

    fn enter_additive_expression_operator(
        &mut self,
        _node: &AdditiveExpressionOperator<'a>,
    ) -> bool {
        true
    }
    fn leave_additive_expression_operator(&mut self, _node: &AdditiveExpressionOperator<'a>) {}

    fn enter_arguments_declaration(&mut self, _node: &ArgumentsDeclaration<'a>) -> bool {
        true
    }
    fn leave_arguments_declaration(&mut self, _node: &ArgumentsDeclaration<'a>) {}

    fn enter_assignment_expression_operator(
        &mut self,
        _node: &AssignmentExpressionOperator<'a>,
    ) -> bool {
        true
    }
    fn leave_assignment_expression_operator(&mut self, _node: &AssignmentExpressionOperator<'a>) {}

    fn enter_catch_clause_kind(&mut self, _node: &CatchClauseKind) -> bool {
        true
    }
    fn leave_catch_clause_kind(&mut self, _node: &CatchClauseKind) {}

    fn enter_contract_member(&mut self, _node: &ContractMember<'a>) -> bool {
        true
    }
    fn leave_contract_member(&mut self, _node: &ContractMember<'a>) {}

    fn enter_elementary_type(&mut self, _node: &ElementaryType<'a>) -> bool {
        true
    }
    fn leave_elementary_type(&mut self, _node: &ElementaryType<'a>) {}

    fn enter_equality_expression_operator(
        &mut self,
        _node: &EqualityExpressionOperator<'a>,
    ) -> bool {
        true
    }
    fn leave_equality_expression_operator(&mut self, _node: &EqualityExpressionOperator<'a>) {}

    fn enter_experimental_feature(&mut self, _node: &ExperimentalFeature) -> bool {
        true
    }
    fn leave_experimental_feature(&mut self, _node: &ExperimentalFeature) {}

    fn enter_expression(&mut self, _node: &Expression<'a>) -> bool {
        true
    }
    fn leave_expression(&mut self, _node: &Expression<'a>) {}

    fn enter_for_statement_condition(&mut self, _node: &ForStatementCondition<'a>) -> bool {
        true
    }
    fn leave_for_statement_condition(&mut self, _node: &ForStatementCondition<'a>) {}

    fn enter_for_statement_initialization(
        &mut self,
        _node: &ForStatementInitialization<'a>,
    ) -> bool {
        true
    }
    fn leave_for_statement_initialization(&mut self, _node: &ForStatementInitialization<'a>) {}

    fn enter_function_kind(&mut self, _node: &FunctionKind) -> bool {
        true
    }
    fn leave_function_kind(&mut self, _node: &FunctionKind) {}

    fn enter_function_mutability(&mut self, _node: &FunctionMutability) -> bool {
        true
    }
    fn leave_function_mutability(&mut self, _node: &FunctionMutability) {}

    fn enter_function_visibility(&mut self, _node: &FunctionVisibility) -> bool {
        true
    }
    fn leave_function_visibility(&mut self, _node: &FunctionVisibility) {}

    fn enter_import_clause(&mut self, _node: &ImportClause<'a>) -> bool {
        true
    }
    fn leave_import_clause(&mut self, _node: &ImportClause<'a>) {}

    fn enter_inequality_expression_operator(
        &mut self,
        _node: &InequalityExpressionOperator<'a>,
    ) -> bool {
        true
    }
    fn leave_inequality_expression_operator(&mut self, _node: &InequalityExpressionOperator<'a>) {}

    fn enter_multiplicative_expression_operator(
        &mut self,
        _node: &MultiplicativeExpressionOperator<'a>,
    ) -> bool {
        true
    }
    fn leave_multiplicative_expression_operator(
        &mut self,
        _node: &MultiplicativeExpressionOperator<'a>,
    ) {
    }

    fn enter_number_unit(&mut self, _node: &NumberUnit<'a>) -> bool {
        true
    }
    fn leave_number_unit(&mut self, _node: &NumberUnit<'a>) {}

    fn enter_postfix_expression_operator(&mut self, _node: &PostfixExpressionOperator<'a>) -> bool {
        true
    }
    fn leave_postfix_expression_operator(&mut self, _node: &PostfixExpressionOperator<'a>) {}

    fn enter_pragma(&mut self, _node: &Pragma<'a>) -> bool {
        true
    }
    fn leave_pragma(&mut self, _node: &Pragma<'a>) {}

    fn enter_prefix_expression_operator(&mut self, _node: &PrefixExpressionOperator<'a>) -> bool {
        true
    }
    fn leave_prefix_expression_operator(&mut self, _node: &PrefixExpressionOperator<'a>) {}

    fn enter_shift_expression_operator(&mut self, _node: &ShiftExpressionOperator<'a>) -> bool {
        true
    }
    fn leave_shift_expression_operator(&mut self, _node: &ShiftExpressionOperator<'a>) {}

    fn enter_source_unit_member(&mut self, _node: &SourceUnitMember<'a>) -> bool {
        true
    }
    fn leave_source_unit_member(&mut self, _node: &SourceUnitMember<'a>) {}

    fn enter_state_variable_mutability(&mut self, _node: &StateVariableMutability) -> bool {
        true
    }
    fn leave_state_variable_mutability(&mut self, _node: &StateVariableMutability) {}

    fn enter_state_variable_visibility(&mut self, _node: &StateVariableVisibility) -> bool {
        true
    }
    fn leave_state_variable_visibility(&mut self, _node: &StateVariableVisibility) {}

    fn enter_statement(&mut self, _node: &Statement<'a>) -> bool {
        true
    }
    fn leave_statement(&mut self, _node: &Statement<'a>) {}

    fn enter_storage_location(&mut self, _node: &StorageLocation<'a>) -> bool {
        true
    }
    fn leave_storage_location(&mut self, _node: &StorageLocation<'a>) {}

    fn enter_string_expression(&mut self, _node: &StringExpression<'a>) -> bool {
        true
    }
    fn leave_string_expression(&mut self, _node: &StringExpression<'a>) {}

    fn enter_type_name(&mut self, _node: &TypeName<'a>) -> bool {
        true
    }
    fn leave_type_name(&mut self, _node: &TypeName<'a>) {}

    fn enter_using_clause(&mut self, _node: &UsingClause<'a>) -> bool {
        true
    }
    fn leave_using_clause(&mut self, _node: &UsingClause<'a>) {}

    fn enter_using_operator(&mut self, _node: &UsingOperator<'a>) -> bool {
        true
    }
    fn leave_using_operator(&mut self, _node: &UsingOperator<'a>) {}

    fn enter_using_target(&mut self, _node: &UsingTarget<'a>) -> bool {
        true
    }
    fn leave_using_target(&mut self, _node: &UsingTarget<'a>) {}

    fn enter_variable_declaration_target(&mut self, _node: &VariableDeclarationTarget<'a>) -> bool {
        true
    }
    fn leave_variable_declaration_target(&mut self, _node: &VariableDeclarationTarget<'a>) {}

    fn enter_version_pragma_component(&mut self, _node: &VersionPragmaComponent) -> bool {
        true
    }
    fn leave_version_pragma_component(&mut self, _node: &VersionPragmaComponent) {}

    fn enter_version_pragma_operator(&mut self, _node: &VersionPragmaOperator) -> bool {
        true
    }
    fn leave_version_pragma_operator(&mut self, _node: &VersionPragmaOperator) {}

    fn enter_yul_expression(&mut self, _node: &YulExpression<'a>) -> bool {
        true
    }
    fn leave_yul_expression(&mut self, _node: &YulExpression<'a>) {}

    fn enter_yul_literal(&mut self, _node: &YulLiteral<'a>) -> bool {
        true
    }
    fn leave_yul_literal(&mut self, _node: &YulLiteral<'a>) {}

    fn enter_yul_statement(&mut self, _node: &YulStatement<'a>) -> bool {
        true
    }
    fn leave_yul_statement(&mut self, _node: &YulStatement<'a>) {}

    fn enter_array_values(&mut self, _items: &ArrayValues<'a>) -> bool {
        true
    }
    fn leave_array_values(&mut self, _items: &ArrayValues<'a>) {}

    fn enter_call_options(&mut self, _items: &CallOptions<'a>) -> bool {
        true
    }
    fn leave_call_options(&mut self, _items: &CallOptions<'a>) {}

    fn enter_catch_clauses(&mut self, _items: &CatchClauses<'a>) -> bool {
        true
    }
    fn leave_catch_clauses(&mut self, _items: &CatchClauses<'a>) {}

    fn enter_contract_members(&mut self, _items: &ContractMembers<'a>) -> bool {
        true
    }
    fn leave_contract_members(&mut self, _items: &ContractMembers<'a>) {}

    fn enter_enum_members(&mut self, _items: &EnumMembers<'a>) -> bool {
        true
    }
    fn leave_enum_members(&mut self, _items: &EnumMembers<'a>) {}

    fn enter_hex_string_literals(&mut self, _items: &HexStringLiterals<'a>) -> bool {
        true
    }
    fn leave_hex_string_literals(&mut self, _items: &HexStringLiterals<'a>) {}

    fn enter_identifier_path(&mut self, _items: &IdentifierPath<'a>) -> bool {
        true
    }
    fn leave_identifier_path(&mut self, _items: &IdentifierPath<'a>) {}

    fn enter_import_deconstruction_symbols(
        &mut self,
        _items: &ImportDeconstructionSymbols<'a>,
    ) -> bool {
        true
    }
    fn leave_import_deconstruction_symbols(&mut self, _items: &ImportDeconstructionSymbols<'a>) {}

    fn enter_inheritance_types(&mut self, _items: &InheritanceTypes<'a>) -> bool {
        true
    }
    fn leave_inheritance_types(&mut self, _items: &InheritanceTypes<'a>) {}

    fn enter_interface_members(&mut self, _items: &InterfaceMembers<'a>) -> bool {
        true
    }
    fn leave_interface_members(&mut self, _items: &InterfaceMembers<'a>) {}

    fn enter_library_members(&mut self, _items: &LibraryMembers<'a>) -> bool {
        true
    }
    fn leave_library_members(&mut self, _items: &LibraryMembers<'a>) {}

    fn enter_modifier_invocations(&mut self, _items: &ModifierInvocations<'a>) -> bool {
        true
    }
    fn leave_modifier_invocations(&mut self, _items: &ModifierInvocations<'a>) {}

    fn enter_multi_typed_declaration_elements(
        &mut self,
        _items: &MultiTypedDeclarationElements<'a>,
    ) -> bool {
        true
    }
    fn leave_multi_typed_declaration_elements(
        &mut self,
        _items: &MultiTypedDeclarationElements<'a>,
    ) {
    }

    fn enter_named_arguments(&mut self, _items: &NamedArguments<'a>) -> bool {
        true
    }
    fn leave_named_arguments(&mut self, _items: &NamedArguments<'a>) {}

    fn enter_override_paths(&mut self, _items: &OverridePaths<'a>) -> bool {
        true
    }
    fn leave_override_paths(&mut self, _items: &OverridePaths<'a>) {}

    fn enter_parameters(&mut self, _items: &Parameters<'a>) -> bool {
        true
    }
    fn leave_parameters(&mut self, _items: &Parameters<'a>) {}

    fn enter_positional_arguments(&mut self, _items: &PositionalArguments<'a>) -> bool {
        true
    }
    fn leave_positional_arguments(&mut self, _items: &PositionalArguments<'a>) {}

    fn enter_source_unit_members(&mut self, _items: &SourceUnitMembers<'a>) -> bool {
        true
    }
    fn leave_source_unit_members(&mut self, _items: &SourceUnitMembers<'a>) {}

    fn enter_statements(&mut self, _items: &Statements<'a>) -> bool {
        true
    }
    fn leave_statements(&mut self, _items: &Statements<'a>) {}

    fn enter_string_literals(&mut self, _items: &StringLiterals<'a>) -> bool {
        true
    }
    fn leave_string_literals(&mut self, _items: &StringLiterals<'a>) {}

    fn enter_struct_members(&mut self, _items: &StructMembers<'a>) -> bool {
        true
    }
    fn leave_struct_members(&mut self, _items: &StructMembers<'a>) {}

    fn enter_tuple_values(&mut self, _items: &TupleValues<'a>) -> bool {
        true
    }
    fn leave_tuple_values(&mut self, _items: &TupleValues<'a>) {}

    fn enter_unicode_string_literals(&mut self, _items: &UnicodeStringLiterals<'a>) -> bool {
        true
    }
    fn leave_unicode_string_literals(&mut self, _items: &UnicodeStringLiterals<'a>) {}

    fn enter_using_deconstruction_symbols(
        &mut self,
        _items: &UsingDeconstructionSymbols<'a>,
    ) -> bool {
        true
    }
    fn leave_using_deconstruction_symbols(&mut self, _items: &UsingDeconstructionSymbols<'a>) {}

    fn enter_version_pragma_expression_set(
        &mut self,
        _items: &VersionPragmaExpressionSet<'a>,
    ) -> bool {
        true
    }
    fn leave_version_pragma_expression_set(&mut self, _items: &VersionPragmaExpressionSet<'a>) {}

    fn enter_version_pragma_expression_sets(
        &mut self,
        _items: &VersionPragmaExpressionSets<'a>,
    ) -> bool {
        true
    }
    fn leave_version_pragma_expression_sets(&mut self, _items: &VersionPragmaExpressionSets<'a>) {}

    fn enter_version_pragma_specifier(&mut self, _items: &VersionPragmaSpecifier<'a>) -> bool {
        true
    }
    fn leave_version_pragma_specifier(&mut self, _items: &VersionPragmaSpecifier<'a>) {}

    fn enter_yul_arguments(&mut self, _items: &YulArguments<'a>) -> bool {
        true
    }
    fn leave_yul_arguments(&mut self, _items: &YulArguments<'a>) {}

    fn enter_yul_parameters(&mut self, _items: &YulParameters<'a>) -> bool {
        true
    }
    fn leave_yul_parameters(&mut self, _items: &YulParameters<'a>) {}

    fn enter_yul_path(&mut self, _items: &YulPath<'a>) -> bool {
        true
    }
    fn leave_yul_path(&mut self, _items: &YulPath<'a>) {}

    fn enter_yul_paths(&mut self, _items: &YulPaths<'a>) -> bool {
        true
    }
    fn leave_yul_paths(&mut self, _items: &YulPaths<'a>) {}

    fn enter_yul_statements(&mut self, _items: &YulStatements<'a>) -> bool {
        true
    }
    fn leave_yul_statements(&mut self, _items: &YulStatements<'a>) {}

    fn enter_yul_value_cases(&mut self, _items: &YulValueCases<'a>) -> bool {
        true
    }
    fn leave_yul_value_cases(&mut self, _items: &YulValueCases<'a>) {}

    fn enter_yul_variable_names(&mut self, _items: &YulVariableNames<'a>) -> bool {
        true
    }
    fn leave_yul_variable_names(&mut self, _items: &YulVariableNames<'a>) {}

    fn visit_bytes_keyword(&mut self, _node: &BytesKeyword<'a>) {}

    fn visit_decimal_literal(&mut self, _node: &DecimalLiteral<'a>) {}

    fn visit_fixed_keyword(&mut self, _node: &FixedKeyword<'a>) {}

    fn visit_hex_literal(&mut self, _node: &HexLiteral<'a>) {}

    fn visit_hex_string_literal(&mut self, _node: &HexStringLiteral<'a>) {}

    fn visit_identifier(&mut self, _node: &Identifier<'a>) {}

    fn visit_int_keyword(&mut self, _node: &IntKeyword<'a>) {}

    fn visit_string_literal(&mut self, _node: &StringLiteral<'a>) {}

    fn visit_ufixed_keyword(&mut self, _node: &UfixedKeyword<'a>) {}

    fn visit_uint_keyword(&mut self, _node: &UintKeyword<'a>) {}

    fn visit_unicode_string_literal(&mut self, _node: &UnicodeStringLiteral<'a>) {}
}

/// Implements the `enter_*` and `leave_*` methods of [`Visitor`] for every sequence and collection
/// node by forwarding the node to the caller's `$enter` and, if given, `$leave` methods. Choices keep
/// their defaults: each one spans its variant.
#[macro_export]
macro_rules! impl_nonterminal_visitor_hooks {
    (enter = $enter:ident $(, leave = $leave:ident)?) => {
        fn enter_abicoder_pragma(&mut self, node: &$crate::ast::AbicoderPragmaStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_abicoder_pragma(&mut self, node: &$crate::ast::AbicoderPragmaStruct<'a>) { self.$leave(node); })?

        fn enter_additive_expression(&mut self, node: &$crate::ast::AdditiveExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_additive_expression(&mut self, node: &$crate::ast::AdditiveExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_address_type(&mut self, node: &$crate::ast::AddressTypeStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_address_type(&mut self, node: &$crate::ast::AddressTypeStruct<'a>) { self.$leave(node); })?

        fn enter_and_expression(&mut self, node: &$crate::ast::AndExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_and_expression(&mut self, node: &$crate::ast::AndExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_array_expression(&mut self, node: &$crate::ast::ArrayExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_array_expression(&mut self, node: &$crate::ast::ArrayExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_array_type_name(&mut self, node: &$crate::ast::ArrayTypeNameStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_array_type_name(&mut self, node: &$crate::ast::ArrayTypeNameStruct<'a>) { self.$leave(node); })?

        fn enter_assembly_statement(&mut self, node: &$crate::ast::AssemblyStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_assembly_statement(&mut self, node: &$crate::ast::AssemblyStatementStruct<'a>) { self.$leave(node); })?

        fn enter_assignment_expression(&mut self, node: &$crate::ast::AssignmentExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_assignment_expression(&mut self, node: &$crate::ast::AssignmentExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_bitwise_and_expression(&mut self, node: &$crate::ast::BitwiseAndExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_bitwise_and_expression(&mut self, node: &$crate::ast::BitwiseAndExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_bitwise_or_expression(&mut self, node: &$crate::ast::BitwiseOrExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_bitwise_or_expression(&mut self, node: &$crate::ast::BitwiseOrExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_bitwise_xor_expression(&mut self, node: &$crate::ast::BitwiseXorExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_bitwise_xor_expression(&mut self, node: &$crate::ast::BitwiseXorExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_block(&mut self, node: &$crate::ast::BlockStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_block(&mut self, node: &$crate::ast::BlockStruct<'a>) { self.$leave(node); })?

        fn enter_break_statement(&mut self, node: &$crate::ast::BreakStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_break_statement(&mut self, node: &$crate::ast::BreakStatementStruct<'a>) { self.$leave(node); })?

        fn enter_call_options_expression(&mut self, node: &$crate::ast::CallOptionsExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_call_options_expression(&mut self, node: &$crate::ast::CallOptionsExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_catch_clause(&mut self, node: &$crate::ast::CatchClauseStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_catch_clause(&mut self, node: &$crate::ast::CatchClauseStruct<'a>) { self.$leave(node); })?

        fn enter_conditional_expression(&mut self, node: &$crate::ast::ConditionalExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_conditional_expression(&mut self, node: &$crate::ast::ConditionalExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_constant_definition(&mut self, node: &$crate::ast::ConstantDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_constant_definition(&mut self, node: &$crate::ast::ConstantDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_continue_statement(&mut self, node: &$crate::ast::ContinueStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_continue_statement(&mut self, node: &$crate::ast::ContinueStatementStruct<'a>) { self.$leave(node); })?

        fn enter_contract_definition(&mut self, node: &$crate::ast::ContractDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_contract_definition(&mut self, node: &$crate::ast::ContractDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_decimal_number_expression(&mut self, node: &$crate::ast::DecimalNumberExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_decimal_number_expression(&mut self, node: &$crate::ast::DecimalNumberExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_do_while_statement(&mut self, node: &$crate::ast::DoWhileStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_do_while_statement(&mut self, node: &$crate::ast::DoWhileStatementStruct<'a>) { self.$leave(node); })?

        fn enter_emit_statement(&mut self, node: &$crate::ast::EmitStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_emit_statement(&mut self, node: &$crate::ast::EmitStatementStruct<'a>) { self.$leave(node); })?

        fn enter_enum_definition(&mut self, node: &$crate::ast::EnumDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_enum_definition(&mut self, node: &$crate::ast::EnumDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_equality_expression(&mut self, node: &$crate::ast::EqualityExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_equality_expression(&mut self, node: &$crate::ast::EqualityExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_error_definition(&mut self, node: &$crate::ast::ErrorDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_error_definition(&mut self, node: &$crate::ast::ErrorDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_event_definition(&mut self, node: &$crate::ast::EventDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_event_definition(&mut self, node: &$crate::ast::EventDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_experimental_pragma(&mut self, node: &$crate::ast::ExperimentalPragmaStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_experimental_pragma(&mut self, node: &$crate::ast::ExperimentalPragmaStruct<'a>) { self.$leave(node); })?

        fn enter_exponentiation_expression(&mut self, node: &$crate::ast::ExponentiationExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_exponentiation_expression(&mut self, node: &$crate::ast::ExponentiationExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_expression_statement(&mut self, node: &$crate::ast::ExpressionStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_expression_statement(&mut self, node: &$crate::ast::ExpressionStatementStruct<'a>) { self.$leave(node); })?

        fn enter_for_statement(&mut self, node: &$crate::ast::ForStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_for_statement(&mut self, node: &$crate::ast::ForStatementStruct<'a>) { self.$leave(node); })?

        fn enter_function_attributes(&mut self, node: &$crate::ast::FunctionAttributesStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_function_attributes(&mut self, node: &$crate::ast::FunctionAttributesStruct<'a>) { self.$leave(node); })?

        fn enter_function_call_expression(&mut self, node: &$crate::ast::FunctionCallExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_function_call_expression(&mut self, node: &$crate::ast::FunctionCallExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_function_definition(&mut self, node: &$crate::ast::FunctionDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_function_definition(&mut self, node: &$crate::ast::FunctionDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_function_type(&mut self, node: &$crate::ast::FunctionTypeStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_function_type(&mut self, node: &$crate::ast::FunctionTypeStruct<'a>) { self.$leave(node); })?

        fn enter_function_type_attributes(&mut self, node: &$crate::ast::FunctionTypeAttributesStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_function_type_attributes(&mut self, node: &$crate::ast::FunctionTypeAttributesStruct<'a>) { self.$leave(node); })?

        fn enter_hex_number_expression(&mut self, node: &$crate::ast::HexNumberExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_hex_number_expression(&mut self, node: &$crate::ast::HexNumberExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_if_statement(&mut self, node: &$crate::ast::IfStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_if_statement(&mut self, node: &$crate::ast::IfStatementStruct<'a>) { self.$leave(node); })?

        fn enter_import_deconstruction(&mut self, node: &$crate::ast::ImportDeconstructionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_import_deconstruction(&mut self, node: &$crate::ast::ImportDeconstructionStruct<'a>) { self.$leave(node); })?

        fn enter_import_deconstruction_symbol(&mut self, node: &$crate::ast::ImportDeconstructionSymbolStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_import_deconstruction_symbol(&mut self, node: &$crate::ast::ImportDeconstructionSymbolStruct<'a>) { self.$leave(node); })?

        fn enter_index_access_expression(&mut self, node: &$crate::ast::IndexAccessExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_index_access_expression(&mut self, node: &$crate::ast::IndexAccessExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_inequality_expression(&mut self, node: &$crate::ast::InequalityExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_inequality_expression(&mut self, node: &$crate::ast::InequalityExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_inheritance_type(&mut self, node: &$crate::ast::InheritanceTypeStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_inheritance_type(&mut self, node: &$crate::ast::InheritanceTypeStruct<'a>) { self.$leave(node); })?

        fn enter_interface_definition(&mut self, node: &$crate::ast::InterfaceDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_interface_definition(&mut self, node: &$crate::ast::InterfaceDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_library_definition(&mut self, node: &$crate::ast::LibraryDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_library_definition(&mut self, node: &$crate::ast::LibraryDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_mapping_type(&mut self, node: &$crate::ast::MappingTypeStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_mapping_type(&mut self, node: &$crate::ast::MappingTypeStruct<'a>) { self.$leave(node); })?

        fn enter_member_access_expression(&mut self, node: &$crate::ast::MemberAccessExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_member_access_expression(&mut self, node: &$crate::ast::MemberAccessExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_modifier_attributes(&mut self, node: &$crate::ast::ModifierAttributesStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_modifier_attributes(&mut self, node: &$crate::ast::ModifierAttributesStruct<'a>) { self.$leave(node); })?

        fn enter_modifier_definition(&mut self, node: &$crate::ast::ModifierDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_modifier_definition(&mut self, node: &$crate::ast::ModifierDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_modifier_invocation(&mut self, node: &$crate::ast::ModifierInvocationStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_modifier_invocation(&mut self, node: &$crate::ast::ModifierInvocationStruct<'a>) { self.$leave(node); })?

        fn enter_multi_typed_declaration(&mut self, node: &$crate::ast::MultiTypedDeclarationStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_multi_typed_declaration(&mut self, node: &$crate::ast::MultiTypedDeclarationStruct<'a>) { self.$leave(node); })?

        fn enter_multi_typed_declaration_element(&mut self, node: &$crate::ast::MultiTypedDeclarationElementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_multi_typed_declaration_element(&mut self, node: &$crate::ast::MultiTypedDeclarationElementStruct<'a>) { self.$leave(node); })?

        fn enter_multiplicative_expression(&mut self, node: &$crate::ast::MultiplicativeExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_multiplicative_expression(&mut self, node: &$crate::ast::MultiplicativeExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_named_argument(&mut self, node: &$crate::ast::NamedArgumentStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_named_argument(&mut self, node: &$crate::ast::NamedArgumentStruct<'a>) { self.$leave(node); })?

        fn enter_new_expression(&mut self, node: &$crate::ast::NewExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_new_expression(&mut self, node: &$crate::ast::NewExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_or_expression(&mut self, node: &$crate::ast::OrExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_or_expression(&mut self, node: &$crate::ast::OrExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_parameter(&mut self, node: &$crate::ast::ParameterStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_parameter(&mut self, node: &$crate::ast::ParameterStruct<'a>) { self.$leave(node); })?

        fn enter_path_import(&mut self, node: &$crate::ast::PathImportStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_path_import(&mut self, node: &$crate::ast::PathImportStruct<'a>) { self.$leave(node); })?

        fn enter_postfix_expression(&mut self, node: &$crate::ast::PostfixExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_postfix_expression(&mut self, node: &$crate::ast::PostfixExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_pragma_directive(&mut self, node: &$crate::ast::PragmaDirectiveStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_pragma_directive(&mut self, node: &$crate::ast::PragmaDirectiveStruct<'a>) { self.$leave(node); })?

        fn enter_prefix_expression(&mut self, node: &$crate::ast::PrefixExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_prefix_expression(&mut self, node: &$crate::ast::PrefixExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_return_statement(&mut self, node: &$crate::ast::ReturnStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_return_statement(&mut self, node: &$crate::ast::ReturnStatementStruct<'a>) { self.$leave(node); })?

        fn enter_revert_statement(&mut self, node: &$crate::ast::RevertStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_revert_statement(&mut self, node: &$crate::ast::RevertStatementStruct<'a>) { self.$leave(node); })?

        fn enter_shift_expression(&mut self, node: &$crate::ast::ShiftExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_shift_expression(&mut self, node: &$crate::ast::ShiftExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_single_typed_declaration(&mut self, node: &$crate::ast::SingleTypedDeclarationStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_single_typed_declaration(&mut self, node: &$crate::ast::SingleTypedDeclarationStruct<'a>) { self.$leave(node); })?

        fn enter_source_unit(&mut self, node: &$crate::ast::SourceUnitStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_source_unit(&mut self, node: &$crate::ast::SourceUnitStruct<'a>) { self.$leave(node); })?

        fn enter_state_variable_attributes(&mut self, node: &$crate::ast::StateVariableAttributesStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_state_variable_attributes(&mut self, node: &$crate::ast::StateVariableAttributesStruct<'a>) { self.$leave(node); })?

        fn enter_state_variable_definition(&mut self, node: &$crate::ast::StateVariableDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_state_variable_definition(&mut self, node: &$crate::ast::StateVariableDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_struct_definition(&mut self, node: &$crate::ast::StructDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_struct_definition(&mut self, node: &$crate::ast::StructDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_struct_member(&mut self, node: &$crate::ast::StructMemberStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_struct_member(&mut self, node: &$crate::ast::StructMemberStruct<'a>) { self.$leave(node); })?

        fn enter_try_statement(&mut self, node: &$crate::ast::TryStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_try_statement(&mut self, node: &$crate::ast::TryStatementStruct<'a>) { self.$leave(node); })?

        fn enter_tuple_expression(&mut self, node: &$crate::ast::TupleExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_tuple_expression(&mut self, node: &$crate::ast::TupleExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_tuple_value(&mut self, node: &$crate::ast::TupleValueStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_tuple_value(&mut self, node: &$crate::ast::TupleValueStruct<'a>) { self.$leave(node); })?

        fn enter_type_expression(&mut self, node: &$crate::ast::TypeExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_type_expression(&mut self, node: &$crate::ast::TypeExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_unchecked_block(&mut self, node: &$crate::ast::UncheckedBlockStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_unchecked_block(&mut self, node: &$crate::ast::UncheckedBlockStruct<'a>) { self.$leave(node); })?

        fn enter_user_defined_value_type_definition(&mut self, node: &$crate::ast::UserDefinedValueTypeDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_user_defined_value_type_definition(&mut self, node: &$crate::ast::UserDefinedValueTypeDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_using_deconstruction(&mut self, node: &$crate::ast::UsingDeconstructionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_using_deconstruction(&mut self, node: &$crate::ast::UsingDeconstructionStruct<'a>) { self.$leave(node); })?

        fn enter_using_deconstruction_symbol(&mut self, node: &$crate::ast::UsingDeconstructionSymbolStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_using_deconstruction_symbol(&mut self, node: &$crate::ast::UsingDeconstructionSymbolStruct<'a>) { self.$leave(node); })?

        fn enter_using_directive(&mut self, node: &$crate::ast::UsingDirectiveStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_using_directive(&mut self, node: &$crate::ast::UsingDirectiveStruct<'a>) { self.$leave(node); })?

        fn enter_variable_declaration(&mut self, node: &$crate::ast::VariableDeclarationStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_variable_declaration(&mut self, node: &$crate::ast::VariableDeclarationStruct<'a>) { self.$leave(node); })?

        fn enter_variable_declaration_statement(&mut self, node: &$crate::ast::VariableDeclarationStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_variable_declaration_statement(&mut self, node: &$crate::ast::VariableDeclarationStatementStruct<'a>) { self.$leave(node); })?

        fn enter_version_pragma(&mut self, node: &$crate::ast::VersionPragmaStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_version_pragma(&mut self, node: &$crate::ast::VersionPragmaStruct<'a>) { self.$leave(node); })?

        fn enter_version_pragma_comparator(&mut self, node: &$crate::ast::VersionPragmaComparatorStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_version_pragma_comparator(&mut self, node: &$crate::ast::VersionPragmaComparatorStruct<'a>) { self.$leave(node); })?

        fn enter_while_statement(&mut self, node: &$crate::ast::WhileStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_while_statement(&mut self, node: &$crate::ast::WhileStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_block(&mut self, node: &$crate::ast::YulBlockStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_block(&mut self, node: &$crate::ast::YulBlockStruct<'a>) { self.$leave(node); })?

        fn enter_yul_break_statement(&mut self, node: &$crate::ast::YulBreakStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_break_statement(&mut self, node: &$crate::ast::YulBreakStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_continue_statement(&mut self, node: &$crate::ast::YulContinueStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_continue_statement(&mut self, node: &$crate::ast::YulContinueStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_default_case(&mut self, node: &$crate::ast::YulDefaultCaseStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_default_case(&mut self, node: &$crate::ast::YulDefaultCaseStruct<'a>) { self.$leave(node); })?

        fn enter_yul_for_statement(&mut self, node: &$crate::ast::YulForStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_for_statement(&mut self, node: &$crate::ast::YulForStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_function_call_expression(&mut self, node: &$crate::ast::YulFunctionCallExpressionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_function_call_expression(&mut self, node: &$crate::ast::YulFunctionCallExpressionStruct<'a>) { self.$leave(node); })?

        fn enter_yul_function_definition(&mut self, node: &$crate::ast::YulFunctionDefinitionStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_function_definition(&mut self, node: &$crate::ast::YulFunctionDefinitionStruct<'a>) { self.$leave(node); })?

        fn enter_yul_if_statement(&mut self, node: &$crate::ast::YulIfStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_if_statement(&mut self, node: &$crate::ast::YulIfStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_leave_statement(&mut self, node: &$crate::ast::YulLeaveStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_leave_statement(&mut self, node: &$crate::ast::YulLeaveStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_switch_statement(&mut self, node: &$crate::ast::YulSwitchStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_switch_statement(&mut self, node: &$crate::ast::YulSwitchStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_value_case(&mut self, node: &$crate::ast::YulValueCaseStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_value_case(&mut self, node: &$crate::ast::YulValueCaseStruct<'a>) { self.$leave(node); })?

        fn enter_yul_variable_assignment_statement(&mut self, node: &$crate::ast::YulVariableAssignmentStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_variable_assignment_statement(&mut self, node: &$crate::ast::YulVariableAssignmentStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_variable_declaration_statement(&mut self, node: &$crate::ast::YulVariableDeclarationStatementStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_variable_declaration_statement(&mut self, node: &$crate::ast::YulVariableDeclarationStatementStruct<'a>) { self.$leave(node); })?

        fn enter_yul_variable_declaration_value(&mut self, node: &$crate::ast::YulVariableDeclarationValueStruct<'a>) -> bool { self.$enter(node) }
        $(fn leave_yul_variable_declaration_value(&mut self, node: &$crate::ast::YulVariableDeclarationValueStruct<'a>) { self.$leave(node); })?

        fn enter_array_values(&mut self, items: &$crate::ast::ArrayValuesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_array_values(&mut self, items: &$crate::ast::ArrayValuesStruct<'a>) { self.$leave(items); })?

        fn enter_call_options(&mut self, items: &$crate::ast::CallOptionsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_call_options(&mut self, items: &$crate::ast::CallOptionsStruct<'a>) { self.$leave(items); })?

        fn enter_catch_clauses(&mut self, items: &$crate::ast::CatchClausesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_catch_clauses(&mut self, items: &$crate::ast::CatchClausesStruct<'a>) { self.$leave(items); })?

        fn enter_contract_members(&mut self, items: &$crate::ast::ContractMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_contract_members(&mut self, items: &$crate::ast::ContractMembersStruct<'a>) { self.$leave(items); })?

        fn enter_enum_members(&mut self, items: &$crate::ast::EnumMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_enum_members(&mut self, items: &$crate::ast::EnumMembersStruct<'a>) { self.$leave(items); })?

        fn enter_hex_string_literals(&mut self, items: &$crate::ast::HexStringLiteralsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_hex_string_literals(&mut self, items: &$crate::ast::HexStringLiteralsStruct<'a>) { self.$leave(items); })?

        fn enter_identifier_path(&mut self, items: &$crate::ast::IdentifierPathStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_identifier_path(&mut self, items: &$crate::ast::IdentifierPathStruct<'a>) { self.$leave(items); })?

        fn enter_import_deconstruction_symbols(&mut self, items: &$crate::ast::ImportDeconstructionSymbolsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_import_deconstruction_symbols(&mut self, items: &$crate::ast::ImportDeconstructionSymbolsStruct<'a>) { self.$leave(items); })?

        fn enter_inheritance_types(&mut self, items: &$crate::ast::InheritanceTypesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_inheritance_types(&mut self, items: &$crate::ast::InheritanceTypesStruct<'a>) { self.$leave(items); })?

        fn enter_interface_members(&mut self, items: &$crate::ast::InterfaceMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_interface_members(&mut self, items: &$crate::ast::InterfaceMembersStruct<'a>) { self.$leave(items); })?

        fn enter_library_members(&mut self, items: &$crate::ast::LibraryMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_library_members(&mut self, items: &$crate::ast::LibraryMembersStruct<'a>) { self.$leave(items); })?

        fn enter_modifier_invocations(&mut self, items: &$crate::ast::ModifierInvocationsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_modifier_invocations(&mut self, items: &$crate::ast::ModifierInvocationsStruct<'a>) { self.$leave(items); })?

        fn enter_multi_typed_declaration_elements(&mut self, items: &$crate::ast::MultiTypedDeclarationElementsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_multi_typed_declaration_elements(&mut self, items: &$crate::ast::MultiTypedDeclarationElementsStruct<'a>) { self.$leave(items); })?

        fn enter_named_arguments(&mut self, items: &$crate::ast::NamedArgumentsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_named_arguments(&mut self, items: &$crate::ast::NamedArgumentsStruct<'a>) { self.$leave(items); })?

        fn enter_override_paths(&mut self, items: &$crate::ast::OverridePathsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_override_paths(&mut self, items: &$crate::ast::OverridePathsStruct<'a>) { self.$leave(items); })?

        fn enter_parameters(&mut self, items: &$crate::ast::ParametersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_parameters(&mut self, items: &$crate::ast::ParametersStruct<'a>) { self.$leave(items); })?

        fn enter_positional_arguments(&mut self, items: &$crate::ast::PositionalArgumentsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_positional_arguments(&mut self, items: &$crate::ast::PositionalArgumentsStruct<'a>) { self.$leave(items); })?

        fn enter_source_unit_members(&mut self, items: &$crate::ast::SourceUnitMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_source_unit_members(&mut self, items: &$crate::ast::SourceUnitMembersStruct<'a>) { self.$leave(items); })?

        fn enter_statements(&mut self, items: &$crate::ast::StatementsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_statements(&mut self, items: &$crate::ast::StatementsStruct<'a>) { self.$leave(items); })?

        fn enter_string_literals(&mut self, items: &$crate::ast::StringLiteralsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_string_literals(&mut self, items: &$crate::ast::StringLiteralsStruct<'a>) { self.$leave(items); })?

        fn enter_struct_members(&mut self, items: &$crate::ast::StructMembersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_struct_members(&mut self, items: &$crate::ast::StructMembersStruct<'a>) { self.$leave(items); })?

        fn enter_tuple_values(&mut self, items: &$crate::ast::TupleValuesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_tuple_values(&mut self, items: &$crate::ast::TupleValuesStruct<'a>) { self.$leave(items); })?

        fn enter_unicode_string_literals(&mut self, items: &$crate::ast::UnicodeStringLiteralsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_unicode_string_literals(&mut self, items: &$crate::ast::UnicodeStringLiteralsStruct<'a>) { self.$leave(items); })?

        fn enter_using_deconstruction_symbols(&mut self, items: &$crate::ast::UsingDeconstructionSymbolsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_using_deconstruction_symbols(&mut self, items: &$crate::ast::UsingDeconstructionSymbolsStruct<'a>) { self.$leave(items); })?

        fn enter_version_pragma_expression_set(&mut self, items: &$crate::ast::VersionPragmaExpressionSetStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_version_pragma_expression_set(&mut self, items: &$crate::ast::VersionPragmaExpressionSetStruct<'a>) { self.$leave(items); })?

        fn enter_version_pragma_expression_sets(&mut self, items: &$crate::ast::VersionPragmaExpressionSetsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_version_pragma_expression_sets(&mut self, items: &$crate::ast::VersionPragmaExpressionSetsStruct<'a>) { self.$leave(items); })?

        fn enter_version_pragma_specifier(&mut self, items: &$crate::ast::VersionPragmaSpecifierStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_version_pragma_specifier(&mut self, items: &$crate::ast::VersionPragmaSpecifierStruct<'a>) { self.$leave(items); })?

        fn enter_yul_arguments(&mut self, items: &$crate::ast::YulArgumentsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_arguments(&mut self, items: &$crate::ast::YulArgumentsStruct<'a>) { self.$leave(items); })?

        fn enter_yul_parameters(&mut self, items: &$crate::ast::YulParametersStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_parameters(&mut self, items: &$crate::ast::YulParametersStruct<'a>) { self.$leave(items); })?

        fn enter_yul_path(&mut self, items: &$crate::ast::YulPathStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_path(&mut self, items: &$crate::ast::YulPathStruct<'a>) { self.$leave(items); })?

        fn enter_yul_paths(&mut self, items: &$crate::ast::YulPathsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_paths(&mut self, items: &$crate::ast::YulPathsStruct<'a>) { self.$leave(items); })?

        fn enter_yul_statements(&mut self, items: &$crate::ast::YulStatementsStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_statements(&mut self, items: &$crate::ast::YulStatementsStruct<'a>) { self.$leave(items); })?

        fn enter_yul_value_cases(&mut self, items: &$crate::ast::YulValueCasesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_value_cases(&mut self, items: &$crate::ast::YulValueCasesStruct<'a>) { self.$leave(items); })?

        fn enter_yul_variable_names(&mut self, items: &$crate::ast::YulVariableNamesStruct<'a>) -> bool { self.$enter(items) }
        $(fn leave_yul_variable_names(&mut self, items: &$crate::ast::YulVariableNamesStruct<'a>) { self.$leave(items); })?
      };
}

pub use crate::impl_nonterminal_visitor_hooks;

//
// Sequences
//

pub fn accept_abicoder_pragma<'a>(node: &AbicoderPragma<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_abicoder_pragma(node) {
        return;
    }
    accept_abicoder_version(&node.version(), visitor);
    visitor.leave_abicoder_pragma(node);
}

pub fn accept_additive_expression<'a>(
    node: &AdditiveExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_additive_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_additive_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_additive_expression(node);
}

pub fn accept_address_type<'a>(node: &AddressType<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_address_type(node) {
        return;
    }
    visitor.leave_address_type(node);
}

pub fn accept_and_expression<'a>(node: &AndExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_and_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_and_expression(node);
}

pub fn accept_array_expression<'a>(node: &ArrayExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_array_expression(node) {
        return;
    }
    accept_array_values(&node.items(), visitor);
    visitor.leave_array_expression(node);
}

pub fn accept_array_type_name<'a>(node: &ArrayTypeName<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_array_type_name(node) {
        return;
    }
    accept_type_name(&node.operand(), visitor);
    if let Some(ref index) = node.index() {
        accept_expression(index, visitor);
    }
    visitor.leave_array_type_name(node);
}

pub fn accept_assembly_statement<'a>(node: &AssemblyStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_assembly_statement(node) {
        return;
    }
    accept_yul_block(&node.body(), visitor);
    visitor.leave_assembly_statement(node);
}

pub fn accept_assignment_expression<'a>(
    node: &AssignmentExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_assignment_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_assignment_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_assignment_expression(node);
}

pub fn accept_bitwise_and_expression<'a>(
    node: &BitwiseAndExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_bitwise_and_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_bitwise_and_expression(node);
}

pub fn accept_bitwise_or_expression<'a>(
    node: &BitwiseOrExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_bitwise_or_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_bitwise_or_expression(node);
}

pub fn accept_bitwise_xor_expression<'a>(
    node: &BitwiseXorExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_bitwise_xor_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_bitwise_xor_expression(node);
}

pub fn accept_block<'a>(node: &Block<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_block(node) {
        return;
    }
    accept_statements(&node.statements(), visitor);
    visitor.leave_block(node);
}

pub fn accept_break_statement<'a>(node: &BreakStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_break_statement(node) {
        return;
    }
    visitor.leave_break_statement(node);
}

pub fn accept_call_options_expression<'a>(
    node: &CallOptionsExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_call_options_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    accept_call_options(&node.options(), visitor);
    visitor.leave_call_options_expression(node);
}

pub fn accept_catch_clause<'a>(node: &CatchClause<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_catch_clause(node) {
        return;
    }
    accept_catch_clause_kind(&node.kind(), visitor);
    if let Some(ref parameters) = node.parameters() {
        accept_parameters(parameters, visitor);
    }
    accept_block(&node.body(), visitor);
    visitor.leave_catch_clause(node);
}

pub fn accept_conditional_expression<'a>(
    node: &ConditionalExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_conditional_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    accept_expression(&node.true_expression(), visitor);
    accept_expression(&node.false_expression(), visitor);
    visitor.leave_conditional_expression(node);
}

pub fn accept_constant_definition<'a>(
    node: &ConstantDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_constant_definition(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    visitor.visit_identifier(&node.name());
    if let Some(ref visibility) = node.visibility() {
        accept_state_variable_visibility(visibility, visitor);
    }
    if let Some(ref value) = node.value() {
        accept_expression(value, visitor);
    }
    visitor.leave_constant_definition(node);
}

pub fn accept_continue_statement<'a>(node: &ContinueStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_continue_statement(node) {
        return;
    }
    visitor.leave_continue_statement(node);
}

pub fn accept_contract_definition<'a>(
    node: &ContractDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_contract_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_inheritance_types(&node.inheritance_types(), visitor);
    if let Some(ref storage_layout) = node.storage_layout() {
        accept_expression(storage_layout, visitor);
    }
    accept_contract_members(&node.members(), visitor);
    visitor.leave_contract_definition(node);
}

pub fn accept_decimal_number_expression<'a>(
    node: &DecimalNumberExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_decimal_number_expression(node) {
        return;
    }
    visitor.visit_decimal_literal(&node.literal());
    if let Some(ref unit) = node.unit() {
        accept_number_unit(unit, visitor);
    }
    visitor.leave_decimal_number_expression(node);
}

pub fn accept_do_while_statement<'a>(node: &DoWhileStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_do_while_statement(node) {
        return;
    }
    accept_statement(&node.body(), visitor);
    accept_expression(&node.condition(), visitor);
    visitor.leave_do_while_statement(node);
}

pub fn accept_emit_statement<'a>(node: &EmitStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_emit_statement(node) {
        return;
    }
    accept_identifier_path(&node.event(), visitor);
    accept_arguments_declaration(&node.arguments(), visitor);
    visitor.leave_emit_statement(node);
}

pub fn accept_enum_definition<'a>(node: &EnumDefinition<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_enum_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_enum_members(&node.members(), visitor);
    visitor.leave_enum_definition(node);
}

pub fn accept_equality_expression<'a>(
    node: &EqualityExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_equality_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_equality_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_equality_expression(node);
}

pub fn accept_error_definition<'a>(node: &ErrorDefinition<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_error_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_parameters(&node.parameters(), visitor);
    visitor.leave_error_definition(node);
}

pub fn accept_event_definition<'a>(node: &EventDefinition<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_event_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_parameters(&node.parameters(), visitor);
    visitor.leave_event_definition(node);
}

pub fn accept_experimental_pragma<'a>(
    node: &ExperimentalPragma<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_experimental_pragma(node) {
        return;
    }
    accept_experimental_feature(&node.feature(), visitor);
    visitor.leave_experimental_pragma(node);
}

pub fn accept_exponentiation_expression<'a>(
    node: &ExponentiationExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_exponentiation_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_exponentiation_expression(node);
}

pub fn accept_expression_statement<'a>(
    node: &ExpressionStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_expression_statement(node) {
        return;
    }
    accept_expression(&node.expression(), visitor);
    visitor.leave_expression_statement(node);
}

pub fn accept_for_statement<'a>(node: &ForStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_for_statement(node) {
        return;
    }
    accept_for_statement_initialization(&node.initialization(), visitor);
    accept_for_statement_condition(&node.condition(), visitor);
    if let Some(ref iterator) = node.iterator() {
        accept_expression(iterator, visitor);
    }
    accept_statement(&node.body(), visitor);
    visitor.leave_for_statement(node);
}

pub fn accept_function_attributes<'a>(
    node: &FunctionAttributes<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_function_attributes(node) {
        return;
    }
    accept_function_visibility(&node.visibility(), visitor);
    accept_function_mutability(&node.mutability(), visitor);
    if let Some(ref override_specifier) = node.override_specifier() {
        accept_override_paths(override_specifier, visitor);
    }
    accept_modifier_invocations(&node.modifier_invocations(), visitor);
    visitor.leave_function_attributes(node);
}

pub fn accept_function_call_expression<'a>(
    node: &FunctionCallExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_function_call_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    accept_arguments_declaration(&node.arguments(), visitor);
    visitor.leave_function_call_expression(node);
}

pub fn accept_function_definition<'a>(
    node: &FunctionDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_function_definition(node) {
        return;
    }
    accept_function_kind(&node.kind(), visitor);
    if let Some(ref name) = node.name() {
        visitor.visit_identifier(name);
    }
    accept_parameters(&node.parameters(), visitor);
    accept_function_attributes(&node.attributes(), visitor);
    if let Some(ref returns) = node.returns() {
        accept_parameters(returns, visitor);
    }
    if let Some(ref body) = node.body() {
        accept_block(body, visitor);
    }
    visitor.leave_function_definition(node);
}

pub fn accept_function_type<'a>(node: &FunctionType<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_function_type(node) {
        return;
    }
    accept_parameters(&node.parameters(), visitor);
    accept_function_type_attributes(&node.attributes(), visitor);
    if let Some(ref returns) = node.returns() {
        accept_parameters(returns, visitor);
    }
    visitor.leave_function_type(node);
}

pub fn accept_function_type_attributes<'a>(
    node: &FunctionTypeAttributes<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_function_type_attributes(node) {
        return;
    }
    accept_function_visibility(&node.visibility(), visitor);
    accept_function_mutability(&node.mutability(), visitor);
    visitor.leave_function_type_attributes(node);
}

pub fn accept_hex_number_expression<'a>(
    node: &HexNumberExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_hex_number_expression(node) {
        return;
    }
    visitor.visit_hex_literal(&node.literal());
    visitor.leave_hex_number_expression(node);
}

pub fn accept_if_statement<'a>(node: &IfStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_if_statement(node) {
        return;
    }
    accept_expression(&node.condition(), visitor);
    accept_statement(&node.body(), visitor);
    if let Some(ref else_branch) = node.else_branch() {
        accept_statement(else_branch, visitor);
    }
    visitor.leave_if_statement(node);
}

pub fn accept_import_deconstruction<'a>(
    node: &ImportDeconstruction<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_import_deconstruction(node) {
        return;
    }
    accept_import_deconstruction_symbols(&node.symbols(), visitor);
    visitor.visit_string_literal(&node.path());
    visitor.leave_import_deconstruction(node);
}

pub fn accept_import_deconstruction_symbol<'a>(
    node: &ImportDeconstructionSymbol<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_import_deconstruction_symbol(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    if let Some(ref alias) = node.alias() {
        visitor.visit_identifier(alias);
    }
    visitor.leave_import_deconstruction_symbol(node);
}

pub fn accept_index_access_expression<'a>(
    node: &IndexAccessExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_index_access_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    if let Some(ref start) = node.start() {
        accept_expression(start, visitor);
    }
    if let Some(ref end) = node.end() {
        accept_expression(end, visitor);
    }
    visitor.leave_index_access_expression(node);
}

pub fn accept_inequality_expression<'a>(
    node: &InequalityExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_inequality_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_inequality_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_inequality_expression(node);
}

pub fn accept_inheritance_type<'a>(node: &InheritanceType<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_inheritance_type(node) {
        return;
    }
    accept_identifier_path(&node.type_name(), visitor);
    if let Some(ref arguments) = node.arguments() {
        accept_positional_arguments(arguments, visitor);
    }
    visitor.leave_inheritance_type(node);
}

pub fn accept_interface_definition<'a>(
    node: &InterfaceDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_interface_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    if let Some(ref inheritance) = node.inheritance() {
        accept_inheritance_types(inheritance, visitor);
    }
    accept_interface_members(&node.members(), visitor);
    visitor.leave_interface_definition(node);
}

pub fn accept_library_definition<'a>(node: &LibraryDefinition<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_library_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_library_members(&node.members(), visitor);
    visitor.leave_library_definition(node);
}

pub fn accept_mapping_type<'a>(node: &MappingType<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_mapping_type(node) {
        return;
    }
    accept_parameter(&node.key_type(), visitor);
    accept_parameter(&node.value_type(), visitor);
    visitor.leave_mapping_type(node);
}

pub fn accept_member_access_expression<'a>(
    node: &MemberAccessExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_member_access_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    visitor.visit_identifier(&node.member());
    visitor.leave_member_access_expression(node);
}

pub fn accept_modifier_attributes<'a>(
    node: &ModifierAttributes<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_modifier_attributes(node) {
        return;
    }
    if let Some(ref override_specifier) = node.override_specifier() {
        accept_override_paths(override_specifier, visitor);
    }
    visitor.leave_modifier_attributes(node);
}

pub fn accept_modifier_definition<'a>(
    node: &ModifierDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_modifier_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_parameters(&node.parameters(), visitor);
    accept_modifier_attributes(&node.attributes(), visitor);
    if let Some(ref body) = node.body() {
        accept_block(body, visitor);
    }
    visitor.leave_modifier_definition(node);
}

pub fn accept_modifier_invocation<'a>(
    node: &ModifierInvocation<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_modifier_invocation(node) {
        return;
    }
    accept_identifier_path(&node.name(), visitor);
    if let Some(ref arguments) = node.arguments() {
        accept_positional_arguments(arguments, visitor);
    }
    visitor.leave_modifier_invocation(node);
}

pub fn accept_multi_typed_declaration<'a>(
    node: &MultiTypedDeclaration<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_multi_typed_declaration(node) {
        return;
    }
    accept_multi_typed_declaration_elements(&node.elements(), visitor);
    accept_expression(&node.value(), visitor);
    visitor.leave_multi_typed_declaration(node);
}

pub fn accept_multi_typed_declaration_element<'a>(
    node: &MultiTypedDeclarationElement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_multi_typed_declaration_element(node) {
        return;
    }
    if let Some(ref member) = node.member() {
        accept_variable_declaration(member, visitor);
    }
    visitor.leave_multi_typed_declaration_element(node);
}

pub fn accept_multiplicative_expression<'a>(
    node: &MultiplicativeExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_multiplicative_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_multiplicative_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_multiplicative_expression(node);
}

pub fn accept_named_argument<'a>(node: &NamedArgument<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_named_argument(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_expression(&node.value(), visitor);
    visitor.leave_named_argument(node);
}

pub fn accept_new_expression<'a>(node: &NewExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_new_expression(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    visitor.leave_new_expression(node);
}

pub fn accept_or_expression<'a>(node: &OrExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_or_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_or_expression(node);
}

pub fn accept_parameter<'a>(node: &Parameter<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_parameter(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    if let Some(ref storage_location) = node.storage_location() {
        accept_storage_location(storage_location, visitor);
    }
    if let Some(ref name) = node.name() {
        visitor.visit_identifier(name);
    }
    visitor.leave_parameter(node);
}

pub fn accept_path_import<'a>(node: &PathImport<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_path_import(node) {
        return;
    }
    visitor.visit_string_literal(&node.path());
    if let Some(ref alias) = node.alias() {
        visitor.visit_identifier(alias);
    }
    visitor.leave_path_import(node);
}

pub fn accept_postfix_expression<'a>(node: &PostfixExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_postfix_expression(node) {
        return;
    }
    accept_expression(&node.operand(), visitor);
    accept_postfix_expression_operator(&node.operator(), visitor);
    visitor.leave_postfix_expression(node);
}

pub fn accept_pragma_directive<'a>(node: &PragmaDirective<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_pragma_directive(node) {
        return;
    }
    accept_pragma(&node.pragma(), visitor);
    visitor.leave_pragma_directive(node);
}

pub fn accept_prefix_expression<'a>(node: &PrefixExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_prefix_expression(node) {
        return;
    }
    accept_prefix_expression_operator(&node.operator(), visitor);
    accept_expression(&node.operand(), visitor);
    visitor.leave_prefix_expression(node);
}

pub fn accept_return_statement<'a>(node: &ReturnStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_return_statement(node) {
        return;
    }
    if let Some(ref expression) = node.expression() {
        accept_expression(expression, visitor);
    }
    visitor.leave_return_statement(node);
}

pub fn accept_revert_statement<'a>(node: &RevertStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_revert_statement(node) {
        return;
    }
    accept_identifier_path(&node.error(), visitor);
    accept_arguments_declaration(&node.arguments(), visitor);
    visitor.leave_revert_statement(node);
}

pub fn accept_shift_expression<'a>(node: &ShiftExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_shift_expression(node) {
        return;
    }
    accept_expression(&node.left_operand(), visitor);
    accept_shift_expression_operator(&node.operator(), visitor);
    accept_expression(&node.right_operand(), visitor);
    visitor.leave_shift_expression(node);
}

pub fn accept_single_typed_declaration<'a>(
    node: &SingleTypedDeclaration<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_single_typed_declaration(node) {
        return;
    }
    accept_variable_declaration(&node.declaration(), visitor);
    if let Some(ref value) = node.value() {
        accept_expression(value, visitor);
    }
    visitor.leave_single_typed_declaration(node);
}

pub fn accept_source_unit<'a>(node: &SourceUnit<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_source_unit(node) {
        return;
    }
    accept_source_unit_members(&node.members(), visitor);
    visitor.leave_source_unit(node);
}

pub fn accept_state_variable_attributes<'a>(
    node: &StateVariableAttributes<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_state_variable_attributes(node) {
        return;
    }
    accept_state_variable_visibility(&node.visibility(), visitor);
    accept_state_variable_mutability(&node.mutability(), visitor);
    if let Some(ref override_specifier) = node.override_specifier() {
        accept_override_paths(override_specifier, visitor);
    }
    visitor.leave_state_variable_attributes(node);
}

pub fn accept_state_variable_definition<'a>(
    node: &StateVariableDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_state_variable_definition(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    visitor.visit_identifier(&node.name());
    if let Some(ref value) = node.value() {
        accept_expression(value, visitor);
    }
    accept_state_variable_attributes(&node.attributes(), visitor);
    visitor.leave_state_variable_definition(node);
}

pub fn accept_struct_definition<'a>(node: &StructDefinition<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_struct_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_struct_members(&node.members(), visitor);
    visitor.leave_struct_definition(node);
}

pub fn accept_struct_member<'a>(node: &StructMember<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_struct_member(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    visitor.visit_identifier(&node.name());
    visitor.leave_struct_member(node);
}

pub fn accept_try_statement<'a>(node: &TryStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_try_statement(node) {
        return;
    }
    accept_expression(&node.expression(), visitor);
    if let Some(ref returns) = node.returns() {
        accept_parameters(returns, visitor);
    }
    accept_block(&node.body(), visitor);
    accept_catch_clauses(&node.catch_clauses(), visitor);
    visitor.leave_try_statement(node);
}

pub fn accept_tuple_expression<'a>(node: &TupleExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_tuple_expression(node) {
        return;
    }
    accept_tuple_values(&node.items(), visitor);
    visitor.leave_tuple_expression(node);
}

pub fn accept_tuple_value<'a>(node: &TupleValue<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_tuple_value(node) {
        return;
    }
    if let Some(ref expression) = node.expression() {
        accept_expression(expression, visitor);
    }
    visitor.leave_tuple_value(node);
}

pub fn accept_type_expression<'a>(node: &TypeExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_type_expression(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    visitor.leave_type_expression(node);
}

pub fn accept_unchecked_block<'a>(node: &UncheckedBlock<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_unchecked_block(node) {
        return;
    }
    accept_block(&node.block(), visitor);
    visitor.leave_unchecked_block(node);
}

pub fn accept_user_defined_value_type_definition<'a>(
    node: &UserDefinedValueTypeDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_user_defined_value_type_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_elementary_type(&node.value_type(), visitor);
    visitor.leave_user_defined_value_type_definition(node);
}

pub fn accept_using_deconstruction<'a>(
    node: &UsingDeconstruction<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_using_deconstruction(node) {
        return;
    }
    accept_using_deconstruction_symbols(&node.symbols(), visitor);
    visitor.leave_using_deconstruction(node);
}

pub fn accept_using_deconstruction_symbol<'a>(
    node: &UsingDeconstructionSymbol<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_using_deconstruction_symbol(node) {
        return;
    }
    accept_identifier_path(&node.name(), visitor);
    if let Some(ref alias) = node.alias() {
        accept_using_operator(alias, visitor);
    }
    visitor.leave_using_deconstruction_symbol(node);
}

pub fn accept_using_directive<'a>(node: &UsingDirective<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_using_directive(node) {
        return;
    }
    accept_using_clause(&node.clause(), visitor);
    accept_using_target(&node.target(), visitor);
    visitor.leave_using_directive(node);
}

pub fn accept_variable_declaration<'a>(
    node: &VariableDeclaration<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_variable_declaration(node) {
        return;
    }
    accept_type_name(&node.type_name(), visitor);
    if let Some(ref storage_location) = node.storage_location() {
        accept_storage_location(storage_location, visitor);
    }
    visitor.visit_identifier(&node.name());
    visitor.leave_variable_declaration(node);
}

pub fn accept_variable_declaration_statement<'a>(
    node: &VariableDeclarationStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_variable_declaration_statement(node) {
        return;
    }
    accept_variable_declaration_target(&node.target(), visitor);
    visitor.leave_variable_declaration_statement(node);
}

pub fn accept_version_pragma<'a>(node: &VersionPragma<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_version_pragma(node) {
        return;
    }
    accept_version_pragma_expression_sets(&node.sets(), visitor);
    visitor.leave_version_pragma(node);
}

pub fn accept_version_pragma_comparator<'a>(
    node: &VersionPragmaComparator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_comparator(node) {
        return;
    }
    accept_version_pragma_operator(&node.operator(), visitor);
    accept_version_pragma_specifier(&node.specifier(), visitor);
    visitor.leave_version_pragma_comparator(node);
}

pub fn accept_while_statement<'a>(node: &WhileStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_while_statement(node) {
        return;
    }
    accept_expression(&node.condition(), visitor);
    accept_statement(&node.body(), visitor);
    visitor.leave_while_statement(node);
}

pub fn accept_yul_block<'a>(node: &YulBlock<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_block(node) {
        return;
    }
    accept_yul_statements(&node.statements(), visitor);
    visitor.leave_yul_block(node);
}

pub fn accept_yul_break_statement<'a>(
    node: &YulBreakStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_break_statement(node) {
        return;
    }
    visitor.leave_yul_break_statement(node);
}

pub fn accept_yul_continue_statement<'a>(
    node: &YulContinueStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_continue_statement(node) {
        return;
    }
    visitor.leave_yul_continue_statement(node);
}

pub fn accept_yul_default_case<'a>(node: &YulDefaultCase<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_default_case(node) {
        return;
    }
    accept_yul_block(&node.body(), visitor);
    visitor.leave_yul_default_case(node);
}

pub fn accept_yul_for_statement<'a>(node: &YulForStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_for_statement(node) {
        return;
    }
    accept_yul_block(&node.initialization(), visitor);
    accept_yul_expression(&node.condition(), visitor);
    accept_yul_block(&node.iterator(), visitor);
    accept_yul_block(&node.body(), visitor);
    visitor.leave_yul_for_statement(node);
}

pub fn accept_yul_function_call_expression<'a>(
    node: &YulFunctionCallExpression<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_function_call_expression(node) {
        return;
    }
    accept_yul_expression(&node.operand(), visitor);
    accept_yul_arguments(&node.arguments(), visitor);
    visitor.leave_yul_function_call_expression(node);
}

pub fn accept_yul_function_definition<'a>(
    node: &YulFunctionDefinition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_function_definition(node) {
        return;
    }
    visitor.visit_identifier(&node.name());
    accept_yul_parameters(&node.parameters(), visitor);
    if let Some(ref returns) = node.returns() {
        accept_yul_variable_names(returns, visitor);
    }
    accept_yul_block(&node.body(), visitor);
    visitor.leave_yul_function_definition(node);
}

pub fn accept_yul_if_statement<'a>(node: &YulIfStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_if_statement(node) {
        return;
    }
    accept_yul_expression(&node.condition(), visitor);
    accept_yul_block(&node.body(), visitor);
    visitor.leave_yul_if_statement(node);
}

pub fn accept_yul_leave_statement<'a>(
    node: &YulLeaveStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_leave_statement(node) {
        return;
    }
    visitor.leave_yul_leave_statement(node);
}

pub fn accept_yul_switch_statement<'a>(
    node: &YulSwitchStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_switch_statement(node) {
        return;
    }
    accept_yul_expression(&node.expression(), visitor);
    accept_yul_value_cases(&node.value_cases(), visitor);
    if let Some(ref default_case) = node.default_case() {
        accept_yul_default_case(default_case, visitor);
    }
    visitor.leave_yul_switch_statement(node);
}

pub fn accept_yul_value_case<'a>(node: &YulValueCase<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_value_case(node) {
        return;
    }
    accept_yul_literal(&node.value(), visitor);
    accept_yul_block(&node.body(), visitor);
    visitor.leave_yul_value_case(node);
}

pub fn accept_yul_variable_assignment_statement<'a>(
    node: &YulVariableAssignmentStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_variable_assignment_statement(node) {
        return;
    }
    accept_yul_paths(&node.variables(), visitor);
    accept_yul_expression(&node.expression(), visitor);
    visitor.leave_yul_variable_assignment_statement(node);
}

pub fn accept_yul_variable_declaration_statement<'a>(
    node: &YulVariableDeclarationStatement<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_variable_declaration_statement(node) {
        return;
    }
    accept_yul_variable_names(&node.variables(), visitor);
    if let Some(ref value) = node.value() {
        accept_yul_variable_declaration_value(value, visitor);
    }
    visitor.leave_yul_variable_declaration_statement(node);
}

pub fn accept_yul_variable_declaration_value<'a>(
    node: &YulVariableDeclarationValue<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_yul_variable_declaration_value(node) {
        return;
    }
    accept_yul_expression(&node.expression(), visitor);
    visitor.leave_yul_variable_declaration_value(node);
}

//
// Choices
//

pub fn accept_abicoder_version<'a>(node: &AbicoderVersion, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_abicoder_version(node) {
        return;
    }
    match node {
        AbicoderVersion::V1 => {}
        AbicoderVersion::V2 => {}
    }
    visitor.leave_abicoder_version(node);
}

pub fn accept_additive_expression_operator<'a>(
    node: &AdditiveExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_additive_expression_operator(node) {
        return;
    }
    match node {
        AdditiveExpressionOperator::Minus(_) => {}
        AdditiveExpressionOperator::Plus(_) => {}
    }
    visitor.leave_additive_expression_operator(node);
}

pub fn accept_arguments_declaration<'a>(
    node: &ArgumentsDeclaration<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_arguments_declaration(node) {
        return;
    }
    match node {
        ArgumentsDeclaration::PositionalArguments(positional_arguments) => {
            accept_positional_arguments(positional_arguments, visitor);
        }
        ArgumentsDeclaration::NamedArguments(named_arguments) => {
            accept_named_arguments(named_arguments, visitor);
        }
    }
    visitor.leave_arguments_declaration(node);
}

pub fn accept_assignment_expression_operator<'a>(
    node: &AssignmentExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_assignment_expression_operator(node) {
        return;
    }
    match node {
        AssignmentExpressionOperator::AmpersandEqual(_) => {}
        AssignmentExpressionOperator::AsteriskEqual(_) => {}
        AssignmentExpressionOperator::BarEqual(_) => {}
        AssignmentExpressionOperator::CaretEqual(_) => {}
        AssignmentExpressionOperator::Equal(_) => {}
        AssignmentExpressionOperator::GreaterThanGreaterThanEqual(_) => {}
        AssignmentExpressionOperator::GreaterThanGreaterThanGreaterThanEqual(_) => {}
        AssignmentExpressionOperator::LessThanLessThanEqual(_) => {}
        AssignmentExpressionOperator::MinusEqual(_) => {}
        AssignmentExpressionOperator::PercentEqual(_) => {}
        AssignmentExpressionOperator::PlusEqual(_) => {}
        AssignmentExpressionOperator::SlashEqual(_) => {}
    }
    visitor.leave_assignment_expression_operator(node);
}

pub fn accept_catch_clause_kind<'a>(node: &CatchClauseKind, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_catch_clause_kind(node) {
        return;
    }
    match node {
        CatchClauseKind::Error => {}
        CatchClauseKind::Panic => {}
        CatchClauseKind::LowLevel => {}
    }
    visitor.leave_catch_clause_kind(node);
}

pub fn accept_contract_member<'a>(node: &ContractMember<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_contract_member(node) {
        return;
    }
    match node {
        ContractMember::UsingDirective(using_directive) => {
            accept_using_directive(using_directive, visitor);
        }
        ContractMember::FunctionDefinition(function_definition) => {
            accept_function_definition(function_definition, visitor);
        }
        ContractMember::ModifierDefinition(modifier_definition) => {
            accept_modifier_definition(modifier_definition, visitor);
        }
        ContractMember::StructDefinition(struct_definition) => {
            accept_struct_definition(struct_definition, visitor);
        }
        ContractMember::EnumDefinition(enum_definition) => {
            accept_enum_definition(enum_definition, visitor);
        }
        ContractMember::EventDefinition(event_definition) => {
            accept_event_definition(event_definition, visitor);
        }
        ContractMember::ErrorDefinition(error_definition) => {
            accept_error_definition(error_definition, visitor);
        }
        ContractMember::UserDefinedValueTypeDefinition(user_defined_value_type_definition) => {
            accept_user_defined_value_type_definition(user_defined_value_type_definition, visitor);
        }
        ContractMember::StateVariableDefinition(state_variable_definition) => {
            accept_state_variable_definition(state_variable_definition, visitor);
        }
        ContractMember::ConstantDefinition(constant_definition) => {
            accept_constant_definition(constant_definition, visitor);
        }
    }
    visitor.leave_contract_member(node);
}

pub fn accept_elementary_type<'a>(node: &ElementaryType<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_elementary_type(node) {
        return;
    }
    match node {
        ElementaryType::BoolKeyword(_) => {}
        ElementaryType::StringKeyword(_) => {}
        ElementaryType::AddressType(address_type) => {
            accept_address_type(address_type, visitor);
        }
        ElementaryType::BytesKeyword(bytes_keyword) => {
            visitor.visit_bytes_keyword(bytes_keyword);
        }
        ElementaryType::IntKeyword(int_keyword) => {
            visitor.visit_int_keyword(int_keyword);
        }
        ElementaryType::UintKeyword(uint_keyword) => {
            visitor.visit_uint_keyword(uint_keyword);
        }
        ElementaryType::FixedKeyword(fixed_keyword) => {
            visitor.visit_fixed_keyword(fixed_keyword);
        }
        ElementaryType::UfixedKeyword(ufixed_keyword) => {
            visitor.visit_ufixed_keyword(ufixed_keyword);
        }
    }
    visitor.leave_elementary_type(node);
}

pub fn accept_equality_expression_operator<'a>(
    node: &EqualityExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_equality_expression_operator(node) {
        return;
    }
    match node {
        EqualityExpressionOperator::BangEqual(_) => {}
        EqualityExpressionOperator::EqualEqual(_) => {}
    }
    visitor.leave_equality_expression_operator(node);
}

pub fn accept_experimental_feature<'a>(node: &ExperimentalFeature, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_experimental_feature(node) {
        return;
    }
    match node {
        ExperimentalFeature::ABIEncoderV2 => {}
        ExperimentalFeature::SMTChecker => {}
        ExperimentalFeature::Solidity => {}
        ExperimentalFeature::Unrecognized => {}
    }
    visitor.leave_experimental_feature(node);
}

pub fn accept_expression<'a>(node: &Expression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_expression(node) {
        return;
    }
    match node {
        Expression::AssignmentExpression(assignment_expression) => {
            accept_assignment_expression(assignment_expression, visitor);
        }
        Expression::ConditionalExpression(conditional_expression) => {
            accept_conditional_expression(conditional_expression, visitor);
        }
        Expression::OrExpression(or_expression) => {
            accept_or_expression(or_expression, visitor);
        }
        Expression::AndExpression(and_expression) => {
            accept_and_expression(and_expression, visitor);
        }
        Expression::EqualityExpression(equality_expression) => {
            accept_equality_expression(equality_expression, visitor);
        }
        Expression::InequalityExpression(inequality_expression) => {
            accept_inequality_expression(inequality_expression, visitor);
        }
        Expression::BitwiseOrExpression(bitwise_or_expression) => {
            accept_bitwise_or_expression(bitwise_or_expression, visitor);
        }
        Expression::BitwiseXorExpression(bitwise_xor_expression) => {
            accept_bitwise_xor_expression(bitwise_xor_expression, visitor);
        }
        Expression::BitwiseAndExpression(bitwise_and_expression) => {
            accept_bitwise_and_expression(bitwise_and_expression, visitor);
        }
        Expression::ShiftExpression(shift_expression) => {
            accept_shift_expression(shift_expression, visitor);
        }
        Expression::AdditiveExpression(additive_expression) => {
            accept_additive_expression(additive_expression, visitor);
        }
        Expression::MultiplicativeExpression(multiplicative_expression) => {
            accept_multiplicative_expression(multiplicative_expression, visitor);
        }
        Expression::ExponentiationExpression(exponentiation_expression) => {
            accept_exponentiation_expression(exponentiation_expression, visitor);
        }
        Expression::PostfixExpression(postfix_expression) => {
            accept_postfix_expression(postfix_expression, visitor);
        }
        Expression::PrefixExpression(prefix_expression) => {
            accept_prefix_expression(prefix_expression, visitor);
        }
        Expression::FunctionCallExpression(function_call_expression) => {
            accept_function_call_expression(function_call_expression, visitor);
        }
        Expression::CallOptionsExpression(call_options_expression) => {
            accept_call_options_expression(call_options_expression, visitor);
        }
        Expression::MemberAccessExpression(member_access_expression) => {
            accept_member_access_expression(member_access_expression, visitor);
        }
        Expression::IndexAccessExpression(index_access_expression) => {
            accept_index_access_expression(index_access_expression, visitor);
        }
        Expression::NewExpression(new_expression) => {
            accept_new_expression(new_expression, visitor);
        }
        Expression::TupleExpression(tuple_expression) => {
            accept_tuple_expression(tuple_expression, visitor);
        }
        Expression::TypeExpression(type_expression) => {
            accept_type_expression(type_expression, visitor);
        }
        Expression::ArrayExpression(array_expression) => {
            accept_array_expression(array_expression, visitor);
        }
        Expression::HexNumberExpression(hex_number_expression) => {
            accept_hex_number_expression(hex_number_expression, visitor);
        }
        Expression::DecimalNumberExpression(decimal_number_expression) => {
            accept_decimal_number_expression(decimal_number_expression, visitor);
        }
        Expression::StringExpression(string_expression) => {
            accept_string_expression(string_expression, visitor);
        }
        Expression::ElementaryType(elementary_type) => {
            accept_elementary_type(elementary_type, visitor);
        }
        Expression::PayableKeyword(_) => {}
        Expression::ThisKeyword(_) => {}
        Expression::SuperKeyword(_) => {}
        Expression::TrueKeyword(_) => {}
        Expression::FalseKeyword(_) => {}
        Expression::Identifier(identifier) => {
            visitor.visit_identifier(identifier);
        }
    }
    visitor.leave_expression(node);
}

pub fn accept_for_statement_condition<'a>(
    node: &ForStatementCondition<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_for_statement_condition(node) {
        return;
    }
    match node {
        ForStatementCondition::ExpressionStatement(expression_statement) => {
            accept_expression_statement(expression_statement, visitor);
        }
        ForStatementCondition::Semicolon(_) => {}
    }
    visitor.leave_for_statement_condition(node);
}

pub fn accept_for_statement_initialization<'a>(
    node: &ForStatementInitialization<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_for_statement_initialization(node) {
        return;
    }
    match node {
        ForStatementInitialization::VariableDeclarationStatement(
            variable_declaration_statement,
        ) => {
            accept_variable_declaration_statement(variable_declaration_statement, visitor);
        }
        ForStatementInitialization::ExpressionStatement(expression_statement) => {
            accept_expression_statement(expression_statement, visitor);
        }
        ForStatementInitialization::Semicolon(_) => {}
    }
    visitor.leave_for_statement_initialization(node);
}

pub fn accept_function_kind<'a>(node: &FunctionKind, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_function_kind(node) {
        return;
    }
    match node {
        FunctionKind::Regular => {}
        FunctionKind::Constructor => {}
        FunctionKind::Fallback => {}
        FunctionKind::Receive => {}
    }
    visitor.leave_function_kind(node);
}

pub fn accept_function_mutability<'a>(node: &FunctionMutability, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_function_mutability(node) {
        return;
    }
    match node {
        FunctionMutability::Pure => {}
        FunctionMutability::View => {}
        FunctionMutability::NonPayable => {}
        FunctionMutability::Payable => {}
    }
    visitor.leave_function_mutability(node);
}

pub fn accept_function_visibility<'a>(node: &FunctionVisibility, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_function_visibility(node) {
        return;
    }
    match node {
        FunctionVisibility::Public => {}
        FunctionVisibility::Private => {}
        FunctionVisibility::Internal => {}
        FunctionVisibility::External => {}
    }
    visitor.leave_function_visibility(node);
}

pub fn accept_import_clause<'a>(node: &ImportClause<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_import_clause(node) {
        return;
    }
    match node {
        ImportClause::PathImport(path_import) => {
            accept_path_import(path_import, visitor);
        }
        ImportClause::ImportDeconstruction(import_deconstruction) => {
            accept_import_deconstruction(import_deconstruction, visitor);
        }
    }
    visitor.leave_import_clause(node);
}

pub fn accept_inequality_expression_operator<'a>(
    node: &InequalityExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_inequality_expression_operator(node) {
        return;
    }
    match node {
        InequalityExpressionOperator::GreaterThan(_) => {}
        InequalityExpressionOperator::GreaterThanEqual(_) => {}
        InequalityExpressionOperator::LessThan(_) => {}
        InequalityExpressionOperator::LessThanEqual(_) => {}
    }
    visitor.leave_inequality_expression_operator(node);
}

pub fn accept_multiplicative_expression_operator<'a>(
    node: &MultiplicativeExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_multiplicative_expression_operator(node) {
        return;
    }
    match node {
        MultiplicativeExpressionOperator::Asterisk(_) => {}
        MultiplicativeExpressionOperator::Percent(_) => {}
        MultiplicativeExpressionOperator::Slash(_) => {}
    }
    visitor.leave_multiplicative_expression_operator(node);
}

pub fn accept_number_unit<'a>(node: &NumberUnit<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_number_unit(node) {
        return;
    }
    match node {
        NumberUnit::WeiKeyword(_) => {}
        NumberUnit::GweiKeyword(_) => {}
        NumberUnit::EtherKeyword(_) => {}
        NumberUnit::SecondsKeyword(_) => {}
        NumberUnit::MinutesKeyword(_) => {}
        NumberUnit::HoursKeyword(_) => {}
        NumberUnit::DaysKeyword(_) => {}
        NumberUnit::WeeksKeyword(_) => {}
    }
    visitor.leave_number_unit(node);
}

pub fn accept_postfix_expression_operator<'a>(
    node: &PostfixExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_postfix_expression_operator(node) {
        return;
    }
    match node {
        PostfixExpressionOperator::MinusMinus(_) => {}
        PostfixExpressionOperator::PlusPlus(_) => {}
    }
    visitor.leave_postfix_expression_operator(node);
}

pub fn accept_pragma<'a>(node: &Pragma<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_pragma(node) {
        return;
    }
    match node {
        Pragma::VersionPragma(version_pragma) => {
            accept_version_pragma(version_pragma, visitor);
        }
        Pragma::AbicoderPragma(abicoder_pragma) => {
            accept_abicoder_pragma(abicoder_pragma, visitor);
        }
        Pragma::ExperimentalPragma(experimental_pragma) => {
            accept_experimental_pragma(experimental_pragma, visitor);
        }
    }
    visitor.leave_pragma(node);
}

pub fn accept_prefix_expression_operator<'a>(
    node: &PrefixExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_prefix_expression_operator(node) {
        return;
    }
    match node {
        PrefixExpressionOperator::Bang(_) => {}
        PrefixExpressionOperator::DeleteKeyword(_) => {}
        PrefixExpressionOperator::Minus(_) => {}
        PrefixExpressionOperator::MinusMinus(_) => {}
        PrefixExpressionOperator::PlusPlus(_) => {}
        PrefixExpressionOperator::Tilde(_) => {}
    }
    visitor.leave_prefix_expression_operator(node);
}

pub fn accept_shift_expression_operator<'a>(
    node: &ShiftExpressionOperator<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_shift_expression_operator(node) {
        return;
    }
    match node {
        ShiftExpressionOperator::GreaterThanGreaterThan(_) => {}
        ShiftExpressionOperator::GreaterThanGreaterThanGreaterThan(_) => {}
        ShiftExpressionOperator::LessThanLessThan(_) => {}
    }
    visitor.leave_shift_expression_operator(node);
}

pub fn accept_source_unit_member<'a>(node: &SourceUnitMember<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_source_unit_member(node) {
        return;
    }
    match node {
        SourceUnitMember::PragmaDirective(pragma_directive) => {
            accept_pragma_directive(pragma_directive, visitor);
        }
        SourceUnitMember::ImportClause(import_clause) => {
            accept_import_clause(import_clause, visitor);
        }
        SourceUnitMember::ContractDefinition(contract_definition) => {
            accept_contract_definition(contract_definition, visitor);
        }
        SourceUnitMember::InterfaceDefinition(interface_definition) => {
            accept_interface_definition(interface_definition, visitor);
        }
        SourceUnitMember::LibraryDefinition(library_definition) => {
            accept_library_definition(library_definition, visitor);
        }
        SourceUnitMember::StructDefinition(struct_definition) => {
            accept_struct_definition(struct_definition, visitor);
        }
        SourceUnitMember::EnumDefinition(enum_definition) => {
            accept_enum_definition(enum_definition, visitor);
        }
        SourceUnitMember::FunctionDefinition(function_definition) => {
            accept_function_definition(function_definition, visitor);
        }
        SourceUnitMember::ErrorDefinition(error_definition) => {
            accept_error_definition(error_definition, visitor);
        }
        SourceUnitMember::UserDefinedValueTypeDefinition(user_defined_value_type_definition) => {
            accept_user_defined_value_type_definition(user_defined_value_type_definition, visitor);
        }
        SourceUnitMember::UsingDirective(using_directive) => {
            accept_using_directive(using_directive, visitor);
        }
        SourceUnitMember::EventDefinition(event_definition) => {
            accept_event_definition(event_definition, visitor);
        }
        SourceUnitMember::ConstantDefinition(constant_definition) => {
            accept_constant_definition(constant_definition, visitor);
        }
    }
    visitor.leave_source_unit_member(node);
}

pub fn accept_state_variable_mutability<'a>(
    node: &StateVariableMutability,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_state_variable_mutability(node) {
        return;
    }
    match node {
        StateVariableMutability::Mutable => {}
        StateVariableMutability::Constant => {}
        StateVariableMutability::Immutable => {}
        StateVariableMutability::Transient => {}
    }
    visitor.leave_state_variable_mutability(node);
}

pub fn accept_state_variable_visibility<'a>(
    node: &StateVariableVisibility,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_state_variable_visibility(node) {
        return;
    }
    match node {
        StateVariableVisibility::Public => {}
        StateVariableVisibility::Private => {}
        StateVariableVisibility::Internal => {}
    }
    visitor.leave_state_variable_visibility(node);
}

pub fn accept_statement<'a>(node: &Statement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_statement(node) {
        return;
    }
    match node {
        Statement::IfStatement(if_statement) => {
            accept_if_statement(if_statement, visitor);
        }
        Statement::ForStatement(for_statement) => {
            accept_for_statement(for_statement, visitor);
        }
        Statement::WhileStatement(while_statement) => {
            accept_while_statement(while_statement, visitor);
        }
        Statement::DoWhileStatement(do_while_statement) => {
            accept_do_while_statement(do_while_statement, visitor);
        }
        Statement::ContinueStatement(continue_statement) => {
            accept_continue_statement(continue_statement, visitor);
        }
        Statement::BreakStatement(break_statement) => {
            accept_break_statement(break_statement, visitor);
        }
        Statement::ReturnStatement(return_statement) => {
            accept_return_statement(return_statement, visitor);
        }
        Statement::EmitStatement(emit_statement) => {
            accept_emit_statement(emit_statement, visitor);
        }
        Statement::TryStatement(try_statement) => {
            accept_try_statement(try_statement, visitor);
        }
        Statement::RevertStatement(revert_statement) => {
            accept_revert_statement(revert_statement, visitor);
        }
        Statement::AssemblyStatement(assembly_statement) => {
            accept_assembly_statement(assembly_statement, visitor);
        }
        Statement::Block(block) => {
            accept_block(block, visitor);
        }
        Statement::UncheckedBlock(unchecked_block) => {
            accept_unchecked_block(unchecked_block, visitor);
        }
        Statement::VariableDeclarationStatement(variable_declaration_statement) => {
            accept_variable_declaration_statement(variable_declaration_statement, visitor);
        }
        Statement::ExpressionStatement(expression_statement) => {
            accept_expression_statement(expression_statement, visitor);
        }
    }
    visitor.leave_statement(node);
}

pub fn accept_storage_location<'a>(node: &StorageLocation<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_storage_location(node) {
        return;
    }
    match node {
        StorageLocation::MemoryKeyword(_) => {}
        StorageLocation::StorageKeyword(_) => {}
        StorageLocation::CallDataKeyword(_) => {}
    }
    visitor.leave_storage_location(node);
}

pub fn accept_string_expression<'a>(node: &StringExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_string_expression(node) {
        return;
    }
    match node {
        StringExpression::StringLiterals(string_literals) => {
            accept_string_literals(string_literals, visitor);
        }
        StringExpression::HexStringLiterals(hex_string_literals) => {
            accept_hex_string_literals(hex_string_literals, visitor);
        }
        StringExpression::UnicodeStringLiterals(unicode_string_literals) => {
            accept_unicode_string_literals(unicode_string_literals, visitor);
        }
    }
    visitor.leave_string_expression(node);
}

pub fn accept_type_name<'a>(node: &TypeName<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_type_name(node) {
        return;
    }
    match node {
        TypeName::ArrayTypeName(array_type_name) => {
            accept_array_type_name(array_type_name, visitor);
        }
        TypeName::FunctionType(function_type) => {
            accept_function_type(function_type, visitor);
        }
        TypeName::MappingType(mapping_type) => {
            accept_mapping_type(mapping_type, visitor);
        }
        TypeName::ElementaryType(elementary_type) => {
            accept_elementary_type(elementary_type, visitor);
        }
        TypeName::IdentifierPath(identifier_path) => {
            accept_identifier_path(identifier_path, visitor);
        }
    }
    visitor.leave_type_name(node);
}

pub fn accept_using_clause<'a>(node: &UsingClause<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_using_clause(node) {
        return;
    }
    match node {
        UsingClause::IdentifierPath(identifier_path) => {
            accept_identifier_path(identifier_path, visitor);
        }
        UsingClause::UsingDeconstruction(using_deconstruction) => {
            accept_using_deconstruction(using_deconstruction, visitor);
        }
    }
    visitor.leave_using_clause(node);
}

pub fn accept_using_operator<'a>(node: &UsingOperator<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_using_operator(node) {
        return;
    }
    match node {
        UsingOperator::Ampersand(_) => {}
        UsingOperator::Asterisk(_) => {}
        UsingOperator::BangEqual(_) => {}
        UsingOperator::Bar(_) => {}
        UsingOperator::Caret(_) => {}
        UsingOperator::EqualEqual(_) => {}
        UsingOperator::GreaterThan(_) => {}
        UsingOperator::GreaterThanEqual(_) => {}
        UsingOperator::LessThan(_) => {}
        UsingOperator::LessThanEqual(_) => {}
        UsingOperator::Minus(_) => {}
        UsingOperator::Percent(_) => {}
        UsingOperator::Plus(_) => {}
        UsingOperator::Slash(_) => {}
        UsingOperator::Tilde(_) => {}
    }
    visitor.leave_using_operator(node);
}

pub fn accept_using_target<'a>(node: &UsingTarget<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_using_target(node) {
        return;
    }
    match node {
        UsingTarget::TypeName(type_name) => {
            accept_type_name(type_name, visitor);
        }
        UsingTarget::Asterisk(_) => {}
    }
    visitor.leave_using_target(node);
}

pub fn accept_variable_declaration_target<'a>(
    node: &VariableDeclarationTarget<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_variable_declaration_target(node) {
        return;
    }
    match node {
        VariableDeclarationTarget::SingleTypedDeclaration(single_typed_declaration) => {
            accept_single_typed_declaration(single_typed_declaration, visitor);
        }
        VariableDeclarationTarget::MultiTypedDeclaration(multi_typed_declaration) => {
            accept_multi_typed_declaration(multi_typed_declaration, visitor);
        }
    }
    visitor.leave_variable_declaration_target(node);
}

pub fn accept_version_pragma_component<'a>(
    node: &VersionPragmaComponent,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_component(node) {
        return;
    }
    match node {
        VersionPragmaComponent::Wildcard => {}
        VersionPragmaComponent::Unrecognized => {}
        VersionPragmaComponent::Number(_) => {}
    }
    visitor.leave_version_pragma_component(node);
}

pub fn accept_version_pragma_operator<'a>(
    node: &VersionPragmaOperator,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_operator(node) {
        return;
    }
    match node {
        VersionPragmaOperator::Caret => {}
        VersionPragmaOperator::Tilde => {}
        VersionPragmaOperator::Equal => {}
        VersionPragmaOperator::LessThan => {}
        VersionPragmaOperator::LessThanEqual => {}
        VersionPragmaOperator::GreaterThan => {}
        VersionPragmaOperator::GreaterThanEqual => {}
    }
    visitor.leave_version_pragma_operator(node);
}

pub fn accept_yul_expression<'a>(node: &YulExpression<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_expression(node) {
        return;
    }
    match node {
        YulExpression::YulFunctionCallExpression(yul_function_call_expression) => {
            accept_yul_function_call_expression(yul_function_call_expression, visitor);
        }
        YulExpression::YulLiteral(yul_literal) => {
            accept_yul_literal(yul_literal, visitor);
        }
        YulExpression::YulPath(yul_path) => {
            accept_yul_path(yul_path, visitor);
        }
    }
    visitor.leave_yul_expression(node);
}

pub fn accept_yul_literal<'a>(node: &YulLiteral<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_literal(node) {
        return;
    }
    match node {
        YulLiteral::TrueKeyword(_) => {}
        YulLiteral::FalseKeyword(_) => {}
        YulLiteral::DecimalLiteral(decimal_literal) => {
            visitor.visit_decimal_literal(decimal_literal);
        }
        YulLiteral::HexLiteral(hex_literal) => {
            visitor.visit_hex_literal(hex_literal);
        }
        YulLiteral::HexStringLiteral(hex_string_literal) => {
            visitor.visit_hex_string_literal(hex_string_literal);
        }
        YulLiteral::StringLiteral(string_literal) => {
            visitor.visit_string_literal(string_literal);
        }
    }
    visitor.leave_yul_literal(node);
}

pub fn accept_yul_statement<'a>(node: &YulStatement<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_statement(node) {
        return;
    }
    match node {
        YulStatement::YulBlock(yul_block) => {
            accept_yul_block(yul_block, visitor);
        }
        YulStatement::YulFunctionDefinition(yul_function_definition) => {
            accept_yul_function_definition(yul_function_definition, visitor);
        }
        YulStatement::YulIfStatement(yul_if_statement) => {
            accept_yul_if_statement(yul_if_statement, visitor);
        }
        YulStatement::YulForStatement(yul_for_statement) => {
            accept_yul_for_statement(yul_for_statement, visitor);
        }
        YulStatement::YulSwitchStatement(yul_switch_statement) => {
            accept_yul_switch_statement(yul_switch_statement, visitor);
        }
        YulStatement::YulLeaveStatement(yul_leave_statement) => {
            accept_yul_leave_statement(yul_leave_statement, visitor);
        }
        YulStatement::YulBreakStatement(yul_break_statement) => {
            accept_yul_break_statement(yul_break_statement, visitor);
        }
        YulStatement::YulContinueStatement(yul_continue_statement) => {
            accept_yul_continue_statement(yul_continue_statement, visitor);
        }
        YulStatement::YulVariableAssignmentStatement(yul_variable_assignment_statement) => {
            accept_yul_variable_assignment_statement(yul_variable_assignment_statement, visitor);
        }
        YulStatement::YulVariableDeclarationStatement(yul_variable_declaration_statement) => {
            accept_yul_variable_declaration_statement(yul_variable_declaration_statement, visitor);
        }
        YulStatement::YulExpression(yul_expression) => {
            accept_yul_expression(yul_expression, visitor);
        }
    }
    visitor.leave_yul_statement(node);
}

//
// Repeated & Separated
//

#[inline]
fn accept_array_values<'a>(items: &ArrayValues<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_array_values(items) {
        return;
    }
    for item in items.iter() {
        accept_expression(&item, visitor);
    }
    visitor.leave_array_values(items);
}

#[inline]
fn accept_call_options<'a>(items: &CallOptions<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_call_options(items) {
        return;
    }
    for item in items.iter() {
        accept_named_argument(&item, visitor);
    }
    visitor.leave_call_options(items);
}

#[inline]
fn accept_catch_clauses<'a>(items: &CatchClauses<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_catch_clauses(items) {
        return;
    }
    for item in items.iter() {
        accept_catch_clause(&item, visitor);
    }
    visitor.leave_catch_clauses(items);
}

#[inline]
fn accept_contract_members<'a>(items: &ContractMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_contract_members(items) {
        return;
    }
    for item in items.iter() {
        accept_contract_member(&item, visitor);
    }
    visitor.leave_contract_members(items);
}

#[inline]
fn accept_enum_members<'a>(items: &EnumMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_enum_members(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_identifier(&item);
    }
    visitor.leave_enum_members(items);
}

#[inline]
fn accept_hex_string_literals<'a>(items: &HexStringLiterals<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_hex_string_literals(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_hex_string_literal(&item);
    }
    visitor.leave_hex_string_literals(items);
}

#[inline]
fn accept_identifier_path<'a>(items: &IdentifierPath<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_identifier_path(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_identifier(&item);
    }
    visitor.leave_identifier_path(items);
}

#[inline]
fn accept_import_deconstruction_symbols<'a>(
    items: &ImportDeconstructionSymbols<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_import_deconstruction_symbols(items) {
        return;
    }
    for item in items.iter() {
        accept_import_deconstruction_symbol(&item, visitor);
    }
    visitor.leave_import_deconstruction_symbols(items);
}

#[inline]
fn accept_inheritance_types<'a>(items: &InheritanceTypes<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_inheritance_types(items) {
        return;
    }
    for item in items.iter() {
        accept_inheritance_type(&item, visitor);
    }
    visitor.leave_inheritance_types(items);
}

#[inline]
fn accept_interface_members<'a>(items: &InterfaceMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_interface_members(items) {
        return;
    }
    for item in items.iter() {
        accept_contract_member(&item, visitor);
    }
    visitor.leave_interface_members(items);
}

#[inline]
fn accept_library_members<'a>(items: &LibraryMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_library_members(items) {
        return;
    }
    for item in items.iter() {
        accept_contract_member(&item, visitor);
    }
    visitor.leave_library_members(items);
}

#[inline]
fn accept_modifier_invocations<'a>(
    items: &ModifierInvocations<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_modifier_invocations(items) {
        return;
    }
    for item in items.iter() {
        accept_modifier_invocation(&item, visitor);
    }
    visitor.leave_modifier_invocations(items);
}

#[inline]
fn accept_multi_typed_declaration_elements<'a>(
    items: &MultiTypedDeclarationElements<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_multi_typed_declaration_elements(items) {
        return;
    }
    for item in items.iter() {
        accept_multi_typed_declaration_element(&item, visitor);
    }
    visitor.leave_multi_typed_declaration_elements(items);
}

#[inline]
fn accept_named_arguments<'a>(items: &NamedArguments<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_named_arguments(items) {
        return;
    }
    for item in items.iter() {
        accept_named_argument(&item, visitor);
    }
    visitor.leave_named_arguments(items);
}

#[inline]
fn accept_override_paths<'a>(items: &OverridePaths<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_override_paths(items) {
        return;
    }
    for item in items.iter() {
        accept_identifier_path(&item, visitor);
    }
    visitor.leave_override_paths(items);
}

#[inline]
fn accept_parameters<'a>(items: &Parameters<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_parameters(items) {
        return;
    }
    for item in items.iter() {
        accept_parameter(&item, visitor);
    }
    visitor.leave_parameters(items);
}

#[inline]
fn accept_positional_arguments<'a>(
    items: &PositionalArguments<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_positional_arguments(items) {
        return;
    }
    for item in items.iter() {
        accept_expression(&item, visitor);
    }
    visitor.leave_positional_arguments(items);
}

#[inline]
fn accept_source_unit_members<'a>(items: &SourceUnitMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_source_unit_members(items) {
        return;
    }
    for item in items.iter() {
        accept_source_unit_member(&item, visitor);
    }
    visitor.leave_source_unit_members(items);
}

#[inline]
fn accept_statements<'a>(items: &Statements<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_statements(items) {
        return;
    }
    for item in items.iter() {
        accept_statement(&item, visitor);
    }
    visitor.leave_statements(items);
}

#[inline]
fn accept_string_literals<'a>(items: &StringLiterals<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_string_literals(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_string_literal(&item);
    }
    visitor.leave_string_literals(items);
}

#[inline]
fn accept_struct_members<'a>(items: &StructMembers<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_struct_members(items) {
        return;
    }
    for item in items.iter() {
        accept_struct_member(&item, visitor);
    }
    visitor.leave_struct_members(items);
}

#[inline]
fn accept_tuple_values<'a>(items: &TupleValues<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_tuple_values(items) {
        return;
    }
    for item in items.iter() {
        accept_tuple_value(&item, visitor);
    }
    visitor.leave_tuple_values(items);
}

#[inline]
fn accept_unicode_string_literals<'a>(
    items: &UnicodeStringLiterals<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_unicode_string_literals(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_unicode_string_literal(&item);
    }
    visitor.leave_unicode_string_literals(items);
}

#[inline]
fn accept_using_deconstruction_symbols<'a>(
    items: &UsingDeconstructionSymbols<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_using_deconstruction_symbols(items) {
        return;
    }
    for item in items.iter() {
        accept_using_deconstruction_symbol(&item, visitor);
    }
    visitor.leave_using_deconstruction_symbols(items);
}

#[inline]
fn accept_version_pragma_expression_set<'a>(
    items: &VersionPragmaExpressionSet<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_expression_set(items) {
        return;
    }
    for item in items.iter() {
        accept_version_pragma_comparator(&item, visitor);
    }
    visitor.leave_version_pragma_expression_set(items);
}

#[inline]
fn accept_version_pragma_expression_sets<'a>(
    items: &VersionPragmaExpressionSets<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_expression_sets(items) {
        return;
    }
    for item in items.iter() {
        accept_version_pragma_expression_set(&item, visitor);
    }
    visitor.leave_version_pragma_expression_sets(items);
}

#[inline]
fn accept_version_pragma_specifier<'a>(
    items: &VersionPragmaSpecifier<'a>,
    visitor: &mut impl Visitor<'a>,
) {
    if !visitor.enter_version_pragma_specifier(items) {
        return;
    }
    for item in items.iter() {
        accept_version_pragma_component(&item, visitor);
    }
    visitor.leave_version_pragma_specifier(items);
}

#[inline]
fn accept_yul_arguments<'a>(items: &YulArguments<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_arguments(items) {
        return;
    }
    for item in items.iter() {
        accept_yul_expression(&item, visitor);
    }
    visitor.leave_yul_arguments(items);
}

#[inline]
fn accept_yul_parameters<'a>(items: &YulParameters<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_parameters(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_identifier(&item);
    }
    visitor.leave_yul_parameters(items);
}

#[inline]
fn accept_yul_path<'a>(items: &YulPath<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_path(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_identifier(&item);
    }
    visitor.leave_yul_path(items);
}

#[inline]
fn accept_yul_paths<'a>(items: &YulPaths<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_paths(items) {
        return;
    }
    for item in items.iter() {
        accept_yul_path(&item, visitor);
    }
    visitor.leave_yul_paths(items);
}

#[inline]
fn accept_yul_statements<'a>(items: &YulStatements<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_statements(items) {
        return;
    }
    for item in items.iter() {
        accept_yul_statement(&item, visitor);
    }
    visitor.leave_yul_statements(items);
}

#[inline]
fn accept_yul_value_cases<'a>(items: &YulValueCases<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_value_cases(items) {
        return;
    }
    for item in items.iter() {
        accept_yul_value_case(&item, visitor);
    }
    visitor.leave_yul_value_cases(items);
}

#[inline]
fn accept_yul_variable_names<'a>(items: &YulVariableNames<'a>, visitor: &mut impl Visitor<'a>) {
    if !visitor.enter_yul_variable_names(items) {
        return;
    }
    for item in items.iter() {
        visitor.visit_identifier(&item);
    }
    visitor.leave_yul_variable_names(items);
}
