// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

#![allow(unused)]
use std::ops::Range;

use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_semantic::context::SemanticContext;

use super::types::Type;

//
// Sequences
//

pub type AbicoderPragma<'a> = AbicoderPragmaStruct<'a>;

#[derive(Clone, Copy)]
pub struct AbicoderPragmaStruct<'a> {
    ir_node: &'a ir::AbicoderPragma,
    semantic: &'a SemanticContext,
}

impl<'a> AbicoderPragmaStruct<'a> {
    pub fn create(ir_node: &'a ir::AbicoderPragma, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AbicoderPragma {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn version(&self) -> AbicoderVersion {
        AbicoderVersion::create(&self.ir_node.version, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AdditiveExpression<'a> = AdditiveExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct AdditiveExpressionStruct<'a> {
    ir_node: &'a ir::AdditiveExpression,
    semantic: &'a SemanticContext,
}

impl<'a> AdditiveExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::AdditiveExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AdditiveExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> AdditiveExpressionOperator<'a> {
        AdditiveExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AddressType<'a> = AddressTypeStruct<'a>;

#[derive(Clone, Copy)]
pub struct AddressTypeStruct<'a> {
    ir_node: &'a ir::AddressType,
    semantic: &'a SemanticContext,
}

impl<'a> AddressTypeStruct<'a> {
    pub fn create(ir_node: &'a ir::AddressType, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AddressType {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn is_payable(&self) -> bool {
        self.ir_node.is_payable
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AndExpression<'a> = AndExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct AndExpressionStruct<'a> {
    ir_node: &'a ir::AndExpression,
    semantic: &'a SemanticContext,
}

impl<'a> AndExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::AndExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AndExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ArrayExpression<'a> = ArrayExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ArrayExpressionStruct<'a> {
    ir_node: &'a ir::ArrayExpression,
    semantic: &'a SemanticContext,
}

impl<'a> ArrayExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::ArrayExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ArrayExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn items(&self) -> ArrayValues<'a> {
        ArrayValues::create(&self.ir_node.items, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ArrayTypeName<'a> = ArrayTypeNameStruct<'a>;

#[derive(Clone, Copy)]
pub struct ArrayTypeNameStruct<'a> {
    ir_node: &'a ir::ArrayTypeName,
    semantic: &'a SemanticContext,
}

impl<'a> ArrayTypeNameStruct<'a> {
    pub fn create(ir_node: &'a ir::ArrayTypeName, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ArrayTypeName {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.operand, self.semantic)
    }

    pub fn index(&self) -> Option<Expression<'a>> {
        self.ir_node
            .index
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AssemblyStatement<'a> = AssemblyStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct AssemblyStatementStruct<'a> {
    ir_node: &'a ir::AssemblyStatement,
    semantic: &'a SemanticContext,
}

impl<'a> AssemblyStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::AssemblyStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AssemblyStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn is_memory_safe(&self) -> bool {
        self.ir_node.is_memory_safe
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AssignmentExpression<'a> = AssignmentExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct AssignmentExpressionStruct<'a> {
    ir_node: &'a ir::AssignmentExpression,
    semantic: &'a SemanticContext,
}

impl<'a> AssignmentExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::AssignmentExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AssignmentExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> AssignmentExpressionOperator<'a> {
        AssignmentExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BitwiseAndExpression<'a> = BitwiseAndExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct BitwiseAndExpressionStruct<'a> {
    ir_node: &'a ir::BitwiseAndExpression,
    semantic: &'a SemanticContext,
}

impl<'a> BitwiseAndExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::BitwiseAndExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BitwiseAndExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BitwiseOrExpression<'a> = BitwiseOrExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct BitwiseOrExpressionStruct<'a> {
    ir_node: &'a ir::BitwiseOrExpression,
    semantic: &'a SemanticContext,
}

impl<'a> BitwiseOrExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::BitwiseOrExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BitwiseOrExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BitwiseXorExpression<'a> = BitwiseXorExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct BitwiseXorExpressionStruct<'a> {
    ir_node: &'a ir::BitwiseXorExpression,
    semantic: &'a SemanticContext,
}

impl<'a> BitwiseXorExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::BitwiseXorExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BitwiseXorExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Block<'a> = BlockStruct<'a>;

#[derive(Clone, Copy)]
pub struct BlockStruct<'a> {
    ir_node: &'a ir::Block,
    semantic: &'a SemanticContext,
}

impl<'a> BlockStruct<'a> {
    pub fn create(ir_node: &'a ir::Block, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Block {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn statements(&self) -> Statements<'a> {
        Statements::create(&self.ir_node.statements, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BreakStatement<'a> = BreakStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct BreakStatementStruct<'a> {
    ir_node: &'a ir::BreakStatement,
    semantic: &'a SemanticContext,
}

impl<'a> BreakStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::BreakStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BreakStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type CallOptionsExpression<'a> = CallOptionsExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct CallOptionsExpressionStruct<'a> {
    ir_node: &'a ir::CallOptionsExpression,
    semantic: &'a SemanticContext,
}

impl<'a> CallOptionsExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::CallOptionsExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::CallOptionsExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn options(&self) -> CallOptions<'a> {
        CallOptions::create(&self.ir_node.options, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type CatchClause<'a> = CatchClauseStruct<'a>;

#[derive(Clone, Copy)]
pub struct CatchClauseStruct<'a> {
    ir_node: &'a ir::CatchClause,
    semantic: &'a SemanticContext,
}

impl<'a> CatchClauseStruct<'a> {
    pub fn create(ir_node: &'a ir::CatchClause, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::CatchClause {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn kind(&self) -> CatchClauseKind {
        CatchClauseKind::create(&self.ir_node.kind, self.semantic)
    }

    pub fn parameters(&self) -> Option<Parameters<'a>> {
        self.ir_node
            .parameters
            .as_ref()
            .map(|ir_node| Parameters::create(ir_node, self.semantic))
    }

    pub fn body(&self) -> Block<'a> {
        Block::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ConditionalExpression<'a> = ConditionalExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ConditionalExpressionStruct<'a> {
    ir_node: &'a ir::ConditionalExpression,
    semantic: &'a SemanticContext,
}

impl<'a> ConditionalExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::ConditionalExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ConditionalExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn true_expression(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.true_expression, self.semantic)
    }

    pub fn false_expression(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.false_expression, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ConstantDefinition<'a> = ConstantDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ConstantDefinitionStruct<'a> {
    ir_node: &'a ir::ConstantDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> ConstantDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::ConstantDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ConstantDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn visibility(&self) -> Option<StateVariableVisibility> {
        self.ir_node
            .visibility
            .as_ref()
            .map(|ir_node| StateVariableVisibility::create(ir_node, self.semantic))
    }

    pub fn value(&self) -> Option<Expression<'a>> {
        self.ir_node
            .value
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ContinueStatement<'a> = ContinueStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct ContinueStatementStruct<'a> {
    ir_node: &'a ir::ContinueStatement,
    semantic: &'a SemanticContext,
}

impl<'a> ContinueStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::ContinueStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ContinueStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ContractDefinition<'a> = ContractDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ContractDefinitionStruct<'a> {
    ir_node: &'a ir::ContractDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> ContractDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::ContractDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ContractDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn is_abstract(&self) -> bool {
        self.ir_node.is_abstract
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn inheritance_types(&self) -> InheritanceTypes<'a> {
        InheritanceTypes::create(&self.ir_node.inheritance_types, self.semantic)
    }

    pub fn storage_layout(&self) -> Option<Expression<'a>> {
        self.ir_node
            .storage_layout
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn members(&self) -> ContractMembers<'a> {
        ContractMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type DecimalNumberExpression<'a> = DecimalNumberExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct DecimalNumberExpressionStruct<'a> {
    ir_node: &'a ir::DecimalNumberExpression,
    semantic: &'a SemanticContext,
}

impl<'a> DecimalNumberExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::DecimalNumberExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::DecimalNumberExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn literal(&self) -> DecimalLiteral<'a> {
        DecimalLiteral::create(&self.ir_node.literal, self.semantic)
    }

    pub fn unit(&self) -> Option<NumberUnit<'a>> {
        self.ir_node
            .unit
            .as_ref()
            .map(|ir_node| NumberUnit::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type DoWhileStatement<'a> = DoWhileStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct DoWhileStatementStruct<'a> {
    ir_node: &'a ir::DoWhileStatement,
    semantic: &'a SemanticContext,
}

impl<'a> DoWhileStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::DoWhileStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::DoWhileStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn body(&self) -> Statement<'a> {
        Statement::create(&self.ir_node.body, self.semantic)
    }

    pub fn condition(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.condition, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EmitStatement<'a> = EmitStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct EmitStatementStruct<'a> {
    ir_node: &'a ir::EmitStatement,
    semantic: &'a SemanticContext,
}

impl<'a> EmitStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::EmitStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EmitStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn event(&self) -> IdentifierPath<'a> {
        IdentifierPath::create(&self.ir_node.event, self.semantic)
    }

    pub fn arguments(&self) -> ArgumentsDeclaration<'a> {
        ArgumentsDeclaration::create(&self.ir_node.arguments, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EnumDefinition<'a> = EnumDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct EnumDefinitionStruct<'a> {
    ir_node: &'a ir::EnumDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> EnumDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::EnumDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EnumDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn members(&self) -> EnumMembers<'a> {
        EnumMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EqualityExpression<'a> = EqualityExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct EqualityExpressionStruct<'a> {
    ir_node: &'a ir::EqualityExpression,
    semantic: &'a SemanticContext,
}

impl<'a> EqualityExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::EqualityExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EqualityExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> EqualityExpressionOperator<'a> {
        EqualityExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ErrorDefinition<'a> = ErrorDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ErrorDefinitionStruct<'a> {
    ir_node: &'a ir::ErrorDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> ErrorDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::ErrorDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ErrorDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn parameters(&self) -> Parameters<'a> {
        Parameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EventDefinition<'a> = EventDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct EventDefinitionStruct<'a> {
    ir_node: &'a ir::EventDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> EventDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::EventDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EventDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn is_anonymous(&self) -> bool {
        self.ir_node.is_anonymous
    }

    pub fn parameters(&self) -> Parameters<'a> {
        Parameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ExperimentalPragma<'a> = ExperimentalPragmaStruct<'a>;

#[derive(Clone, Copy)]
pub struct ExperimentalPragmaStruct<'a> {
    ir_node: &'a ir::ExperimentalPragma,
    semantic: &'a SemanticContext,
}

impl<'a> ExperimentalPragmaStruct<'a> {
    pub fn create(ir_node: &'a ir::ExperimentalPragma, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ExperimentalPragma {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn feature(&self) -> ExperimentalFeature {
        ExperimentalFeature::create(&self.ir_node.feature, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ExponentiationExpression<'a> = ExponentiationExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ExponentiationExpressionStruct<'a> {
    ir_node: &'a ir::ExponentiationExpression,
    semantic: &'a SemanticContext,
}

impl<'a> ExponentiationExpressionStruct<'a> {
    pub fn create(
        ir_node: &'a ir::ExponentiationExpression,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ExponentiationExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ExpressionStatement<'a> = ExpressionStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct ExpressionStatementStruct<'a> {
    ir_node: &'a ir::ExpressionStatement,
    semantic: &'a SemanticContext,
}

impl<'a> ExpressionStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::ExpressionStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ExpressionStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.expression, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ForStatement<'a> = ForStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct ForStatementStruct<'a> {
    ir_node: &'a ir::ForStatement,
    semantic: &'a SemanticContext,
}

impl<'a> ForStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::ForStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ForStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn initialization(&self) -> ForStatementInitialization<'a> {
        ForStatementInitialization::create(&self.ir_node.initialization, self.semantic)
    }

    pub fn condition(&self) -> ForStatementCondition<'a> {
        ForStatementCondition::create(&self.ir_node.condition, self.semantic)
    }

    pub fn iterator(&self) -> Option<Expression<'a>> {
        self.ir_node
            .iterator
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn body(&self) -> Statement<'a> {
        Statement::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FunctionAttributes<'a> = FunctionAttributesStruct<'a>;

#[derive(Clone, Copy)]
pub struct FunctionAttributesStruct<'a> {
    ir_node: &'a ir::FunctionAttributes,
    semantic: &'a SemanticContext,
}

impl<'a> FunctionAttributesStruct<'a> {
    pub fn create(ir_node: &'a ir::FunctionAttributes, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FunctionAttributes {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn visibility(&self) -> FunctionVisibility {
        FunctionVisibility::create(&self.ir_node.visibility, self.semantic)
    }

    pub fn has_explicit_visibility(&self) -> bool {
        self.ir_node.has_explicit_visibility
    }

    pub fn mutability(&self) -> FunctionMutability {
        FunctionMutability::create(&self.ir_node.mutability, self.semantic)
    }

    pub fn is_virtual(&self) -> bool {
        self.ir_node.is_virtual
    }

    pub fn override_specifier(&self) -> Option<OverridePaths<'a>> {
        self.ir_node
            .override_specifier
            .as_ref()
            .map(|ir_node| OverridePaths::create(ir_node, self.semantic))
    }

    pub fn modifier_invocations(&self) -> ModifierInvocations<'a> {
        ModifierInvocations::create(&self.ir_node.modifier_invocations, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FunctionCallExpression<'a> = FunctionCallExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct FunctionCallExpressionStruct<'a> {
    ir_node: &'a ir::FunctionCallExpression,
    semantic: &'a SemanticContext,
}

impl<'a> FunctionCallExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::FunctionCallExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FunctionCallExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn arguments(&self) -> ArgumentsDeclaration<'a> {
        ArgumentsDeclaration::create(&self.ir_node.arguments, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FunctionDefinition<'a> = FunctionDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct FunctionDefinitionStruct<'a> {
    ir_node: &'a ir::FunctionDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> FunctionDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::FunctionDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FunctionDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn kind(&self) -> FunctionKind {
        FunctionKind::create(&self.ir_node.kind, self.semantic)
    }

    pub fn name(&self) -> Option<Identifier<'a>> {
        self.ir_node
            .name
            .as_ref()
            .map(|ir_node| Identifier::create(ir_node, self.semantic))
    }

    pub fn parameters(&self) -> Parameters<'a> {
        Parameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn attributes(&self) -> FunctionAttributes<'a> {
        FunctionAttributes::create(&self.ir_node.attributes, self.semantic)
    }

    pub fn returns(&self) -> Option<Parameters<'a>> {
        self.ir_node
            .returns
            .as_ref()
            .map(|ir_node| Parameters::create(ir_node, self.semantic))
    }

    pub fn body(&self) -> Option<Block<'a>> {
        self.ir_node
            .body
            .as_ref()
            .map(|ir_node| Block::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FunctionType<'a> = FunctionTypeStruct<'a>;

#[derive(Clone, Copy)]
pub struct FunctionTypeStruct<'a> {
    ir_node: &'a ir::FunctionType,
    semantic: &'a SemanticContext,
}

impl<'a> FunctionTypeStruct<'a> {
    pub fn create(ir_node: &'a ir::FunctionType, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FunctionType {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn parameters(&self) -> Parameters<'a> {
        Parameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn attributes(&self) -> FunctionTypeAttributes<'a> {
        FunctionTypeAttributes::create(&self.ir_node.attributes, self.semantic)
    }

    pub fn returns(&self) -> Option<Parameters<'a>> {
        self.ir_node
            .returns
            .as_ref()
            .map(|ir_node| Parameters::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FunctionTypeAttributes<'a> = FunctionTypeAttributesStruct<'a>;

#[derive(Clone, Copy)]
pub struct FunctionTypeAttributesStruct<'a> {
    ir_node: &'a ir::FunctionTypeAttributes,
    semantic: &'a SemanticContext,
}

impl<'a> FunctionTypeAttributesStruct<'a> {
    pub fn create(ir_node: &'a ir::FunctionTypeAttributes, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FunctionTypeAttributes {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn visibility(&self) -> FunctionVisibility {
        FunctionVisibility::create(&self.ir_node.visibility, self.semantic)
    }

    pub fn mutability(&self) -> FunctionMutability {
        FunctionMutability::create(&self.ir_node.mutability, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type HexNumberExpression<'a> = HexNumberExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct HexNumberExpressionStruct<'a> {
    ir_node: &'a ir::HexNumberExpression,
    semantic: &'a SemanticContext,
}

impl<'a> HexNumberExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::HexNumberExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::HexNumberExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn literal(&self) -> HexLiteral<'a> {
        HexLiteral::create(&self.ir_node.literal, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type IfStatement<'a> = IfStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct IfStatementStruct<'a> {
    ir_node: &'a ir::IfStatement,
    semantic: &'a SemanticContext,
}

impl<'a> IfStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::IfStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::IfStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn condition(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.condition, self.semantic)
    }

    pub fn body(&self) -> Statement<'a> {
        Statement::create(&self.ir_node.body, self.semantic)
    }

    pub fn else_branch(&self) -> Option<Statement<'a>> {
        self.ir_node
            .else_branch
            .as_ref()
            .map(|ir_node| Statement::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ImportDeconstruction<'a> = ImportDeconstructionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ImportDeconstructionStruct<'a> {
    ir_node: &'a ir::ImportDeconstruction,
    semantic: &'a SemanticContext,
}

impl<'a> ImportDeconstructionStruct<'a> {
    pub fn create(ir_node: &'a ir::ImportDeconstruction, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ImportDeconstruction {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn symbols(&self) -> ImportDeconstructionSymbols<'a> {
        ImportDeconstructionSymbols::create(&self.ir_node.symbols, self.semantic)
    }

    pub fn path(&self) -> StringLiteral<'a> {
        StringLiteral::create(&self.ir_node.path, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ImportDeconstructionSymbol<'a> = ImportDeconstructionSymbolStruct<'a>;

#[derive(Clone, Copy)]
pub struct ImportDeconstructionSymbolStruct<'a> {
    ir_node: &'a ir::ImportDeconstructionSymbol,
    semantic: &'a SemanticContext,
}

impl<'a> ImportDeconstructionSymbolStruct<'a> {
    pub fn create(
        ir_node: &'a ir::ImportDeconstructionSymbol,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ImportDeconstructionSymbol {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn alias(&self) -> Option<Identifier<'a>> {
        self.ir_node
            .alias
            .as_ref()
            .map(|ir_node| Identifier::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type IndexAccessExpression<'a> = IndexAccessExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct IndexAccessExpressionStruct<'a> {
    ir_node: &'a ir::IndexAccessExpression,
    semantic: &'a SemanticContext,
}

impl<'a> IndexAccessExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::IndexAccessExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::IndexAccessExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn start(&self) -> Option<Expression<'a>> {
        self.ir_node
            .start
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn end(&self) -> Option<Expression<'a>> {
        self.ir_node
            .end
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn is_slice(&self) -> bool {
        self.ir_node.is_slice
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type InequalityExpression<'a> = InequalityExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct InequalityExpressionStruct<'a> {
    ir_node: &'a ir::InequalityExpression,
    semantic: &'a SemanticContext,
}

impl<'a> InequalityExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::InequalityExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::InequalityExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> InequalityExpressionOperator<'a> {
        InequalityExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type InheritanceType<'a> = InheritanceTypeStruct<'a>;

#[derive(Clone, Copy)]
pub struct InheritanceTypeStruct<'a> {
    ir_node: &'a ir::InheritanceType,
    semantic: &'a SemanticContext,
}

impl<'a> InheritanceTypeStruct<'a> {
    pub fn create(ir_node: &'a ir::InheritanceType, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::InheritanceType {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> IdentifierPath<'a> {
        IdentifierPath::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn arguments(&self) -> Option<PositionalArguments<'a>> {
        self.ir_node
            .arguments
            .as_ref()
            .map(|ir_node| PositionalArguments::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type InterfaceDefinition<'a> = InterfaceDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct InterfaceDefinitionStruct<'a> {
    ir_node: &'a ir::InterfaceDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> InterfaceDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::InterfaceDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::InterfaceDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn inheritance(&self) -> Option<InheritanceTypes<'a>> {
        self.ir_node
            .inheritance
            .as_ref()
            .map(|ir_node| InheritanceTypes::create(ir_node, self.semantic))
    }

    pub fn members(&self) -> InterfaceMembers<'a> {
        InterfaceMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type LibraryDefinition<'a> = LibraryDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct LibraryDefinitionStruct<'a> {
    ir_node: &'a ir::LibraryDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> LibraryDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::LibraryDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::LibraryDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn members(&self) -> LibraryMembers<'a> {
        LibraryMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MappingType<'a> = MappingTypeStruct<'a>;

#[derive(Clone, Copy)]
pub struct MappingTypeStruct<'a> {
    ir_node: &'a ir::MappingType,
    semantic: &'a SemanticContext,
}

impl<'a> MappingTypeStruct<'a> {
    pub fn create(ir_node: &'a ir::MappingType, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MappingType {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn key_type(&self) -> Parameter<'a> {
        Parameter::create(&self.ir_node.key_type, self.semantic)
    }

    pub fn value_type(&self) -> Parameter<'a> {
        Parameter::create(&self.ir_node.value_type, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MemberAccessExpression<'a> = MemberAccessExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct MemberAccessExpressionStruct<'a> {
    ir_node: &'a ir::MemberAccessExpression,
    semantic: &'a SemanticContext,
}

impl<'a> MemberAccessExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::MemberAccessExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MemberAccessExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn member(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.member, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ModifierAttributes<'a> = ModifierAttributesStruct<'a>;

#[derive(Clone, Copy)]
pub struct ModifierAttributesStruct<'a> {
    ir_node: &'a ir::ModifierAttributes,
    semantic: &'a SemanticContext,
}

impl<'a> ModifierAttributesStruct<'a> {
    pub fn create(ir_node: &'a ir::ModifierAttributes, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ModifierAttributes {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn is_virtual(&self) -> bool {
        self.ir_node.is_virtual
    }

    pub fn override_specifier(&self) -> Option<OverridePaths<'a>> {
        self.ir_node
            .override_specifier
            .as_ref()
            .map(|ir_node| OverridePaths::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ModifierDefinition<'a> = ModifierDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ModifierDefinitionStruct<'a> {
    ir_node: &'a ir::ModifierDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> ModifierDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::ModifierDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ModifierDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn parameters(&self) -> Parameters<'a> {
        Parameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn attributes(&self) -> ModifierAttributes<'a> {
        ModifierAttributes::create(&self.ir_node.attributes, self.semantic)
    }

    pub fn body(&self) -> Option<Block<'a>> {
        self.ir_node
            .body
            .as_ref()
            .map(|ir_node| Block::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ModifierInvocation<'a> = ModifierInvocationStruct<'a>;

#[derive(Clone, Copy)]
pub struct ModifierInvocationStruct<'a> {
    ir_node: &'a ir::ModifierInvocation,
    semantic: &'a SemanticContext,
}

impl<'a> ModifierInvocationStruct<'a> {
    pub fn create(ir_node: &'a ir::ModifierInvocation, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ModifierInvocation {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> IdentifierPath<'a> {
        IdentifierPath::create(&self.ir_node.name, self.semantic)
    }

    pub fn arguments(&self) -> Option<PositionalArguments<'a>> {
        self.ir_node
            .arguments
            .as_ref()
            .map(|ir_node| PositionalArguments::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MultiTypedDeclaration<'a> = MultiTypedDeclarationStruct<'a>;

#[derive(Clone, Copy)]
pub struct MultiTypedDeclarationStruct<'a> {
    ir_node: &'a ir::MultiTypedDeclaration,
    semantic: &'a SemanticContext,
}

impl<'a> MultiTypedDeclarationStruct<'a> {
    pub fn create(ir_node: &'a ir::MultiTypedDeclaration, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MultiTypedDeclaration {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn elements(&self) -> MultiTypedDeclarationElements<'a> {
        MultiTypedDeclarationElements::create(&self.ir_node.elements, self.semantic)
    }

    pub fn value(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.value, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MultiTypedDeclarationElement<'a> = MultiTypedDeclarationElementStruct<'a>;

#[derive(Clone, Copy)]
pub struct MultiTypedDeclarationElementStruct<'a> {
    ir_node: &'a ir::MultiTypedDeclarationElement,
    semantic: &'a SemanticContext,
}

impl<'a> MultiTypedDeclarationElementStruct<'a> {
    pub fn create(
        ir_node: &'a ir::MultiTypedDeclarationElement,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MultiTypedDeclarationElement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn member(&self) -> Option<VariableDeclaration<'a>> {
        self.ir_node
            .member
            .as_ref()
            .map(|ir_node| VariableDeclaration::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MultiplicativeExpression<'a> = MultiplicativeExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct MultiplicativeExpressionStruct<'a> {
    ir_node: &'a ir::MultiplicativeExpression,
    semantic: &'a SemanticContext,
}

impl<'a> MultiplicativeExpressionStruct<'a> {
    pub fn create(
        ir_node: &'a ir::MultiplicativeExpression,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MultiplicativeExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> MultiplicativeExpressionOperator<'a> {
        MultiplicativeExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type NamedArgument<'a> = NamedArgumentStruct<'a>;

#[derive(Clone, Copy)]
pub struct NamedArgumentStruct<'a> {
    ir_node: &'a ir::NamedArgument,
    semantic: &'a SemanticContext,
}

impl<'a> NamedArgumentStruct<'a> {
    pub fn create(ir_node: &'a ir::NamedArgument, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::NamedArgument {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn value(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.value, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type NewExpression<'a> = NewExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct NewExpressionStruct<'a> {
    ir_node: &'a ir::NewExpression,
    semantic: &'a SemanticContext,
}

impl<'a> NewExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::NewExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::NewExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type OrExpression<'a> = OrExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct OrExpressionStruct<'a> {
    ir_node: &'a ir::OrExpression,
    semantic: &'a SemanticContext,
}

impl<'a> OrExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::OrExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::OrExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Parameter<'a> = ParameterStruct<'a>;

#[derive(Clone, Copy)]
pub struct ParameterStruct<'a> {
    ir_node: &'a ir::Parameter,
    semantic: &'a SemanticContext,
}

impl<'a> ParameterStruct<'a> {
    pub fn create(ir_node: &'a ir::Parameter, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Parameter {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn storage_location(&self) -> Option<StorageLocation<'a>> {
        self.ir_node
            .storage_location
            .as_ref()
            .map(|ir_node| StorageLocation::create(ir_node, self.semantic))
    }

    pub fn name(&self) -> Option<Identifier<'a>> {
        self.ir_node
            .name
            .as_ref()
            .map(|ir_node| Identifier::create(ir_node, self.semantic))
    }

    pub fn is_indexed(&self) -> bool {
        self.ir_node.is_indexed
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PathImport<'a> = PathImportStruct<'a>;

#[derive(Clone, Copy)]
pub struct PathImportStruct<'a> {
    ir_node: &'a ir::PathImport,
    semantic: &'a SemanticContext,
}

impl<'a> PathImportStruct<'a> {
    pub fn create(ir_node: &'a ir::PathImport, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PathImport {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn path(&self) -> StringLiteral<'a> {
        StringLiteral::create(&self.ir_node.path, self.semantic)
    }

    pub fn alias(&self) -> Option<Identifier<'a>> {
        self.ir_node
            .alias
            .as_ref()
            .map(|ir_node| Identifier::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PostfixExpression<'a> = PostfixExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct PostfixExpressionStruct<'a> {
    ir_node: &'a ir::PostfixExpression,
    semantic: &'a SemanticContext,
}

impl<'a> PostfixExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::PostfixExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PostfixExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn operator(&self) -> PostfixExpressionOperator<'a> {
        PostfixExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PragmaDirective<'a> = PragmaDirectiveStruct<'a>;

#[derive(Clone, Copy)]
pub struct PragmaDirectiveStruct<'a> {
    ir_node: &'a ir::PragmaDirective,
    semantic: &'a SemanticContext,
}

impl<'a> PragmaDirectiveStruct<'a> {
    pub fn create(ir_node: &'a ir::PragmaDirective, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PragmaDirective {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn pragma(&self) -> Pragma<'a> {
        Pragma::create(&self.ir_node.pragma, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PrefixExpression<'a> = PrefixExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct PrefixExpressionStruct<'a> {
    ir_node: &'a ir::PrefixExpression,
    semantic: &'a SemanticContext,
}

impl<'a> PrefixExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::PrefixExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PrefixExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operator(&self) -> PrefixExpressionOperator<'a> {
        PrefixExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ReturnStatement<'a> = ReturnStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct ReturnStatementStruct<'a> {
    ir_node: &'a ir::ReturnStatement,
    semantic: &'a SemanticContext,
}

impl<'a> ReturnStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::ReturnStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ReturnStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> Option<Expression<'a>> {
        self.ir_node
            .expression
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type RevertStatement<'a> = RevertStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct RevertStatementStruct<'a> {
    ir_node: &'a ir::RevertStatement,
    semantic: &'a SemanticContext,
}

impl<'a> RevertStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::RevertStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::RevertStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn error(&self) -> IdentifierPath<'a> {
        IdentifierPath::create(&self.ir_node.error, self.semantic)
    }

    pub fn arguments(&self) -> ArgumentsDeclaration<'a> {
        ArgumentsDeclaration::create(&self.ir_node.arguments, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ShiftExpression<'a> = ShiftExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct ShiftExpressionStruct<'a> {
    ir_node: &'a ir::ShiftExpression,
    semantic: &'a SemanticContext,
}

impl<'a> ShiftExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::ShiftExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ShiftExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn left_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.left_operand, self.semantic)
    }

    pub fn operator(&self) -> ShiftExpressionOperator<'a> {
        ShiftExpressionOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn right_operand(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.right_operand, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type SingleTypedDeclaration<'a> = SingleTypedDeclarationStruct<'a>;

#[derive(Clone, Copy)]
pub struct SingleTypedDeclarationStruct<'a> {
    ir_node: &'a ir::SingleTypedDeclaration,
    semantic: &'a SemanticContext,
}

impl<'a> SingleTypedDeclarationStruct<'a> {
    pub fn create(ir_node: &'a ir::SingleTypedDeclaration, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::SingleTypedDeclaration {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn declaration(&self) -> VariableDeclaration<'a> {
        VariableDeclaration::create(&self.ir_node.declaration, self.semantic)
    }

    pub fn value(&self) -> Option<Expression<'a>> {
        self.ir_node
            .value
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type SourceUnit<'a> = SourceUnitStruct<'a>;

#[derive(Clone, Copy)]
pub struct SourceUnitStruct<'a> {
    ir_node: &'a ir::SourceUnit,
    semantic: &'a SemanticContext,
}

impl<'a> SourceUnitStruct<'a> {
    pub fn create(ir_node: &'a ir::SourceUnit, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::SourceUnit {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn members(&self) -> SourceUnitMembers<'a> {
        SourceUnitMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StateVariableAttributes<'a> = StateVariableAttributesStruct<'a>;

#[derive(Clone, Copy)]
pub struct StateVariableAttributesStruct<'a> {
    ir_node: &'a ir::StateVariableAttributes,
    semantic: &'a SemanticContext,
}

impl<'a> StateVariableAttributesStruct<'a> {
    pub fn create(ir_node: &'a ir::StateVariableAttributes, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StateVariableAttributes {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn visibility(&self) -> StateVariableVisibility {
        StateVariableVisibility::create(&self.ir_node.visibility, self.semantic)
    }

    pub fn mutability(&self) -> StateVariableMutability {
        StateVariableMutability::create(&self.ir_node.mutability, self.semantic)
    }

    pub fn override_specifier(&self) -> Option<OverridePaths<'a>> {
        self.ir_node
            .override_specifier
            .as_ref()
            .map(|ir_node| OverridePaths::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StateVariableDefinition<'a> = StateVariableDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct StateVariableDefinitionStruct<'a> {
    ir_node: &'a ir::StateVariableDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> StateVariableDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::StateVariableDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StateVariableDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn value(&self) -> Option<Expression<'a>> {
        self.ir_node
            .value
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn attributes(&self) -> StateVariableAttributes<'a> {
        StateVariableAttributes::create(&self.ir_node.attributes, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StructDefinition<'a> = StructDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct StructDefinitionStruct<'a> {
    ir_node: &'a ir::StructDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> StructDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::StructDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StructDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn members(&self) -> StructMembers<'a> {
        StructMembers::create(&self.ir_node.members, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StructMember<'a> = StructMemberStruct<'a>;

#[derive(Clone, Copy)]
pub struct StructMemberStruct<'a> {
    ir_node: &'a ir::StructMember,
    semantic: &'a SemanticContext,
}

impl<'a> StructMemberStruct<'a> {
    pub fn create(ir_node: &'a ir::StructMember, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StructMember {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type TryStatement<'a> = TryStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct TryStatementStruct<'a> {
    ir_node: &'a ir::TryStatement,
    semantic: &'a SemanticContext,
}

impl<'a> TryStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::TryStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::TryStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.expression, self.semantic)
    }

    pub fn returns(&self) -> Option<Parameters<'a>> {
        self.ir_node
            .returns
            .as_ref()
            .map(|ir_node| Parameters::create(ir_node, self.semantic))
    }

    pub fn body(&self) -> Block<'a> {
        Block::create(&self.ir_node.body, self.semantic)
    }

    pub fn catch_clauses(&self) -> CatchClauses<'a> {
        CatchClauses::create(&self.ir_node.catch_clauses, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type TupleExpression<'a> = TupleExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct TupleExpressionStruct<'a> {
    ir_node: &'a ir::TupleExpression,
    semantic: &'a SemanticContext,
}

impl<'a> TupleExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::TupleExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::TupleExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn items(&self) -> TupleValues<'a> {
        TupleValues::create(&self.ir_node.items, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type TupleValue<'a> = TupleValueStruct<'a>;

#[derive(Clone, Copy)]
pub struct TupleValueStruct<'a> {
    ir_node: &'a ir::TupleValue,
    semantic: &'a SemanticContext,
}

impl<'a> TupleValueStruct<'a> {
    pub fn create(ir_node: &'a ir::TupleValue, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::TupleValue {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> Option<Expression<'a>> {
        self.ir_node
            .expression
            .as_ref()
            .map(|ir_node| Expression::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type TypeExpression<'a> = TypeExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct TypeExpressionStruct<'a> {
    ir_node: &'a ir::TypeExpression,
    semantic: &'a SemanticContext,
}

impl<'a> TypeExpressionStruct<'a> {
    pub fn create(ir_node: &'a ir::TypeExpression, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::TypeExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UncheckedBlock<'a> = UncheckedBlockStruct<'a>;

#[derive(Clone, Copy)]
pub struct UncheckedBlockStruct<'a> {
    ir_node: &'a ir::UncheckedBlock,
    semantic: &'a SemanticContext,
}

impl<'a> UncheckedBlockStruct<'a> {
    pub fn create(ir_node: &'a ir::UncheckedBlock, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UncheckedBlock {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn block(&self) -> Block<'a> {
        Block::create(&self.ir_node.block, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UserDefinedValueTypeDefinition<'a> = UserDefinedValueTypeDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct UserDefinedValueTypeDefinitionStruct<'a> {
    ir_node: &'a ir::UserDefinedValueTypeDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> UserDefinedValueTypeDefinitionStruct<'a> {
    pub fn create(
        ir_node: &'a ir::UserDefinedValueTypeDefinition,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UserDefinedValueTypeDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn value_type(&self) -> ElementaryType<'a> {
        ElementaryType::create(&self.ir_node.value_type, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UsingDeconstruction<'a> = UsingDeconstructionStruct<'a>;

#[derive(Clone, Copy)]
pub struct UsingDeconstructionStruct<'a> {
    ir_node: &'a ir::UsingDeconstruction,
    semantic: &'a SemanticContext,
}

impl<'a> UsingDeconstructionStruct<'a> {
    pub fn create(ir_node: &'a ir::UsingDeconstruction, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UsingDeconstruction {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn symbols(&self) -> UsingDeconstructionSymbols<'a> {
        UsingDeconstructionSymbols::create(&self.ir_node.symbols, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UsingDeconstructionSymbol<'a> = UsingDeconstructionSymbolStruct<'a>;

#[derive(Clone, Copy)]
pub struct UsingDeconstructionSymbolStruct<'a> {
    ir_node: &'a ir::UsingDeconstructionSymbol,
    semantic: &'a SemanticContext,
}

impl<'a> UsingDeconstructionSymbolStruct<'a> {
    pub fn create(
        ir_node: &'a ir::UsingDeconstructionSymbol,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UsingDeconstructionSymbol {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> IdentifierPath<'a> {
        IdentifierPath::create(&self.ir_node.name, self.semantic)
    }

    pub fn alias(&self) -> Option<UsingOperator<'a>> {
        self.ir_node
            .alias
            .as_ref()
            .map(|ir_node| UsingOperator::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UsingDirective<'a> = UsingDirectiveStruct<'a>;

#[derive(Clone, Copy)]
pub struct UsingDirectiveStruct<'a> {
    ir_node: &'a ir::UsingDirective,
    semantic: &'a SemanticContext,
}

impl<'a> UsingDirectiveStruct<'a> {
    pub fn create(ir_node: &'a ir::UsingDirective, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UsingDirective {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn clause(&self) -> UsingClause<'a> {
        UsingClause::create(&self.ir_node.clause, self.semantic)
    }

    pub fn target(&self) -> UsingTarget<'a> {
        UsingTarget::create(&self.ir_node.target, self.semantic)
    }

    pub fn is_global(&self) -> bool {
        self.ir_node.is_global
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type VariableDeclaration<'a> = VariableDeclarationStruct<'a>;

#[derive(Clone, Copy)]
pub struct VariableDeclarationStruct<'a> {
    ir_node: &'a ir::VariableDeclaration,
    semantic: &'a SemanticContext,
}

impl<'a> VariableDeclarationStruct<'a> {
    pub fn create(ir_node: &'a ir::VariableDeclaration, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::VariableDeclaration {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn type_name(&self) -> TypeName<'a> {
        TypeName::create(&self.ir_node.type_name, self.semantic)
    }

    pub fn storage_location(&self) -> Option<StorageLocation<'a>> {
        self.ir_node
            .storage_location
            .as_ref()
            .map(|ir_node| StorageLocation::create(ir_node, self.semantic))
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type VariableDeclarationStatement<'a> = VariableDeclarationStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct VariableDeclarationStatementStruct<'a> {
    ir_node: &'a ir::VariableDeclarationStatement,
    semantic: &'a SemanticContext,
}

impl<'a> VariableDeclarationStatementStruct<'a> {
    pub fn create(
        ir_node: &'a ir::VariableDeclarationStatement,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::VariableDeclarationStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn target(&self) -> VariableDeclarationTarget<'a> {
        VariableDeclarationTarget::create(&self.ir_node.target, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type VersionPragma<'a> = VersionPragmaStruct<'a>;

#[derive(Clone, Copy)]
pub struct VersionPragmaStruct<'a> {
    ir_node: &'a ir::VersionPragma,
    semantic: &'a SemanticContext,
}

impl<'a> VersionPragmaStruct<'a> {
    pub fn create(ir_node: &'a ir::VersionPragma, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::VersionPragma {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn sets(&self) -> VersionPragmaExpressionSets<'a> {
        VersionPragmaExpressionSets::create(&self.ir_node.sets, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type VersionPragmaComparator<'a> = VersionPragmaComparatorStruct<'a>;

#[derive(Clone, Copy)]
pub struct VersionPragmaComparatorStruct<'a> {
    ir_node: &'a ir::VersionPragmaComparator,
    semantic: &'a SemanticContext,
}

impl<'a> VersionPragmaComparatorStruct<'a> {
    pub fn create(ir_node: &'a ir::VersionPragmaComparator, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::VersionPragmaComparator {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operator(&self) -> VersionPragmaOperator {
        VersionPragmaOperator::create(&self.ir_node.operator, self.semantic)
    }

    pub fn specifier(&self) -> VersionPragmaSpecifier<'a> {
        VersionPragmaSpecifier::create(&self.ir_node.specifier, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type WhileStatement<'a> = WhileStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct WhileStatementStruct<'a> {
    ir_node: &'a ir::WhileStatement,
    semantic: &'a SemanticContext,
}

impl<'a> WhileStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::WhileStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::WhileStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn condition(&self) -> Expression<'a> {
        Expression::create(&self.ir_node.condition, self.semantic)
    }

    pub fn body(&self) -> Statement<'a> {
        Statement::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulBlock<'a> = YulBlockStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulBlockStruct<'a> {
    ir_node: &'a ir::YulBlock,
    semantic: &'a SemanticContext,
}

impl<'a> YulBlockStruct<'a> {
    pub fn create(ir_node: &'a ir::YulBlock, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulBlock {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn statements(&self) -> YulStatements<'a> {
        YulStatements::create(&self.ir_node.statements, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulBreakStatement<'a> = YulBreakStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulBreakStatementStruct<'a> {
    ir_node: &'a ir::YulBreakStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulBreakStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulBreakStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulBreakStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulContinueStatement<'a> = YulContinueStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulContinueStatementStruct<'a> {
    ir_node: &'a ir::YulContinueStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulContinueStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulContinueStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulContinueStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulDefaultCase<'a> = YulDefaultCaseStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulDefaultCaseStruct<'a> {
    ir_node: &'a ir::YulDefaultCase,
    semantic: &'a SemanticContext,
}

impl<'a> YulDefaultCaseStruct<'a> {
    pub fn create(ir_node: &'a ir::YulDefaultCase, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulDefaultCase {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulForStatement<'a> = YulForStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulForStatementStruct<'a> {
    ir_node: &'a ir::YulForStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulForStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulForStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulForStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn initialization(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.initialization, self.semantic)
    }

    pub fn condition(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.condition, self.semantic)
    }

    pub fn iterator(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.iterator, self.semantic)
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulFunctionCallExpression<'a> = YulFunctionCallExpressionStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulFunctionCallExpressionStruct<'a> {
    ir_node: &'a ir::YulFunctionCallExpression,
    semantic: &'a SemanticContext,
}

impl<'a> YulFunctionCallExpressionStruct<'a> {
    pub fn create(
        ir_node: &'a ir::YulFunctionCallExpression,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulFunctionCallExpression {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn operand(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.operand, self.semantic)
    }

    pub fn arguments(&self) -> YulArguments<'a> {
        YulArguments::create(&self.ir_node.arguments, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulFunctionDefinition<'a> = YulFunctionDefinitionStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulFunctionDefinitionStruct<'a> {
    ir_node: &'a ir::YulFunctionDefinition,
    semantic: &'a SemanticContext,
}

impl<'a> YulFunctionDefinitionStruct<'a> {
    pub fn create(ir_node: &'a ir::YulFunctionDefinition, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulFunctionDefinition {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn name(&self) -> Identifier<'a> {
        Identifier::create(&self.ir_node.name, self.semantic)
    }

    pub fn parameters(&self) -> YulParameters<'a> {
        YulParameters::create(&self.ir_node.parameters, self.semantic)
    }

    pub fn returns(&self) -> Option<YulVariableNames<'a>> {
        self.ir_node
            .returns
            .as_ref()
            .map(|ir_node| YulVariableNames::create(ir_node, self.semantic))
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulIfStatement<'a> = YulIfStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulIfStatementStruct<'a> {
    ir_node: &'a ir::YulIfStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulIfStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulIfStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulIfStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn condition(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.condition, self.semantic)
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulLeaveStatement<'a> = YulLeaveStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulLeaveStatementStruct<'a> {
    ir_node: &'a ir::YulLeaveStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulLeaveStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulLeaveStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulLeaveStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulSwitchStatement<'a> = YulSwitchStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulSwitchStatementStruct<'a> {
    ir_node: &'a ir::YulSwitchStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulSwitchStatementStruct<'a> {
    pub fn create(ir_node: &'a ir::YulSwitchStatement, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulSwitchStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.expression, self.semantic)
    }

    pub fn value_cases(&self) -> YulValueCases<'a> {
        YulValueCases::create(&self.ir_node.value_cases, self.semantic)
    }

    pub fn default_case(&self) -> Option<YulDefaultCase<'a>> {
        self.ir_node
            .default_case
            .as_ref()
            .map(|ir_node| YulDefaultCase::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulValueCase<'a> = YulValueCaseStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulValueCaseStruct<'a> {
    ir_node: &'a ir::YulValueCase,
    semantic: &'a SemanticContext,
}

impl<'a> YulValueCaseStruct<'a> {
    pub fn create(ir_node: &'a ir::YulValueCase, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulValueCase {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn value(&self) -> YulLiteral<'a> {
        YulLiteral::create(&self.ir_node.value, self.semantic)
    }

    pub fn body(&self) -> YulBlock<'a> {
        YulBlock::create(&self.ir_node.body, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulVariableAssignmentStatement<'a> = YulVariableAssignmentStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulVariableAssignmentStatementStruct<'a> {
    ir_node: &'a ir::YulVariableAssignmentStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulVariableAssignmentStatementStruct<'a> {
    pub fn create(
        ir_node: &'a ir::YulVariableAssignmentStatement,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulVariableAssignmentStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn variables(&self) -> YulPaths<'a> {
        YulPaths::create(&self.ir_node.variables, self.semantic)
    }

    pub fn expression(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.expression, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulVariableDeclarationStatement<'a> = YulVariableDeclarationStatementStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulVariableDeclarationStatementStruct<'a> {
    ir_node: &'a ir::YulVariableDeclarationStatement,
    semantic: &'a SemanticContext,
}

impl<'a> YulVariableDeclarationStatementStruct<'a> {
    pub fn create(
        ir_node: &'a ir::YulVariableDeclarationStatement,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulVariableDeclarationStatement {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn variables(&self) -> YulVariableNames<'a> {
        YulVariableNames::create(&self.ir_node.variables, self.semantic)
    }

    pub fn value(&self) -> Option<YulVariableDeclarationValue<'a>> {
        self.ir_node
            .value
            .as_ref()
            .map(|ir_node| YulVariableDeclarationValue::create(ir_node, self.semantic))
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type YulVariableDeclarationValue<'a> = YulVariableDeclarationValueStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulVariableDeclarationValueStruct<'a> {
    ir_node: &'a ir::YulVariableDeclarationValue,
    semantic: &'a SemanticContext,
}

impl<'a> YulVariableDeclarationValueStruct<'a> {
    pub fn create(
        ir_node: &'a ir::YulVariableDeclarationValue,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::YulVariableDeclarationValue {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn expression(&self) -> YulExpression<'a> {
        YulExpression::create(&self.ir_node.expression, self.semantic)
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

//
// Choices
//

#[derive(Clone, Copy)]
pub enum AbicoderVersion {
    V1,
    V2,
}

impl AbicoderVersion {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::AbicoderVersion, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::AbicoderVersion::V1 => Self::V1,
            ir::AbicoderVersion::V2 => Self::V2,
        }
    }
}

#[derive(Clone, Copy)]
pub enum AdditiveExpressionOperator<'a> {
    Minus(Minus<'a>),
    Plus(Plus<'a>),
}

impl<'a> AdditiveExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::AdditiveExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::AdditiveExpressionOperator::Minus(variant) => {
                Self::Minus(Minus::create(variant, semantic))
            }
            ir::AdditiveExpressionOperator::Plus(variant) => {
                Self::Plus(Plus::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ArgumentsDeclaration<'a> {
    PositionalArguments(PositionalArguments<'a>),
    NamedArguments(NamedArguments<'a>),
}

impl<'a> ArgumentsDeclaration<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::ArgumentsDeclaration,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::ArgumentsDeclaration::PositionalArguments(variant) => {
                Self::PositionalArguments(PositionalArguments::create(variant, semantic))
            }
            ir::ArgumentsDeclaration::NamedArguments(variant) => {
                Self::NamedArguments(NamedArguments::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum AssignmentExpressionOperator<'a> {
    AmpersandEqual(AmpersandEqual<'a>),
    AsteriskEqual(AsteriskEqual<'a>),
    BarEqual(BarEqual<'a>),
    CaretEqual(CaretEqual<'a>),
    Equal(Equal<'a>),
    GreaterThanGreaterThanEqual(GreaterThanGreaterThanEqual<'a>),
    GreaterThanGreaterThanGreaterThanEqual(GreaterThanGreaterThanGreaterThanEqual<'a>),
    LessThanLessThanEqual(LessThanLessThanEqual<'a>),
    MinusEqual(MinusEqual<'a>),
    PercentEqual(PercentEqual<'a>),
    PlusEqual(PlusEqual<'a>),
    SlashEqual(SlashEqual<'a>),
}

impl<'a> AssignmentExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::AssignmentExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::AssignmentExpressionOperator::AmpersandEqual(variant) => {
                Self::AmpersandEqual(AmpersandEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::AsteriskEqual(variant) => {
                Self::AsteriskEqual(AsteriskEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::BarEqual(variant) => {
                Self::BarEqual(BarEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::CaretEqual(variant) => {
                Self::CaretEqual(CaretEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::Equal(variant) => {
                Self::Equal(Equal::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::GreaterThanGreaterThanEqual(variant) => {
                Self::GreaterThanGreaterThanEqual(GreaterThanGreaterThanEqual::create(
                    variant, semantic,
                ))
            }
            ir::AssignmentExpressionOperator::GreaterThanGreaterThanGreaterThanEqual(variant) => {
                Self::GreaterThanGreaterThanGreaterThanEqual(
                    GreaterThanGreaterThanGreaterThanEqual::create(variant, semantic),
                )
            }
            ir::AssignmentExpressionOperator::LessThanLessThanEqual(variant) => {
                Self::LessThanLessThanEqual(LessThanLessThanEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::MinusEqual(variant) => {
                Self::MinusEqual(MinusEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::PercentEqual(variant) => {
                Self::PercentEqual(PercentEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::PlusEqual(variant) => {
                Self::PlusEqual(PlusEqual::create(variant, semantic))
            }
            ir::AssignmentExpressionOperator::SlashEqual(variant) => {
                Self::SlashEqual(SlashEqual::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum CatchClauseKind {
    Error,
    Panic,
    LowLevel,
}

impl CatchClauseKind {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::CatchClauseKind, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::CatchClauseKind::Error => Self::Error,
            ir::CatchClauseKind::Panic => Self::Panic,
            ir::CatchClauseKind::LowLevel => Self::LowLevel,
        }
    }
}

#[derive(Clone, Copy)]
pub enum ContractMember<'a> {
    UsingDirective(UsingDirective<'a>),
    FunctionDefinition(FunctionDefinition<'a>),
    ModifierDefinition(ModifierDefinition<'a>),
    StructDefinition(StructDefinition<'a>),
    EnumDefinition(EnumDefinition<'a>),
    EventDefinition(EventDefinition<'a>),
    ErrorDefinition(ErrorDefinition<'a>),
    UserDefinedValueTypeDefinition(UserDefinedValueTypeDefinition<'a>),
    StateVariableDefinition(StateVariableDefinition<'a>),
    ConstantDefinition(ConstantDefinition<'a>),
}

impl<'a> ContractMember<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::ContractMember, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::ContractMember::UsingDirective(variant) => {
                Self::UsingDirective(UsingDirective::create(variant, semantic))
            }
            ir::ContractMember::FunctionDefinition(variant) => {
                Self::FunctionDefinition(FunctionDefinition::create(variant, semantic))
            }
            ir::ContractMember::ModifierDefinition(variant) => {
                Self::ModifierDefinition(ModifierDefinition::create(variant, semantic))
            }
            ir::ContractMember::StructDefinition(variant) => {
                Self::StructDefinition(StructDefinition::create(variant, semantic))
            }
            ir::ContractMember::EnumDefinition(variant) => {
                Self::EnumDefinition(EnumDefinition::create(variant, semantic))
            }
            ir::ContractMember::EventDefinition(variant) => {
                Self::EventDefinition(EventDefinition::create(variant, semantic))
            }
            ir::ContractMember::ErrorDefinition(variant) => {
                Self::ErrorDefinition(ErrorDefinition::create(variant, semantic))
            }
            ir::ContractMember::UserDefinedValueTypeDefinition(variant) => {
                Self::UserDefinedValueTypeDefinition(UserDefinedValueTypeDefinition::create(
                    variant, semantic,
                ))
            }
            ir::ContractMember::StateVariableDefinition(variant) => {
                Self::StateVariableDefinition(StateVariableDefinition::create(variant, semantic))
            }
            ir::ContractMember::ConstantDefinition(variant) => {
                Self::ConstantDefinition(ConstantDefinition::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ElementaryType<'a> {
    BoolKeyword(BoolKeyword<'a>),
    StringKeyword(StringKeyword<'a>),
    AddressType(AddressType<'a>),
    BytesKeyword(BytesKeyword<'a>),
    IntKeyword(IntKeyword<'a>),
    UintKeyword(UintKeyword<'a>),
    FixedKeyword(FixedKeyword<'a>),
    UfixedKeyword(UfixedKeyword<'a>),
}

impl<'a> ElementaryType<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::ElementaryType, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::ElementaryType::BoolKeyword(variant) => {
                Self::BoolKeyword(BoolKeyword::create(variant, semantic))
            }
            ir::ElementaryType::StringKeyword(variant) => {
                Self::StringKeyword(StringKeyword::create(variant, semantic))
            }
            ir::ElementaryType::AddressType(variant) => {
                Self::AddressType(AddressType::create(variant, semantic))
            }
            ir::ElementaryType::BytesKeyword(variant) => {
                Self::BytesKeyword(BytesKeyword::create(variant, semantic))
            }
            ir::ElementaryType::IntKeyword(variant) => {
                Self::IntKeyword(IntKeyword::create(variant, semantic))
            }
            ir::ElementaryType::UintKeyword(variant) => {
                Self::UintKeyword(UintKeyword::create(variant, semantic))
            }
            ir::ElementaryType::FixedKeyword(variant) => {
                Self::FixedKeyword(FixedKeyword::create(variant, semantic))
            }
            ir::ElementaryType::UfixedKeyword(variant) => {
                Self::UfixedKeyword(UfixedKeyword::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum EqualityExpressionOperator<'a> {
    BangEqual(BangEqual<'a>),
    EqualEqual(EqualEqual<'a>),
}

impl<'a> EqualityExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::EqualityExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::EqualityExpressionOperator::BangEqual(variant) => {
                Self::BangEqual(BangEqual::create(variant, semantic))
            }
            ir::EqualityExpressionOperator::EqualEqual(variant) => {
                Self::EqualEqual(EqualEqual::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ExperimentalFeature {
    ABIEncoderV2,
    SMTChecker,
    Solidity,
    Unrecognized,
}

impl ExperimentalFeature {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::ExperimentalFeature, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::ExperimentalFeature::ABIEncoderV2 => Self::ABIEncoderV2,
            ir::ExperimentalFeature::SMTChecker => Self::SMTChecker,
            ir::ExperimentalFeature::Solidity => Self::Solidity,
            ir::ExperimentalFeature::Unrecognized => Self::Unrecognized,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Expression<'a> {
    AssignmentExpression(AssignmentExpression<'a>),
    ConditionalExpression(ConditionalExpression<'a>),
    OrExpression(OrExpression<'a>),
    AndExpression(AndExpression<'a>),
    EqualityExpression(EqualityExpression<'a>),
    InequalityExpression(InequalityExpression<'a>),
    BitwiseOrExpression(BitwiseOrExpression<'a>),
    BitwiseXorExpression(BitwiseXorExpression<'a>),
    BitwiseAndExpression(BitwiseAndExpression<'a>),
    ShiftExpression(ShiftExpression<'a>),
    AdditiveExpression(AdditiveExpression<'a>),
    MultiplicativeExpression(MultiplicativeExpression<'a>),
    ExponentiationExpression(ExponentiationExpression<'a>),
    PostfixExpression(PostfixExpression<'a>),
    PrefixExpression(PrefixExpression<'a>),
    FunctionCallExpression(FunctionCallExpression<'a>),
    CallOptionsExpression(CallOptionsExpression<'a>),
    MemberAccessExpression(MemberAccessExpression<'a>),
    IndexAccessExpression(IndexAccessExpression<'a>),
    NewExpression(NewExpression<'a>),
    TupleExpression(TupleExpression<'a>),
    TypeExpression(TypeExpression<'a>),
    ArrayExpression(ArrayExpression<'a>),
    HexNumberExpression(HexNumberExpression<'a>),
    DecimalNumberExpression(DecimalNumberExpression<'a>),
    StringExpression(StringExpression<'a>),
    ElementaryType(ElementaryType<'a>),
    PayableKeyword(PayableKeyword<'a>),
    ThisKeyword(ThisKeyword<'a>),
    SuperKeyword(SuperKeyword<'a>),
    TrueKeyword(TrueKeyword<'a>),
    FalseKeyword(FalseKeyword<'a>),
    Identifier(Identifier<'a>),
}

impl<'a> Expression<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::Expression, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::Expression::AssignmentExpression(variant) => {
                Self::AssignmentExpression(AssignmentExpression::create(variant, semantic))
            }
            ir::Expression::ConditionalExpression(variant) => {
                Self::ConditionalExpression(ConditionalExpression::create(variant, semantic))
            }
            ir::Expression::OrExpression(variant) => {
                Self::OrExpression(OrExpression::create(variant, semantic))
            }
            ir::Expression::AndExpression(variant) => {
                Self::AndExpression(AndExpression::create(variant, semantic))
            }
            ir::Expression::EqualityExpression(variant) => {
                Self::EqualityExpression(EqualityExpression::create(variant, semantic))
            }
            ir::Expression::InequalityExpression(variant) => {
                Self::InequalityExpression(InequalityExpression::create(variant, semantic))
            }
            ir::Expression::BitwiseOrExpression(variant) => {
                Self::BitwiseOrExpression(BitwiseOrExpression::create(variant, semantic))
            }
            ir::Expression::BitwiseXorExpression(variant) => {
                Self::BitwiseXorExpression(BitwiseXorExpression::create(variant, semantic))
            }
            ir::Expression::BitwiseAndExpression(variant) => {
                Self::BitwiseAndExpression(BitwiseAndExpression::create(variant, semantic))
            }
            ir::Expression::ShiftExpression(variant) => {
                Self::ShiftExpression(ShiftExpression::create(variant, semantic))
            }
            ir::Expression::AdditiveExpression(variant) => {
                Self::AdditiveExpression(AdditiveExpression::create(variant, semantic))
            }
            ir::Expression::MultiplicativeExpression(variant) => {
                Self::MultiplicativeExpression(MultiplicativeExpression::create(variant, semantic))
            }
            ir::Expression::ExponentiationExpression(variant) => {
                Self::ExponentiationExpression(ExponentiationExpression::create(variant, semantic))
            }
            ir::Expression::PostfixExpression(variant) => {
                Self::PostfixExpression(PostfixExpression::create(variant, semantic))
            }
            ir::Expression::PrefixExpression(variant) => {
                Self::PrefixExpression(PrefixExpression::create(variant, semantic))
            }
            ir::Expression::FunctionCallExpression(variant) => {
                Self::FunctionCallExpression(FunctionCallExpression::create(variant, semantic))
            }
            ir::Expression::CallOptionsExpression(variant) => {
                Self::CallOptionsExpression(CallOptionsExpression::create(variant, semantic))
            }
            ir::Expression::MemberAccessExpression(variant) => {
                Self::MemberAccessExpression(MemberAccessExpression::create(variant, semantic))
            }
            ir::Expression::IndexAccessExpression(variant) => {
                Self::IndexAccessExpression(IndexAccessExpression::create(variant, semantic))
            }
            ir::Expression::NewExpression(variant) => {
                Self::NewExpression(NewExpression::create(variant, semantic))
            }
            ir::Expression::TupleExpression(variant) => {
                Self::TupleExpression(TupleExpression::create(variant, semantic))
            }
            ir::Expression::TypeExpression(variant) => {
                Self::TypeExpression(TypeExpression::create(variant, semantic))
            }
            ir::Expression::ArrayExpression(variant) => {
                Self::ArrayExpression(ArrayExpression::create(variant, semantic))
            }
            ir::Expression::HexNumberExpression(variant) => {
                Self::HexNumberExpression(HexNumberExpression::create(variant, semantic))
            }
            ir::Expression::DecimalNumberExpression(variant) => {
                Self::DecimalNumberExpression(DecimalNumberExpression::create(variant, semantic))
            }
            ir::Expression::StringExpression(variant) => {
                Self::StringExpression(StringExpression::create(variant, semantic))
            }
            ir::Expression::ElementaryType(variant) => {
                Self::ElementaryType(ElementaryType::create(variant, semantic))
            }
            ir::Expression::PayableKeyword(variant) => {
                Self::PayableKeyword(PayableKeyword::create(variant, semantic))
            }
            ir::Expression::ThisKeyword(variant) => {
                Self::ThisKeyword(ThisKeyword::create(variant, semantic))
            }
            ir::Expression::SuperKeyword(variant) => {
                Self::SuperKeyword(SuperKeyword::create(variant, semantic))
            }
            ir::Expression::TrueKeyword(variant) => {
                Self::TrueKeyword(TrueKeyword::create(variant, semantic))
            }
            ir::Expression::FalseKeyword(variant) => {
                Self::FalseKeyword(FalseKeyword::create(variant, semantic))
            }
            ir::Expression::Identifier(variant) => {
                Self::Identifier(Identifier::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ForStatementCondition<'a> {
    ExpressionStatement(ExpressionStatement<'a>),
    Semicolon(Semicolon<'a>),
}

impl<'a> ForStatementCondition<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::ForStatementCondition,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::ForStatementCondition::ExpressionStatement(variant) => {
                Self::ExpressionStatement(ExpressionStatement::create(variant, semantic))
            }
            ir::ForStatementCondition::Semicolon(variant) => {
                Self::Semicolon(Semicolon::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ForStatementInitialization<'a> {
    VariableDeclarationStatement(VariableDeclarationStatement<'a>),
    ExpressionStatement(ExpressionStatement<'a>),
    Semicolon(Semicolon<'a>),
}

impl<'a> ForStatementInitialization<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::ForStatementInitialization,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::ForStatementInitialization::VariableDeclarationStatement(variant) => {
                Self::VariableDeclarationStatement(VariableDeclarationStatement::create(
                    variant, semantic,
                ))
            }
            ir::ForStatementInitialization::ExpressionStatement(variant) => {
                Self::ExpressionStatement(ExpressionStatement::create(variant, semantic))
            }
            ir::ForStatementInitialization::Semicolon(variant) => {
                Self::Semicolon(Semicolon::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum FunctionKind {
    Regular,
    Constructor,
    Fallback,
    Receive,
}

impl FunctionKind {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::FunctionKind, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::FunctionKind::Regular => Self::Regular,
            ir::FunctionKind::Constructor => Self::Constructor,
            ir::FunctionKind::Fallback => Self::Fallback,
            ir::FunctionKind::Receive => Self::Receive,
        }
    }
}

#[derive(Clone, Copy)]
pub enum FunctionMutability {
    Pure,
    View,
    NonPayable,
    Payable,
}

impl FunctionMutability {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::FunctionMutability, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::FunctionMutability::Pure => Self::Pure,
            ir::FunctionMutability::View => Self::View,
            ir::FunctionMutability::NonPayable => Self::NonPayable,
            ir::FunctionMutability::Payable => Self::Payable,
        }
    }
}

#[derive(Clone, Copy)]
pub enum FunctionVisibility {
    Public,
    Private,
    Internal,
    External,
}

impl FunctionVisibility {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::FunctionVisibility, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::FunctionVisibility::Public => Self::Public,
            ir::FunctionVisibility::Private => Self::Private,
            ir::FunctionVisibility::Internal => Self::Internal,
            ir::FunctionVisibility::External => Self::External,
        }
    }
}

#[derive(Clone, Copy)]
pub enum ImportClause<'a> {
    PathImport(PathImport<'a>),
    ImportDeconstruction(ImportDeconstruction<'a>),
}

impl<'a> ImportClause<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::ImportClause, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::ImportClause::PathImport(variant) => {
                Self::PathImport(PathImport::create(variant, semantic))
            }
            ir::ImportClause::ImportDeconstruction(variant) => {
                Self::ImportDeconstruction(ImportDeconstruction::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum InequalityExpressionOperator<'a> {
    GreaterThan(GreaterThan<'a>),
    GreaterThanEqual(GreaterThanEqual<'a>),
    LessThan(LessThan<'a>),
    LessThanEqual(LessThanEqual<'a>),
}

impl<'a> InequalityExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::InequalityExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::InequalityExpressionOperator::GreaterThan(variant) => {
                Self::GreaterThan(GreaterThan::create(variant, semantic))
            }
            ir::InequalityExpressionOperator::GreaterThanEqual(variant) => {
                Self::GreaterThanEqual(GreaterThanEqual::create(variant, semantic))
            }
            ir::InequalityExpressionOperator::LessThan(variant) => {
                Self::LessThan(LessThan::create(variant, semantic))
            }
            ir::InequalityExpressionOperator::LessThanEqual(variant) => {
                Self::LessThanEqual(LessThanEqual::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum MultiplicativeExpressionOperator<'a> {
    Asterisk(Asterisk<'a>),
    Percent(Percent<'a>),
    Slash(Slash<'a>),
}

impl<'a> MultiplicativeExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::MultiplicativeExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::MultiplicativeExpressionOperator::Asterisk(variant) => {
                Self::Asterisk(Asterisk::create(variant, semantic))
            }
            ir::MultiplicativeExpressionOperator::Percent(variant) => {
                Self::Percent(Percent::create(variant, semantic))
            }
            ir::MultiplicativeExpressionOperator::Slash(variant) => {
                Self::Slash(Slash::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum NumberUnit<'a> {
    WeiKeyword(WeiKeyword<'a>),
    GweiKeyword(GweiKeyword<'a>),
    EtherKeyword(EtherKeyword<'a>),
    SecondsKeyword(SecondsKeyword<'a>),
    MinutesKeyword(MinutesKeyword<'a>),
    HoursKeyword(HoursKeyword<'a>),
    DaysKeyword(DaysKeyword<'a>),
    WeeksKeyword(WeeksKeyword<'a>),
}

impl<'a> NumberUnit<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::NumberUnit, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::NumberUnit::WeiKeyword(variant) => {
                Self::WeiKeyword(WeiKeyword::create(variant, semantic))
            }
            ir::NumberUnit::GweiKeyword(variant) => {
                Self::GweiKeyword(GweiKeyword::create(variant, semantic))
            }
            ir::NumberUnit::EtherKeyword(variant) => {
                Self::EtherKeyword(EtherKeyword::create(variant, semantic))
            }
            ir::NumberUnit::SecondsKeyword(variant) => {
                Self::SecondsKeyword(SecondsKeyword::create(variant, semantic))
            }
            ir::NumberUnit::MinutesKeyword(variant) => {
                Self::MinutesKeyword(MinutesKeyword::create(variant, semantic))
            }
            ir::NumberUnit::HoursKeyword(variant) => {
                Self::HoursKeyword(HoursKeyword::create(variant, semantic))
            }
            ir::NumberUnit::DaysKeyword(variant) => {
                Self::DaysKeyword(DaysKeyword::create(variant, semantic))
            }
            ir::NumberUnit::WeeksKeyword(variant) => {
                Self::WeeksKeyword(WeeksKeyword::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum PostfixExpressionOperator<'a> {
    MinusMinus(MinusMinus<'a>),
    PlusPlus(PlusPlus<'a>),
}

impl<'a> PostfixExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::PostfixExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::PostfixExpressionOperator::MinusMinus(variant) => {
                Self::MinusMinus(MinusMinus::create(variant, semantic))
            }
            ir::PostfixExpressionOperator::PlusPlus(variant) => {
                Self::PlusPlus(PlusPlus::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Pragma<'a> {
    VersionPragma(VersionPragma<'a>),
    AbicoderPragma(AbicoderPragma<'a>),
    ExperimentalPragma(ExperimentalPragma<'a>),
}

impl<'a> Pragma<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::Pragma, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::Pragma::VersionPragma(variant) => {
                Self::VersionPragma(VersionPragma::create(variant, semantic))
            }
            ir::Pragma::AbicoderPragma(variant) => {
                Self::AbicoderPragma(AbicoderPragma::create(variant, semantic))
            }
            ir::Pragma::ExperimentalPragma(variant) => {
                Self::ExperimentalPragma(ExperimentalPragma::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum PrefixExpressionOperator<'a> {
    Bang(Bang<'a>),
    DeleteKeyword(DeleteKeyword<'a>),
    Minus(Minus<'a>),
    MinusMinus(MinusMinus<'a>),
    PlusPlus(PlusPlus<'a>),
    Tilde(Tilde<'a>),
}

impl<'a> PrefixExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::PrefixExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::PrefixExpressionOperator::Bang(variant) => {
                Self::Bang(Bang::create(variant, semantic))
            }
            ir::PrefixExpressionOperator::DeleteKeyword(variant) => {
                Self::DeleteKeyword(DeleteKeyword::create(variant, semantic))
            }
            ir::PrefixExpressionOperator::Minus(variant) => {
                Self::Minus(Minus::create(variant, semantic))
            }
            ir::PrefixExpressionOperator::MinusMinus(variant) => {
                Self::MinusMinus(MinusMinus::create(variant, semantic))
            }
            ir::PrefixExpressionOperator::PlusPlus(variant) => {
                Self::PlusPlus(PlusPlus::create(variant, semantic))
            }
            ir::PrefixExpressionOperator::Tilde(variant) => {
                Self::Tilde(Tilde::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum ShiftExpressionOperator<'a> {
    GreaterThanGreaterThan(GreaterThanGreaterThan<'a>),
    GreaterThanGreaterThanGreaterThan(GreaterThanGreaterThanGreaterThan<'a>),
    LessThanLessThan(LessThanLessThan<'a>),
}

impl<'a> ShiftExpressionOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::ShiftExpressionOperator,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::ShiftExpressionOperator::GreaterThanGreaterThan(variant) => {
                Self::GreaterThanGreaterThan(GreaterThanGreaterThan::create(variant, semantic))
            }
            ir::ShiftExpressionOperator::GreaterThanGreaterThanGreaterThan(variant) => {
                Self::GreaterThanGreaterThanGreaterThan(GreaterThanGreaterThanGreaterThan::create(
                    variant, semantic,
                ))
            }
            ir::ShiftExpressionOperator::LessThanLessThan(variant) => {
                Self::LessThanLessThan(LessThanLessThan::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum SourceUnitMember<'a> {
    PragmaDirective(PragmaDirective<'a>),
    ImportClause(ImportClause<'a>),
    ContractDefinition(ContractDefinition<'a>),
    InterfaceDefinition(InterfaceDefinition<'a>),
    LibraryDefinition(LibraryDefinition<'a>),
    StructDefinition(StructDefinition<'a>),
    EnumDefinition(EnumDefinition<'a>),
    FunctionDefinition(FunctionDefinition<'a>),
    ErrorDefinition(ErrorDefinition<'a>),
    UserDefinedValueTypeDefinition(UserDefinedValueTypeDefinition<'a>),
    UsingDirective(UsingDirective<'a>),
    EventDefinition(EventDefinition<'a>),
    ConstantDefinition(ConstantDefinition<'a>),
}

impl<'a> SourceUnitMember<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::SourceUnitMember, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::SourceUnitMember::PragmaDirective(variant) => {
                Self::PragmaDirective(PragmaDirective::create(variant, semantic))
            }
            ir::SourceUnitMember::ImportClause(variant) => {
                Self::ImportClause(ImportClause::create(variant, semantic))
            }
            ir::SourceUnitMember::ContractDefinition(variant) => {
                Self::ContractDefinition(ContractDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::InterfaceDefinition(variant) => {
                Self::InterfaceDefinition(InterfaceDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::LibraryDefinition(variant) => {
                Self::LibraryDefinition(LibraryDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::StructDefinition(variant) => {
                Self::StructDefinition(StructDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::EnumDefinition(variant) => {
                Self::EnumDefinition(EnumDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::FunctionDefinition(variant) => {
                Self::FunctionDefinition(FunctionDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::ErrorDefinition(variant) => {
                Self::ErrorDefinition(ErrorDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::UserDefinedValueTypeDefinition(variant) => {
                Self::UserDefinedValueTypeDefinition(UserDefinedValueTypeDefinition::create(
                    variant, semantic,
                ))
            }
            ir::SourceUnitMember::UsingDirective(variant) => {
                Self::UsingDirective(UsingDirective::create(variant, semantic))
            }
            ir::SourceUnitMember::EventDefinition(variant) => {
                Self::EventDefinition(EventDefinition::create(variant, semantic))
            }
            ir::SourceUnitMember::ConstantDefinition(variant) => {
                Self::ConstantDefinition(ConstantDefinition::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum StateVariableMutability {
    Mutable,
    Constant,
    Immutable,
    Transient,
}

impl StateVariableMutability {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(
        ir_node: &ir::StateVariableMutability,
        semantic: &SemanticContext,
    ) -> Self {
        match ir_node {
            ir::StateVariableMutability::Mutable => Self::Mutable,
            ir::StateVariableMutability::Constant => Self::Constant,
            ir::StateVariableMutability::Immutable => Self::Immutable,
            ir::StateVariableMutability::Transient => Self::Transient,
        }
    }
}

#[derive(Clone, Copy)]
pub enum StateVariableVisibility {
    Public,
    Private,
    Internal,
}

impl StateVariableVisibility {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(
        ir_node: &ir::StateVariableVisibility,
        semantic: &SemanticContext,
    ) -> Self {
        match ir_node {
            ir::StateVariableVisibility::Public => Self::Public,
            ir::StateVariableVisibility::Private => Self::Private,
            ir::StateVariableVisibility::Internal => Self::Internal,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Statement<'a> {
    IfStatement(IfStatement<'a>),
    ForStatement(ForStatement<'a>),
    WhileStatement(WhileStatement<'a>),
    DoWhileStatement(DoWhileStatement<'a>),
    ContinueStatement(ContinueStatement<'a>),
    BreakStatement(BreakStatement<'a>),
    ReturnStatement(ReturnStatement<'a>),
    EmitStatement(EmitStatement<'a>),
    TryStatement(TryStatement<'a>),
    RevertStatement(RevertStatement<'a>),
    AssemblyStatement(AssemblyStatement<'a>),
    Block(Block<'a>),
    UncheckedBlock(UncheckedBlock<'a>),
    VariableDeclarationStatement(VariableDeclarationStatement<'a>),
    ExpressionStatement(ExpressionStatement<'a>),
}

impl<'a> Statement<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::Statement, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::Statement::IfStatement(variant) => {
                Self::IfStatement(IfStatement::create(variant, semantic))
            }
            ir::Statement::ForStatement(variant) => {
                Self::ForStatement(ForStatement::create(variant, semantic))
            }
            ir::Statement::WhileStatement(variant) => {
                Self::WhileStatement(WhileStatement::create(variant, semantic))
            }
            ir::Statement::DoWhileStatement(variant) => {
                Self::DoWhileStatement(DoWhileStatement::create(variant, semantic))
            }
            ir::Statement::ContinueStatement(variant) => {
                Self::ContinueStatement(ContinueStatement::create(variant, semantic))
            }
            ir::Statement::BreakStatement(variant) => {
                Self::BreakStatement(BreakStatement::create(variant, semantic))
            }
            ir::Statement::ReturnStatement(variant) => {
                Self::ReturnStatement(ReturnStatement::create(variant, semantic))
            }
            ir::Statement::EmitStatement(variant) => {
                Self::EmitStatement(EmitStatement::create(variant, semantic))
            }
            ir::Statement::TryStatement(variant) => {
                Self::TryStatement(TryStatement::create(variant, semantic))
            }
            ir::Statement::RevertStatement(variant) => {
                Self::RevertStatement(RevertStatement::create(variant, semantic))
            }
            ir::Statement::AssemblyStatement(variant) => {
                Self::AssemblyStatement(AssemblyStatement::create(variant, semantic))
            }
            ir::Statement::Block(variant) => Self::Block(Block::create(variant, semantic)),
            ir::Statement::UncheckedBlock(variant) => {
                Self::UncheckedBlock(UncheckedBlock::create(variant, semantic))
            }
            ir::Statement::VariableDeclarationStatement(variant) => {
                Self::VariableDeclarationStatement(VariableDeclarationStatement::create(
                    variant, semantic,
                ))
            }
            ir::Statement::ExpressionStatement(variant) => {
                Self::ExpressionStatement(ExpressionStatement::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum StorageLocation<'a> {
    MemoryKeyword(MemoryKeyword<'a>),
    StorageKeyword(StorageKeyword<'a>),
    CallDataKeyword(CallDataKeyword<'a>),
}

impl<'a> StorageLocation<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::StorageLocation, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::StorageLocation::MemoryKeyword(variant) => {
                Self::MemoryKeyword(MemoryKeyword::create(variant, semantic))
            }
            ir::StorageLocation::StorageKeyword(variant) => {
                Self::StorageKeyword(StorageKeyword::create(variant, semantic))
            }
            ir::StorageLocation::CallDataKeyword(variant) => {
                Self::CallDataKeyword(CallDataKeyword::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum StringExpression<'a> {
    StringLiterals(StringLiterals<'a>),
    HexStringLiterals(HexStringLiterals<'a>),
    UnicodeStringLiterals(UnicodeStringLiterals<'a>),
}

impl<'a> StringExpression<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::StringExpression, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::StringExpression::StringLiterals(variant) => {
                Self::StringLiterals(StringLiterals::create(variant, semantic))
            }
            ir::StringExpression::HexStringLiterals(variant) => {
                Self::HexStringLiterals(HexStringLiterals::create(variant, semantic))
            }
            ir::StringExpression::UnicodeStringLiterals(variant) => {
                Self::UnicodeStringLiterals(UnicodeStringLiterals::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum TypeName<'a> {
    ArrayTypeName(ArrayTypeName<'a>),
    FunctionType(FunctionType<'a>),
    MappingType(MappingType<'a>),
    ElementaryType(ElementaryType<'a>),
    IdentifierPath(IdentifierPath<'a>),
}

impl<'a> TypeName<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::TypeName, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::TypeName::ArrayTypeName(variant) => {
                Self::ArrayTypeName(ArrayTypeName::create(variant, semantic))
            }
            ir::TypeName::FunctionType(variant) => {
                Self::FunctionType(FunctionType::create(variant, semantic))
            }
            ir::TypeName::MappingType(variant) => {
                Self::MappingType(MappingType::create(variant, semantic))
            }
            ir::TypeName::ElementaryType(variant) => {
                Self::ElementaryType(ElementaryType::create(variant, semantic))
            }
            ir::TypeName::IdentifierPath(variant) => {
                Self::IdentifierPath(IdentifierPath::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum UsingClause<'a> {
    IdentifierPath(IdentifierPath<'a>),
    UsingDeconstruction(UsingDeconstruction<'a>),
}

impl<'a> UsingClause<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::UsingClause, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::UsingClause::IdentifierPath(variant) => {
                Self::IdentifierPath(IdentifierPath::create(variant, semantic))
            }
            ir::UsingClause::UsingDeconstruction(variant) => {
                Self::UsingDeconstruction(UsingDeconstruction::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum UsingOperator<'a> {
    Ampersand(Ampersand<'a>),
    Asterisk(Asterisk<'a>),
    BangEqual(BangEqual<'a>),
    Bar(Bar<'a>),
    Caret(Caret<'a>),
    EqualEqual(EqualEqual<'a>),
    GreaterThan(GreaterThan<'a>),
    GreaterThanEqual(GreaterThanEqual<'a>),
    LessThan(LessThan<'a>),
    LessThanEqual(LessThanEqual<'a>),
    Minus(Minus<'a>),
    Percent(Percent<'a>),
    Plus(Plus<'a>),
    Slash(Slash<'a>),
    Tilde(Tilde<'a>),
}

impl<'a> UsingOperator<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::UsingOperator, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::UsingOperator::Ampersand(variant) => {
                Self::Ampersand(Ampersand::create(variant, semantic))
            }
            ir::UsingOperator::Asterisk(variant) => {
                Self::Asterisk(Asterisk::create(variant, semantic))
            }
            ir::UsingOperator::BangEqual(variant) => {
                Self::BangEqual(BangEqual::create(variant, semantic))
            }
            ir::UsingOperator::Bar(variant) => Self::Bar(Bar::create(variant, semantic)),
            ir::UsingOperator::Caret(variant) => Self::Caret(Caret::create(variant, semantic)),
            ir::UsingOperator::EqualEqual(variant) => {
                Self::EqualEqual(EqualEqual::create(variant, semantic))
            }
            ir::UsingOperator::GreaterThan(variant) => {
                Self::GreaterThan(GreaterThan::create(variant, semantic))
            }
            ir::UsingOperator::GreaterThanEqual(variant) => {
                Self::GreaterThanEqual(GreaterThanEqual::create(variant, semantic))
            }
            ir::UsingOperator::LessThan(variant) => {
                Self::LessThan(LessThan::create(variant, semantic))
            }
            ir::UsingOperator::LessThanEqual(variant) => {
                Self::LessThanEqual(LessThanEqual::create(variant, semantic))
            }
            ir::UsingOperator::Minus(variant) => Self::Minus(Minus::create(variant, semantic)),
            ir::UsingOperator::Percent(variant) => {
                Self::Percent(Percent::create(variant, semantic))
            }
            ir::UsingOperator::Plus(variant) => Self::Plus(Plus::create(variant, semantic)),
            ir::UsingOperator::Slash(variant) => Self::Slash(Slash::create(variant, semantic)),
            ir::UsingOperator::Tilde(variant) => Self::Tilde(Tilde::create(variant, semantic)),
        }
    }
}

#[derive(Clone, Copy)]
pub enum UsingTarget<'a> {
    TypeName(TypeName<'a>),
    Asterisk(Asterisk<'a>),
}

impl<'a> UsingTarget<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::UsingTarget, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::UsingTarget::TypeName(variant) => {
                Self::TypeName(TypeName::create(variant, semantic))
            }
            ir::UsingTarget::Asterisk(variant) => {
                Self::Asterisk(Asterisk::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum VariableDeclarationTarget<'a> {
    SingleTypedDeclaration(SingleTypedDeclaration<'a>),
    MultiTypedDeclaration(MultiTypedDeclaration<'a>),
}

impl<'a> VariableDeclarationTarget<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(
        ir_node: &'a ir::VariableDeclarationTarget,
        semantic: &'a SemanticContext,
    ) -> Self {
        match ir_node {
            ir::VariableDeclarationTarget::SingleTypedDeclaration(variant) => {
                Self::SingleTypedDeclaration(SingleTypedDeclaration::create(variant, semantic))
            }
            ir::VariableDeclarationTarget::MultiTypedDeclaration(variant) => {
                Self::MultiTypedDeclaration(MultiTypedDeclaration::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum VersionPragmaComponent {
    Wildcard,
    Unrecognized,
    Number(usize),
}

impl VersionPragmaComponent {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::VersionPragmaComponent, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::VersionPragmaComponent::Wildcard => Self::Wildcard,
            ir::VersionPragmaComponent::Unrecognized => Self::Unrecognized,
            ir::VersionPragmaComponent::Number(variant) => Self::Number(variant.clone()),
        }
    }
}

#[derive(Clone, Copy)]
pub enum VersionPragmaOperator {
    Caret,
    Tilde,
    Equal,
    LessThan,
    LessThanEqual,
    GreaterThan,
    GreaterThanEqual,
}

impl VersionPragmaOperator {
    #[allow(clippy::clone_on_copy)]
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(crate) fn create(ir_node: &ir::VersionPragmaOperator, semantic: &SemanticContext) -> Self {
        match ir_node {
            ir::VersionPragmaOperator::Caret => Self::Caret,
            ir::VersionPragmaOperator::Tilde => Self::Tilde,
            ir::VersionPragmaOperator::Equal => Self::Equal,
            ir::VersionPragmaOperator::LessThan => Self::LessThan,
            ir::VersionPragmaOperator::LessThanEqual => Self::LessThanEqual,
            ir::VersionPragmaOperator::GreaterThan => Self::GreaterThan,
            ir::VersionPragmaOperator::GreaterThanEqual => Self::GreaterThanEqual,
        }
    }
}

#[derive(Clone, Copy)]
pub enum YulExpression<'a> {
    YulFunctionCallExpression(YulFunctionCallExpression<'a>),
    YulLiteral(YulLiteral<'a>),
    YulPath(YulPath<'a>),
}

impl<'a> YulExpression<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::YulExpression, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::YulExpression::YulFunctionCallExpression(variant) => {
                Self::YulFunctionCallExpression(YulFunctionCallExpression::create(
                    variant, semantic,
                ))
            }
            ir::YulExpression::YulLiteral(variant) => {
                Self::YulLiteral(YulLiteral::create(variant, semantic))
            }
            ir::YulExpression::YulPath(variant) => {
                Self::YulPath(YulPath::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum YulLiteral<'a> {
    TrueKeyword(TrueKeyword<'a>),
    FalseKeyword(FalseKeyword<'a>),
    DecimalLiteral(DecimalLiteral<'a>),
    HexLiteral(HexLiteral<'a>),
    HexStringLiteral(HexStringLiteral<'a>),
    StringLiteral(StringLiteral<'a>),
}

impl<'a> YulLiteral<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::YulLiteral, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::YulLiteral::TrueKeyword(variant) => {
                Self::TrueKeyword(TrueKeyword::create(variant, semantic))
            }
            ir::YulLiteral::FalseKeyword(variant) => {
                Self::FalseKeyword(FalseKeyword::create(variant, semantic))
            }
            ir::YulLiteral::DecimalLiteral(variant) => {
                Self::DecimalLiteral(DecimalLiteral::create(variant, semantic))
            }
            ir::YulLiteral::HexLiteral(variant) => {
                Self::HexLiteral(HexLiteral::create(variant, semantic))
            }
            ir::YulLiteral::HexStringLiteral(variant) => {
                Self::HexStringLiteral(HexStringLiteral::create(variant, semantic))
            }
            ir::YulLiteral::StringLiteral(variant) => {
                Self::StringLiteral(StringLiteral::create(variant, semantic))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum YulStatement<'a> {
    YulBlock(YulBlock<'a>),
    YulFunctionDefinition(YulFunctionDefinition<'a>),
    YulIfStatement(YulIfStatement<'a>),
    YulForStatement(YulForStatement<'a>),
    YulSwitchStatement(YulSwitchStatement<'a>),
    YulLeaveStatement(YulLeaveStatement<'a>),
    YulBreakStatement(YulBreakStatement<'a>),
    YulContinueStatement(YulContinueStatement<'a>),
    YulVariableAssignmentStatement(YulVariableAssignmentStatement<'a>),
    YulVariableDeclarationStatement(YulVariableDeclarationStatement<'a>),
    YulExpression(YulExpression<'a>),
}

impl<'a> YulStatement<'a> {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn create(ir_node: &'a ir::YulStatement, semantic: &'a SemanticContext) -> Self {
        match ir_node {
            ir::YulStatement::YulBlock(variant) => {
                Self::YulBlock(YulBlock::create(variant, semantic))
            }
            ir::YulStatement::YulFunctionDefinition(variant) => {
                Self::YulFunctionDefinition(YulFunctionDefinition::create(variant, semantic))
            }
            ir::YulStatement::YulIfStatement(variant) => {
                Self::YulIfStatement(YulIfStatement::create(variant, semantic))
            }
            ir::YulStatement::YulForStatement(variant) => {
                Self::YulForStatement(YulForStatement::create(variant, semantic))
            }
            ir::YulStatement::YulSwitchStatement(variant) => {
                Self::YulSwitchStatement(YulSwitchStatement::create(variant, semantic))
            }
            ir::YulStatement::YulLeaveStatement(variant) => {
                Self::YulLeaveStatement(YulLeaveStatement::create(variant, semantic))
            }
            ir::YulStatement::YulBreakStatement(variant) => {
                Self::YulBreakStatement(YulBreakStatement::create(variant, semantic))
            }
            ir::YulStatement::YulContinueStatement(variant) => {
                Self::YulContinueStatement(YulContinueStatement::create(variant, semantic))
            }
            ir::YulStatement::YulVariableAssignmentStatement(variant) => {
                Self::YulVariableAssignmentStatement(YulVariableAssignmentStatement::create(
                    variant, semantic,
                ))
            }
            ir::YulStatement::YulVariableDeclarationStatement(variant) => {
                Self::YulVariableDeclarationStatement(YulVariableDeclarationStatement::create(
                    variant, semantic,
                ))
            }
            ir::YulStatement::YulExpression(variant) => {
                Self::YulExpression(YulExpression::create(variant, semantic))
            }
        }
    }
}

//
// Repeated & Separated
//

pub type ArrayValues<'a> = ArrayValuesStruct<'a>;

#[derive(Clone, Copy)]
pub struct ArrayValuesStruct<'a> {
    ir_nodes: &'a ir::ArrayValues,
    semantic: &'a SemanticContext,
}

impl<'a> ArrayValuesStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::ArrayValues, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::ArrayValues {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Expression<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Expression::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type CallOptions<'a> = CallOptionsStruct<'a>;

#[derive(Clone, Copy)]
pub struct CallOptionsStruct<'a> {
    ir_nodes: &'a ir::CallOptions,
    semantic: &'a SemanticContext,
}

impl<'a> CallOptionsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::CallOptions, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::CallOptions {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = NamedArgument<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| NamedArgument::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type CatchClauses<'a> = CatchClausesStruct<'a>;

#[derive(Clone, Copy)]
pub struct CatchClausesStruct<'a> {
    ir_nodes: &'a ir::CatchClauses,
    semantic: &'a SemanticContext,
}

impl<'a> CatchClausesStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::CatchClauses, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::CatchClauses {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = CatchClause<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| CatchClause::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type ContractMembers<'a> = ContractMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct ContractMembersStruct<'a> {
    ir_nodes: &'a ir::ContractMembers,
    semantic: &'a SemanticContext,
}

impl<'a> ContractMembersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::ContractMembers, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::ContractMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = ContractMember<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| ContractMember::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type EnumMembers<'a> = EnumMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct EnumMembersStruct<'a> {
    ir_nodes: &'a ir::EnumMembers,
    semantic: &'a SemanticContext,
}

impl<'a> EnumMembersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::EnumMembers, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::EnumMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Identifier<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Identifier::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type HexStringLiterals<'a> = HexStringLiteralsStruct<'a>;

#[derive(Clone, Copy)]
pub struct HexStringLiteralsStruct<'a> {
    ir_nodes: &'a ir::HexStringLiterals,
    semantic: &'a SemanticContext,
}

impl<'a> HexStringLiteralsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::HexStringLiterals,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::HexStringLiterals {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = HexStringLiteral<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| HexStringLiteral::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type IdentifierPath<'a> = IdentifierPathStruct<'a>;

#[derive(Clone, Copy)]
pub struct IdentifierPathStruct<'a> {
    ir_nodes: &'a ir::IdentifierPath,
    semantic: &'a SemanticContext,
}

impl<'a> IdentifierPathStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::IdentifierPath, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::IdentifierPath {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Identifier<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Identifier::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type ImportDeconstructionSymbols<'a> = ImportDeconstructionSymbolsStruct<'a>;

#[derive(Clone, Copy)]
pub struct ImportDeconstructionSymbolsStruct<'a> {
    ir_nodes: &'a ir::ImportDeconstructionSymbols,
    semantic: &'a SemanticContext,
}

impl<'a> ImportDeconstructionSymbolsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::ImportDeconstructionSymbols,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::ImportDeconstructionSymbols {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = ImportDeconstructionSymbol<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| ImportDeconstructionSymbol::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type InheritanceTypes<'a> = InheritanceTypesStruct<'a>;

#[derive(Clone, Copy)]
pub struct InheritanceTypesStruct<'a> {
    ir_nodes: &'a ir::InheritanceTypes,
    semantic: &'a SemanticContext,
}

impl<'a> InheritanceTypesStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::InheritanceTypes,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::InheritanceTypes {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = InheritanceType<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| InheritanceType::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type InterfaceMembers<'a> = InterfaceMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct InterfaceMembersStruct<'a> {
    ir_nodes: &'a ir::InterfaceMembers,
    semantic: &'a SemanticContext,
}

impl<'a> InterfaceMembersStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::InterfaceMembers,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::InterfaceMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = ContractMember<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| ContractMember::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type LibraryMembers<'a> = LibraryMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct LibraryMembersStruct<'a> {
    ir_nodes: &'a ir::LibraryMembers,
    semantic: &'a SemanticContext,
}

impl<'a> LibraryMembersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::LibraryMembers, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::LibraryMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = ContractMember<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| ContractMember::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type ModifierInvocations<'a> = ModifierInvocationsStruct<'a>;

#[derive(Clone, Copy)]
pub struct ModifierInvocationsStruct<'a> {
    ir_nodes: &'a ir::ModifierInvocations,
    semantic: &'a SemanticContext,
}

impl<'a> ModifierInvocationsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::ModifierInvocations,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::ModifierInvocations {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = ModifierInvocation<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| ModifierInvocation::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type MultiTypedDeclarationElements<'a> = MultiTypedDeclarationElementsStruct<'a>;

#[derive(Clone, Copy)]
pub struct MultiTypedDeclarationElementsStruct<'a> {
    ir_nodes: &'a ir::MultiTypedDeclarationElements,
    semantic: &'a SemanticContext,
}

impl<'a> MultiTypedDeclarationElementsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::MultiTypedDeclarationElements,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::MultiTypedDeclarationElements {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = MultiTypedDeclarationElement<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| MultiTypedDeclarationElement::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type NamedArguments<'a> = NamedArgumentsStruct<'a>;

#[derive(Clone, Copy)]
pub struct NamedArgumentsStruct<'a> {
    ir_nodes: &'a ir::NamedArguments,
    semantic: &'a SemanticContext,
}

impl<'a> NamedArgumentsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::NamedArguments, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::NamedArguments {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = NamedArgument<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| NamedArgument::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type OverridePaths<'a> = OverridePathsStruct<'a>;

#[derive(Clone, Copy)]
pub struct OverridePathsStruct<'a> {
    ir_nodes: &'a ir::OverridePaths,
    semantic: &'a SemanticContext,
}

impl<'a> OverridePathsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::OverridePaths, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::OverridePaths {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = IdentifierPath<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| IdentifierPath::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type Parameters<'a> = ParametersStruct<'a>;

#[derive(Clone, Copy)]
pub struct ParametersStruct<'a> {
    ir_nodes: &'a ir::Parameters,
    semantic: &'a SemanticContext,
}

impl<'a> ParametersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::Parameters, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::Parameters {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Parameter<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Parameter::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type PositionalArguments<'a> = PositionalArgumentsStruct<'a>;

#[derive(Clone, Copy)]
pub struct PositionalArgumentsStruct<'a> {
    ir_nodes: &'a ir::PositionalArguments,
    semantic: &'a SemanticContext,
}

impl<'a> PositionalArgumentsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::PositionalArguments,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::PositionalArguments {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Expression<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Expression::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type SourceUnitMembers<'a> = SourceUnitMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct SourceUnitMembersStruct<'a> {
    ir_nodes: &'a ir::SourceUnitMembers,
    semantic: &'a SemanticContext,
}

impl<'a> SourceUnitMembersStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::SourceUnitMembers,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::SourceUnitMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = SourceUnitMember<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| SourceUnitMember::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type Statements<'a> = StatementsStruct<'a>;

#[derive(Clone, Copy)]
pub struct StatementsStruct<'a> {
    ir_nodes: &'a ir::Statements,
    semantic: &'a SemanticContext,
}

impl<'a> StatementsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::Statements, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::Statements {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Statement<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Statement::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type StringLiterals<'a> = StringLiteralsStruct<'a>;

#[derive(Clone, Copy)]
pub struct StringLiteralsStruct<'a> {
    ir_nodes: &'a ir::StringLiterals,
    semantic: &'a SemanticContext,
}

impl<'a> StringLiteralsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::StringLiterals, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::StringLiterals {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = StringLiteral<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| StringLiteral::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type StructMembers<'a> = StructMembersStruct<'a>;

#[derive(Clone, Copy)]
pub struct StructMembersStruct<'a> {
    ir_nodes: &'a ir::StructMembers,
    semantic: &'a SemanticContext,
}

impl<'a> StructMembersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::StructMembers, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::StructMembers {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = StructMember<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| StructMember::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type TupleValues<'a> = TupleValuesStruct<'a>;

#[derive(Clone, Copy)]
pub struct TupleValuesStruct<'a> {
    ir_nodes: &'a ir::TupleValues,
    semantic: &'a SemanticContext,
}

impl<'a> TupleValuesStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::TupleValues, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::TupleValues {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = TupleValue<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| TupleValue::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type UnicodeStringLiterals<'a> = UnicodeStringLiteralsStruct<'a>;

#[derive(Clone, Copy)]
pub struct UnicodeStringLiteralsStruct<'a> {
    ir_nodes: &'a ir::UnicodeStringLiterals,
    semantic: &'a SemanticContext,
}

impl<'a> UnicodeStringLiteralsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::UnicodeStringLiterals,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::UnicodeStringLiterals {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = UnicodeStringLiteral<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| UnicodeStringLiteral::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type UsingDeconstructionSymbols<'a> = UsingDeconstructionSymbolsStruct<'a>;

#[derive(Clone, Copy)]
pub struct UsingDeconstructionSymbolsStruct<'a> {
    ir_nodes: &'a ir::UsingDeconstructionSymbols,
    semantic: &'a SemanticContext,
}

impl<'a> UsingDeconstructionSymbolsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::UsingDeconstructionSymbols,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::UsingDeconstructionSymbols {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = UsingDeconstructionSymbol<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| UsingDeconstructionSymbol::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type VersionPragmaExpressionSet<'a> = VersionPragmaExpressionSetStruct<'a>;

#[derive(Clone, Copy)]
pub struct VersionPragmaExpressionSetStruct<'a> {
    ir_nodes: &'a ir::VersionPragmaExpressionSet,
    semantic: &'a SemanticContext,
}

impl<'a> VersionPragmaExpressionSetStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::VersionPragmaExpressionSet,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::VersionPragmaExpressionSet {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = VersionPragmaComparator<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| VersionPragmaComparator::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type VersionPragmaExpressionSets<'a> = VersionPragmaExpressionSetsStruct<'a>;

#[derive(Clone, Copy)]
pub struct VersionPragmaExpressionSetsStruct<'a> {
    ir_nodes: &'a ir::VersionPragmaExpressionSets,
    semantic: &'a SemanticContext,
}

impl<'a> VersionPragmaExpressionSetsStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::VersionPragmaExpressionSets,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::VersionPragmaExpressionSets {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = VersionPragmaExpressionSet<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| VersionPragmaExpressionSet::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type VersionPragmaSpecifier<'a> = VersionPragmaSpecifierStruct<'a>;

#[derive(Clone, Copy)]
pub struct VersionPragmaSpecifierStruct<'a> {
    ir_nodes: &'a ir::VersionPragmaSpecifier,
    semantic: &'a SemanticContext,
}

impl<'a> VersionPragmaSpecifierStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::VersionPragmaSpecifier,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::VersionPragmaSpecifier {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = VersionPragmaComponent> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| VersionPragmaComponent::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulArguments<'a> = YulArgumentsStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulArgumentsStruct<'a> {
    ir_nodes: &'a ir::YulArguments,
    semantic: &'a SemanticContext,
}

impl<'a> YulArgumentsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulArguments, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulArguments {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = YulExpression<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| YulExpression::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulParameters<'a> = YulParametersStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulParametersStruct<'a> {
    ir_nodes: &'a ir::YulParameters,
    semantic: &'a SemanticContext,
}

impl<'a> YulParametersStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulParameters, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulParameters {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Identifier<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Identifier::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulPath<'a> = YulPathStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulPathStruct<'a> {
    ir_nodes: &'a ir::YulPath,
    semantic: &'a SemanticContext,
}

impl<'a> YulPathStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulPath, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulPath {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Identifier<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Identifier::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulPaths<'a> = YulPathsStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulPathsStruct<'a> {
    ir_nodes: &'a ir::YulPaths,
    semantic: &'a SemanticContext,
}

impl<'a> YulPathsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulPaths, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulPaths {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = YulPath<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| YulPath::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulStatements<'a> = YulStatementsStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulStatementsStruct<'a> {
    ir_nodes: &'a ir::YulStatements,
    semantic: &'a SemanticContext,
}

impl<'a> YulStatementsStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulStatements, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulStatements {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = YulStatement<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| YulStatement::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulValueCases<'a> = YulValueCasesStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulValueCasesStruct<'a> {
    ir_nodes: &'a ir::YulValueCases,
    semantic: &'a SemanticContext,
}

impl<'a> YulValueCasesStruct<'a> {
    pub(crate) fn create(ir_nodes: &'a ir::YulValueCases, semantic: &'a SemanticContext) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulValueCases {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = YulValueCase<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| YulValueCase::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}
pub type YulVariableNames<'a> = YulVariableNamesStruct<'a>;

#[derive(Clone, Copy)]
pub struct YulVariableNamesStruct<'a> {
    ir_nodes: &'a ir::YulVariableNames,
    semantic: &'a SemanticContext,
}

impl<'a> YulVariableNamesStruct<'a> {
    pub(crate) fn create(
        ir_nodes: &'a ir::YulVariableNames,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_nodes, semantic }
    }

    pub(crate) fn ir_nodes(&self) -> &'a ir::YulVariableNames {
        self.ir_nodes
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn iter(&self) -> impl Iterator<Item = Identifier<'a>> + use<'a> {
        let semantic = self.semantic;
        self.ir_nodes
            .iter()
            .map(move |ir_node| Identifier::create(ir_node, semantic))
    }

    pub fn len(&self) -> usize {
        self.ir_nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ir_nodes.is_empty()
    }
}

//
// Terminals
//

pub type Ampersand<'a> = AmpersandStruct<'a>;

#[derive(Clone, Copy)]
pub struct AmpersandStruct<'a> {
    ir_node: &'a ir::Ampersand,
    semantic: &'a SemanticContext,
}

impl<'a> AmpersandStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Ampersand, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Ampersand {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AmpersandEqual<'a> = AmpersandEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct AmpersandEqualStruct<'a> {
    ir_node: &'a ir::AmpersandEqual,
    semantic: &'a SemanticContext,
}

impl<'a> AmpersandEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::AmpersandEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AmpersandEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Asterisk<'a> = AsteriskStruct<'a>;

#[derive(Clone, Copy)]
pub struct AsteriskStruct<'a> {
    ir_node: &'a ir::Asterisk,
    semantic: &'a SemanticContext,
}

impl<'a> AsteriskStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Asterisk, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Asterisk {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type AsteriskEqual<'a> = AsteriskEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct AsteriskEqualStruct<'a> {
    ir_node: &'a ir::AsteriskEqual,
    semantic: &'a SemanticContext,
}

impl<'a> AsteriskEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::AsteriskEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::AsteriskEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Bang<'a> = BangStruct<'a>;

#[derive(Clone, Copy)]
pub struct BangStruct<'a> {
    ir_node: &'a ir::Bang,
    semantic: &'a SemanticContext,
}

impl<'a> BangStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Bang, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Bang {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BangEqual<'a> = BangEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct BangEqualStruct<'a> {
    ir_node: &'a ir::BangEqual,
    semantic: &'a SemanticContext,
}

impl<'a> BangEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::BangEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BangEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Bar<'a> = BarStruct<'a>;

#[derive(Clone, Copy)]
pub struct BarStruct<'a> {
    ir_node: &'a ir::Bar,
    semantic: &'a SemanticContext,
}

impl<'a> BarStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Bar, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Bar {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BarEqual<'a> = BarEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct BarEqualStruct<'a> {
    ir_node: &'a ir::BarEqual,
    semantic: &'a SemanticContext,
}

impl<'a> BarEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::BarEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BarEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BoolKeyword<'a> = BoolKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct BoolKeywordStruct<'a> {
    ir_node: &'a ir::BoolKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> BoolKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::BoolKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BoolKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type BytesKeyword<'a> = BytesKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct BytesKeywordStruct<'a> {
    ir_node: &'a ir::BytesKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> BytesKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::BytesKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::BytesKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type CallDataKeyword<'a> = CallDataKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct CallDataKeywordStruct<'a> {
    ir_node: &'a ir::CallDataKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> CallDataKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::CallDataKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::CallDataKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Caret<'a> = CaretStruct<'a>;

#[derive(Clone, Copy)]
pub struct CaretStruct<'a> {
    ir_node: &'a ir::Caret,
    semantic: &'a SemanticContext,
}

impl<'a> CaretStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Caret, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Caret {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type CaretEqual<'a> = CaretEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct CaretEqualStruct<'a> {
    ir_node: &'a ir::CaretEqual,
    semantic: &'a SemanticContext,
}

impl<'a> CaretEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::CaretEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::CaretEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type DaysKeyword<'a> = DaysKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct DaysKeywordStruct<'a> {
    ir_node: &'a ir::DaysKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> DaysKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::DaysKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::DaysKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type DecimalLiteral<'a> = DecimalLiteralStruct<'a>;

#[derive(Clone, Copy)]
pub struct DecimalLiteralStruct<'a> {
    ir_node: &'a ir::DecimalLiteral,
    semantic: &'a SemanticContext,
}

impl<'a> DecimalLiteralStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::DecimalLiteral, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::DecimalLiteral {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type DeleteKeyword<'a> = DeleteKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct DeleteKeywordStruct<'a> {
    ir_node: &'a ir::DeleteKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> DeleteKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::DeleteKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::DeleteKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Equal<'a> = EqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct EqualStruct<'a> {
    ir_node: &'a ir::Equal,
    semantic: &'a SemanticContext,
}

impl<'a> EqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Equal, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Equal {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EqualEqual<'a> = EqualEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct EqualEqualStruct<'a> {
    ir_node: &'a ir::EqualEqual,
    semantic: &'a SemanticContext,
}

impl<'a> EqualEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::EqualEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EqualEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type EtherKeyword<'a> = EtherKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct EtherKeywordStruct<'a> {
    ir_node: &'a ir::EtherKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> EtherKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::EtherKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::EtherKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FalseKeyword<'a> = FalseKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct FalseKeywordStruct<'a> {
    ir_node: &'a ir::FalseKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> FalseKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::FalseKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FalseKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type FixedKeyword<'a> = FixedKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct FixedKeywordStruct<'a> {
    ir_node: &'a ir::FixedKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> FixedKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::FixedKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::FixedKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThan<'a> = GreaterThanStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanStruct<'a> {
    ir_node: &'a ir::GreaterThan,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::GreaterThan, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThan {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThanEqual<'a> = GreaterThanEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanEqualStruct<'a> {
    ir_node: &'a ir::GreaterThanEqual,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::GreaterThanEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThanEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThanGreaterThan<'a> = GreaterThanGreaterThanStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanGreaterThanStruct<'a> {
    ir_node: &'a ir::GreaterThanGreaterThan,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanGreaterThanStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::GreaterThanGreaterThan,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThanGreaterThan {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThanGreaterThanEqual<'a> = GreaterThanGreaterThanEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanGreaterThanEqualStruct<'a> {
    ir_node: &'a ir::GreaterThanGreaterThanEqual,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanGreaterThanEqualStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::GreaterThanGreaterThanEqual,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThanGreaterThanEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThanGreaterThanGreaterThan<'a> = GreaterThanGreaterThanGreaterThanStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanGreaterThanGreaterThanStruct<'a> {
    ir_node: &'a ir::GreaterThanGreaterThanGreaterThan,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanGreaterThanGreaterThanStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::GreaterThanGreaterThanGreaterThan,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThanGreaterThanGreaterThan {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GreaterThanGreaterThanGreaterThanEqual<'a> =
    GreaterThanGreaterThanGreaterThanEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct GreaterThanGreaterThanGreaterThanEqualStruct<'a> {
    ir_node: &'a ir::GreaterThanGreaterThanGreaterThanEqual,
    semantic: &'a SemanticContext,
}

impl<'a> GreaterThanGreaterThanGreaterThanEqualStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::GreaterThanGreaterThanGreaterThanEqual,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GreaterThanGreaterThanGreaterThanEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type GweiKeyword<'a> = GweiKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct GweiKeywordStruct<'a> {
    ir_node: &'a ir::GweiKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> GweiKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::GweiKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::GweiKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type HexLiteral<'a> = HexLiteralStruct<'a>;

#[derive(Clone, Copy)]
pub struct HexLiteralStruct<'a> {
    ir_node: &'a ir::HexLiteral,
    semantic: &'a SemanticContext,
}

impl<'a> HexLiteralStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::HexLiteral, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::HexLiteral {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type HexStringLiteral<'a> = HexStringLiteralStruct<'a>;

#[derive(Clone, Copy)]
pub struct HexStringLiteralStruct<'a> {
    ir_node: &'a ir::HexStringLiteral,
    semantic: &'a SemanticContext,
}

impl<'a> HexStringLiteralStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::HexStringLiteral, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::HexStringLiteral {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type HoursKeyword<'a> = HoursKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct HoursKeywordStruct<'a> {
    ir_node: &'a ir::HoursKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> HoursKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::HoursKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::HoursKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Identifier<'a> = IdentifierStruct<'a>;

#[derive(Clone, Copy)]
pub struct IdentifierStruct<'a> {
    ir_node: &'a ir::Identifier,
    semantic: &'a SemanticContext,
}

impl<'a> IdentifierStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Identifier, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Identifier {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type IntKeyword<'a> = IntKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct IntKeywordStruct<'a> {
    ir_node: &'a ir::IntKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> IntKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::IntKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::IntKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type LessThan<'a> = LessThanStruct<'a>;

#[derive(Clone, Copy)]
pub struct LessThanStruct<'a> {
    ir_node: &'a ir::LessThan,
    semantic: &'a SemanticContext,
}

impl<'a> LessThanStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::LessThan, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::LessThan {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type LessThanEqual<'a> = LessThanEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct LessThanEqualStruct<'a> {
    ir_node: &'a ir::LessThanEqual,
    semantic: &'a SemanticContext,
}

impl<'a> LessThanEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::LessThanEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::LessThanEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type LessThanLessThan<'a> = LessThanLessThanStruct<'a>;

#[derive(Clone, Copy)]
pub struct LessThanLessThanStruct<'a> {
    ir_node: &'a ir::LessThanLessThan,
    semantic: &'a SemanticContext,
}

impl<'a> LessThanLessThanStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::LessThanLessThan, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::LessThanLessThan {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type LessThanLessThanEqual<'a> = LessThanLessThanEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct LessThanLessThanEqualStruct<'a> {
    ir_node: &'a ir::LessThanLessThanEqual,
    semantic: &'a SemanticContext,
}

impl<'a> LessThanLessThanEqualStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::LessThanLessThanEqual,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::LessThanLessThanEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MemoryKeyword<'a> = MemoryKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct MemoryKeywordStruct<'a> {
    ir_node: &'a ir::MemoryKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> MemoryKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::MemoryKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MemoryKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Minus<'a> = MinusStruct<'a>;

#[derive(Clone, Copy)]
pub struct MinusStruct<'a> {
    ir_node: &'a ir::Minus,
    semantic: &'a SemanticContext,
}

impl<'a> MinusStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Minus, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Minus {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MinusEqual<'a> = MinusEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct MinusEqualStruct<'a> {
    ir_node: &'a ir::MinusEqual,
    semantic: &'a SemanticContext,
}

impl<'a> MinusEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::MinusEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MinusEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MinusMinus<'a> = MinusMinusStruct<'a>;

#[derive(Clone, Copy)]
pub struct MinusMinusStruct<'a> {
    ir_node: &'a ir::MinusMinus,
    semantic: &'a SemanticContext,
}

impl<'a> MinusMinusStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::MinusMinus, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MinusMinus {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type MinutesKeyword<'a> = MinutesKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct MinutesKeywordStruct<'a> {
    ir_node: &'a ir::MinutesKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> MinutesKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::MinutesKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::MinutesKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PayableKeyword<'a> = PayableKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct PayableKeywordStruct<'a> {
    ir_node: &'a ir::PayableKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> PayableKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::PayableKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PayableKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Percent<'a> = PercentStruct<'a>;

#[derive(Clone, Copy)]
pub struct PercentStruct<'a> {
    ir_node: &'a ir::Percent,
    semantic: &'a SemanticContext,
}

impl<'a> PercentStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Percent, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Percent {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PercentEqual<'a> = PercentEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct PercentEqualStruct<'a> {
    ir_node: &'a ir::PercentEqual,
    semantic: &'a SemanticContext,
}

impl<'a> PercentEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::PercentEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PercentEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Plus<'a> = PlusStruct<'a>;

#[derive(Clone, Copy)]
pub struct PlusStruct<'a> {
    ir_node: &'a ir::Plus,
    semantic: &'a SemanticContext,
}

impl<'a> PlusStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Plus, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Plus {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PlusEqual<'a> = PlusEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct PlusEqualStruct<'a> {
    ir_node: &'a ir::PlusEqual,
    semantic: &'a SemanticContext,
}

impl<'a> PlusEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::PlusEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PlusEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type PlusPlus<'a> = PlusPlusStruct<'a>;

#[derive(Clone, Copy)]
pub struct PlusPlusStruct<'a> {
    ir_node: &'a ir::PlusPlus,
    semantic: &'a SemanticContext,
}

impl<'a> PlusPlusStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::PlusPlus, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::PlusPlus {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type SecondsKeyword<'a> = SecondsKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct SecondsKeywordStruct<'a> {
    ir_node: &'a ir::SecondsKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> SecondsKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::SecondsKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::SecondsKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Semicolon<'a> = SemicolonStruct<'a>;

#[derive(Clone, Copy)]
pub struct SemicolonStruct<'a> {
    ir_node: &'a ir::Semicolon,
    semantic: &'a SemanticContext,
}

impl<'a> SemicolonStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Semicolon, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Semicolon {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Slash<'a> = SlashStruct<'a>;

#[derive(Clone, Copy)]
pub struct SlashStruct<'a> {
    ir_node: &'a ir::Slash,
    semantic: &'a SemanticContext,
}

impl<'a> SlashStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Slash, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Slash {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type SlashEqual<'a> = SlashEqualStruct<'a>;

#[derive(Clone, Copy)]
pub struct SlashEqualStruct<'a> {
    ir_node: &'a ir::SlashEqual,
    semantic: &'a SemanticContext,
}

impl<'a> SlashEqualStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::SlashEqual, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::SlashEqual {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StorageKeyword<'a> = StorageKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct StorageKeywordStruct<'a> {
    ir_node: &'a ir::StorageKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> StorageKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::StorageKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StorageKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StringKeyword<'a> = StringKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct StringKeywordStruct<'a> {
    ir_node: &'a ir::StringKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> StringKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::StringKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StringKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type StringLiteral<'a> = StringLiteralStruct<'a>;

#[derive(Clone, Copy)]
pub struct StringLiteralStruct<'a> {
    ir_node: &'a ir::StringLiteral,
    semantic: &'a SemanticContext,
}

impl<'a> StringLiteralStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::StringLiteral, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::StringLiteral {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type SuperKeyword<'a> = SuperKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct SuperKeywordStruct<'a> {
    ir_node: &'a ir::SuperKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> SuperKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::SuperKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::SuperKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type ThisKeyword<'a> = ThisKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct ThisKeywordStruct<'a> {
    ir_node: &'a ir::ThisKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> ThisKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::ThisKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::ThisKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type Tilde<'a> = TildeStruct<'a>;

#[derive(Clone, Copy)]
pub struct TildeStruct<'a> {
    ir_node: &'a ir::Tilde,
    semantic: &'a SemanticContext,
}

impl<'a> TildeStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::Tilde, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::Tilde {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type TrueKeyword<'a> = TrueKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct TrueKeywordStruct<'a> {
    ir_node: &'a ir::TrueKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> TrueKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::TrueKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::TrueKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UfixedKeyword<'a> = UfixedKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct UfixedKeywordStruct<'a> {
    ir_node: &'a ir::UfixedKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> UfixedKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::UfixedKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UfixedKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UintKeyword<'a> = UintKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct UintKeywordStruct<'a> {
    ir_node: &'a ir::UintKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> UintKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::UintKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UintKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type UnicodeStringLiteral<'a> = UnicodeStringLiteralStruct<'a>;

#[derive(Clone, Copy)]
pub struct UnicodeStringLiteralStruct<'a> {
    ir_node: &'a ir::UnicodeStringLiteral,
    semantic: &'a SemanticContext,
}

impl<'a> UnicodeStringLiteralStruct<'a> {
    pub(crate) fn create(
        ir_node: &'a ir::UnicodeStringLiteral,
        semantic: &'a SemanticContext,
    ) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::UnicodeStringLiteral {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type WeeksKeyword<'a> = WeeksKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct WeeksKeywordStruct<'a> {
    ir_node: &'a ir::WeeksKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> WeeksKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::WeeksKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::WeeksKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}

pub type WeiKeyword<'a> = WeiKeywordStruct<'a>;

#[derive(Clone, Copy)]
pub struct WeiKeywordStruct<'a> {
    ir_node: &'a ir::WeiKeyword,
    semantic: &'a SemanticContext,
}

impl<'a> WeiKeywordStruct<'a> {
    pub(crate) fn create(ir_node: &'a ir::WeiKeyword, semantic: &'a SemanticContext) -> Self {
        Self { ir_node, semantic }
    }

    pub(crate) fn ir_node(&self) -> &'a ir::WeiKeyword {
        self.ir_node
    }

    pub(crate) fn semantic(&self) -> &'a SemanticContext {
        self.semantic
    }

    pub fn node_id(&self) -> NodeId {
        self.ir_node.id()
    }

    pub fn unparse(&self) -> &'a str {
        self.ir_node.unparse()
    }

    pub fn get_type(&self) -> Option<Type<'a>> {
        Type::try_create_for_node_id(self.ir_node.id(), self.semantic)
    }

    pub fn get_file_id(&self) -> &'a FileId {
        self.semantic.file_id_from_node_id(self.ir_node.id())
    }

    pub fn get_text_range(&self) -> &'a Range<usize> {
        &self.ir_node.range
    }
}
