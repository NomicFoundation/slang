// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

#![allow(clippy::wildcard_imports)]

use std::ops::Range;

use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_ir::ir::{NodeIdentity, TextRange};

use super::nodes::*;

/// A trait for AST nodes that can report their location in the source.
///
/// It returns `None` for nodes that can be legitimately
/// empty, ie. collections (eg. the positional arguments of `f()`),
/// and for nodes that are not represented in the source code,
/// ie. unit and external variants.
pub trait NodeLocation<'a> {
    /// Returns the ID of the file this node belongs to, or `None` if the node
    /// is empty or not represented in the source code.
    ///
    /// Each call looks it up in the files of the compilation.
    fn calculate_file_id(&self) -> Option<&'a FileId>;

    /// Returns the text range of this node, or `None` if the node is empty
    /// or not represented in the source code.
    fn calculate_text_range(&self) -> Option<Range<usize>>;
}

impl<'a> NodeLocation<'a> for AbicoderPragmaStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AdditiveExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AddressTypeStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AndExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ArrayExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ArrayTypeNameStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AssemblyStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AssignmentExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BitwiseAndExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BitwiseOrExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BitwiseXorExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BlockStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BreakStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for CallOptionsExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for CatchClauseStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ConditionalExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ConstantDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ContinueStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ContractDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for DecimalNumberExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for DoWhileStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EmitStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EnumDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EqualityExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ErrorDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EventDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ExperimentalPragmaStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ExponentiationExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ExpressionStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ForStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FunctionAttributesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FunctionCallExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FunctionDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FunctionTypeStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FunctionTypeAttributesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for HexNumberExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for IfStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ImportDeconstructionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ImportDeconstructionSymbolStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for IndexAccessExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for InequalityExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for InheritanceTypeStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for InterfaceDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for LibraryDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MappingTypeStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MemberAccessExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ModifierAttributesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ModifierDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ModifierInvocationStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MultiTypedDeclarationStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MultiTypedDeclarationElementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MultiplicativeExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for NamedArgumentStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for NewExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for OrExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ParameterStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PathImportStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PostfixExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PragmaDirectiveStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PrefixExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ReturnStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for RevertStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ShiftExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SingleTypedDeclarationStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SourceUnitStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StateVariableAttributesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StateVariableDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StructDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StructMemberStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TryStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TupleExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TupleValueStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TypeExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UncheckedBlockStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UserDefinedValueTypeDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UsingDeconstructionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UsingDeconstructionSymbolStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UsingDirectiveStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for VariableDeclarationStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for VariableDeclarationStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaComparatorStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for WhileStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulBlockStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulBreakStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulContinueStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulDefaultCaseStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulForStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulFunctionCallExpressionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulFunctionDefinitionStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulIfStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulLeaveStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulSwitchStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulValueCaseStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulVariableAssignmentStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulVariableDeclarationStatementStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for YulVariableDeclarationValueStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AbicoderVersion {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            AbicoderVersion::V1 => None,

            AbicoderVersion::V2 => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            AbicoderVersion::V1 => None,

            AbicoderVersion::V2 => None,
        }
    }
}

impl<'a> NodeLocation<'a> for AdditiveExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            AdditiveExpressionOperator::Minus(inner) => inner.calculate_file_id(),

            AdditiveExpressionOperator::Plus(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            AdditiveExpressionOperator::Minus(inner) => inner.calculate_text_range(),

            AdditiveExpressionOperator::Plus(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ArgumentsDeclaration<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ArgumentsDeclaration::PositionalArguments(inner) => inner.calculate_file_id(),

            ArgumentsDeclaration::NamedArguments(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ArgumentsDeclaration::PositionalArguments(inner) => inner.calculate_text_range(),

            ArgumentsDeclaration::NamedArguments(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for AssignmentExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            AssignmentExpressionOperator::AmpersandEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::AsteriskEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::BarEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::CaretEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::Equal(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::GreaterThanGreaterThanEqual(inner) => {
                inner.calculate_file_id()
            }

            AssignmentExpressionOperator::GreaterThanGreaterThanGreaterThanEqual(inner) => {
                inner.calculate_file_id()
            }

            AssignmentExpressionOperator::LessThanLessThanEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::MinusEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::PercentEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::PlusEqual(inner) => inner.calculate_file_id(),

            AssignmentExpressionOperator::SlashEqual(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            AssignmentExpressionOperator::AmpersandEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::AsteriskEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::BarEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::CaretEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::Equal(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::GreaterThanGreaterThanEqual(inner) => {
                inner.calculate_text_range()
            }

            AssignmentExpressionOperator::GreaterThanGreaterThanGreaterThanEqual(inner) => {
                inner.calculate_text_range()
            }

            AssignmentExpressionOperator::LessThanLessThanEqual(inner) => {
                inner.calculate_text_range()
            }

            AssignmentExpressionOperator::MinusEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::PercentEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::PlusEqual(inner) => inner.calculate_text_range(),

            AssignmentExpressionOperator::SlashEqual(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for CatchClauseKind {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            CatchClauseKind::Error => None,

            CatchClauseKind::Panic => None,

            CatchClauseKind::LowLevel => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            CatchClauseKind::Error => None,

            CatchClauseKind::Panic => None,

            CatchClauseKind::LowLevel => None,
        }
    }
}

impl<'a> NodeLocation<'a> for ContractMember<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ContractMember::UsingDirective(inner) => inner.calculate_file_id(),

            ContractMember::FunctionDefinition(inner) => inner.calculate_file_id(),

            ContractMember::ModifierDefinition(inner) => inner.calculate_file_id(),

            ContractMember::StructDefinition(inner) => inner.calculate_file_id(),

            ContractMember::EnumDefinition(inner) => inner.calculate_file_id(),

            ContractMember::EventDefinition(inner) => inner.calculate_file_id(),

            ContractMember::ErrorDefinition(inner) => inner.calculate_file_id(),

            ContractMember::UserDefinedValueTypeDefinition(inner) => inner.calculate_file_id(),

            ContractMember::StateVariableDefinition(inner) => inner.calculate_file_id(),

            ContractMember::ConstantDefinition(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ContractMember::UsingDirective(inner) => inner.calculate_text_range(),

            ContractMember::FunctionDefinition(inner) => inner.calculate_text_range(),

            ContractMember::ModifierDefinition(inner) => inner.calculate_text_range(),

            ContractMember::StructDefinition(inner) => inner.calculate_text_range(),

            ContractMember::EnumDefinition(inner) => inner.calculate_text_range(),

            ContractMember::EventDefinition(inner) => inner.calculate_text_range(),

            ContractMember::ErrorDefinition(inner) => inner.calculate_text_range(),

            ContractMember::UserDefinedValueTypeDefinition(inner) => inner.calculate_text_range(),

            ContractMember::StateVariableDefinition(inner) => inner.calculate_text_range(),

            ContractMember::ConstantDefinition(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ElementaryType<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ElementaryType::BoolKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::StringKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::AddressType(inner) => inner.calculate_file_id(),

            ElementaryType::BytesKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::IntKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::UintKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::FixedKeyword(inner) => inner.calculate_file_id(),

            ElementaryType::UfixedKeyword(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ElementaryType::BoolKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::StringKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::AddressType(inner) => inner.calculate_text_range(),

            ElementaryType::BytesKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::IntKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::UintKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::FixedKeyword(inner) => inner.calculate_text_range(),

            ElementaryType::UfixedKeyword(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for EqualityExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            EqualityExpressionOperator::BangEqual(inner) => inner.calculate_file_id(),

            EqualityExpressionOperator::EqualEqual(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            EqualityExpressionOperator::BangEqual(inner) => inner.calculate_text_range(),

            EqualityExpressionOperator::EqualEqual(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ExperimentalFeature {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ExperimentalFeature::ABIEncoderV2 => None,

            ExperimentalFeature::SMTChecker => None,

            ExperimentalFeature::Solidity => None,

            ExperimentalFeature::Unrecognized => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ExperimentalFeature::ABIEncoderV2 => None,

            ExperimentalFeature::SMTChecker => None,

            ExperimentalFeature::Solidity => None,

            ExperimentalFeature::Unrecognized => None,
        }
    }
}

impl<'a> NodeLocation<'a> for Expression<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            Expression::AssignmentExpression(inner) => inner.calculate_file_id(),

            Expression::ConditionalExpression(inner) => inner.calculate_file_id(),

            Expression::OrExpression(inner) => inner.calculate_file_id(),

            Expression::AndExpression(inner) => inner.calculate_file_id(),

            Expression::EqualityExpression(inner) => inner.calculate_file_id(),

            Expression::InequalityExpression(inner) => inner.calculate_file_id(),

            Expression::BitwiseOrExpression(inner) => inner.calculate_file_id(),

            Expression::BitwiseXorExpression(inner) => inner.calculate_file_id(),

            Expression::BitwiseAndExpression(inner) => inner.calculate_file_id(),

            Expression::ShiftExpression(inner) => inner.calculate_file_id(),

            Expression::AdditiveExpression(inner) => inner.calculate_file_id(),

            Expression::MultiplicativeExpression(inner) => inner.calculate_file_id(),

            Expression::ExponentiationExpression(inner) => inner.calculate_file_id(),

            Expression::PostfixExpression(inner) => inner.calculate_file_id(),

            Expression::PrefixExpression(inner) => inner.calculate_file_id(),

            Expression::FunctionCallExpression(inner) => inner.calculate_file_id(),

            Expression::CallOptionsExpression(inner) => inner.calculate_file_id(),

            Expression::MemberAccessExpression(inner) => inner.calculate_file_id(),

            Expression::IndexAccessExpression(inner) => inner.calculate_file_id(),

            Expression::NewExpression(inner) => inner.calculate_file_id(),

            Expression::TupleExpression(inner) => inner.calculate_file_id(),

            Expression::TypeExpression(inner) => inner.calculate_file_id(),

            Expression::ArrayExpression(inner) => inner.calculate_file_id(),

            Expression::HexNumberExpression(inner) => inner.calculate_file_id(),

            Expression::DecimalNumberExpression(inner) => inner.calculate_file_id(),

            Expression::StringExpression(inner) => inner.calculate_file_id(),

            Expression::ElementaryType(inner) => inner.calculate_file_id(),

            Expression::PayableKeyword(inner) => inner.calculate_file_id(),

            Expression::ThisKeyword(inner) => inner.calculate_file_id(),

            Expression::SuperKeyword(inner) => inner.calculate_file_id(),

            Expression::TrueKeyword(inner) => inner.calculate_file_id(),

            Expression::FalseKeyword(inner) => inner.calculate_file_id(),

            Expression::Identifier(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            Expression::AssignmentExpression(inner) => inner.calculate_text_range(),

            Expression::ConditionalExpression(inner) => inner.calculate_text_range(),

            Expression::OrExpression(inner) => inner.calculate_text_range(),

            Expression::AndExpression(inner) => inner.calculate_text_range(),

            Expression::EqualityExpression(inner) => inner.calculate_text_range(),

            Expression::InequalityExpression(inner) => inner.calculate_text_range(),

            Expression::BitwiseOrExpression(inner) => inner.calculate_text_range(),

            Expression::BitwiseXorExpression(inner) => inner.calculate_text_range(),

            Expression::BitwiseAndExpression(inner) => inner.calculate_text_range(),

            Expression::ShiftExpression(inner) => inner.calculate_text_range(),

            Expression::AdditiveExpression(inner) => inner.calculate_text_range(),

            Expression::MultiplicativeExpression(inner) => inner.calculate_text_range(),

            Expression::ExponentiationExpression(inner) => inner.calculate_text_range(),

            Expression::PostfixExpression(inner) => inner.calculate_text_range(),

            Expression::PrefixExpression(inner) => inner.calculate_text_range(),

            Expression::FunctionCallExpression(inner) => inner.calculate_text_range(),

            Expression::CallOptionsExpression(inner) => inner.calculate_text_range(),

            Expression::MemberAccessExpression(inner) => inner.calculate_text_range(),

            Expression::IndexAccessExpression(inner) => inner.calculate_text_range(),

            Expression::NewExpression(inner) => inner.calculate_text_range(),

            Expression::TupleExpression(inner) => inner.calculate_text_range(),

            Expression::TypeExpression(inner) => inner.calculate_text_range(),

            Expression::ArrayExpression(inner) => inner.calculate_text_range(),

            Expression::HexNumberExpression(inner) => inner.calculate_text_range(),

            Expression::DecimalNumberExpression(inner) => inner.calculate_text_range(),

            Expression::StringExpression(inner) => inner.calculate_text_range(),

            Expression::ElementaryType(inner) => inner.calculate_text_range(),

            Expression::PayableKeyword(inner) => inner.calculate_text_range(),

            Expression::ThisKeyword(inner) => inner.calculate_text_range(),

            Expression::SuperKeyword(inner) => inner.calculate_text_range(),

            Expression::TrueKeyword(inner) => inner.calculate_text_range(),

            Expression::FalseKeyword(inner) => inner.calculate_text_range(),

            Expression::Identifier(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ForStatementCondition<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ForStatementCondition::ExpressionStatement(inner) => inner.calculate_file_id(),

            ForStatementCondition::Semicolon(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ForStatementCondition::ExpressionStatement(inner) => inner.calculate_text_range(),

            ForStatementCondition::Semicolon(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ForStatementInitialization<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ForStatementInitialization::VariableDeclarationStatement(inner) => {
                inner.calculate_file_id()
            }

            ForStatementInitialization::ExpressionStatement(inner) => inner.calculate_file_id(),

            ForStatementInitialization::Semicolon(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ForStatementInitialization::VariableDeclarationStatement(inner) => {
                inner.calculate_text_range()
            }

            ForStatementInitialization::ExpressionStatement(inner) => inner.calculate_text_range(),

            ForStatementInitialization::Semicolon(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for FunctionKind {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            FunctionKind::Regular => None,

            FunctionKind::Constructor => None,

            FunctionKind::Fallback => None,

            FunctionKind::Receive => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            FunctionKind::Regular => None,

            FunctionKind::Constructor => None,

            FunctionKind::Fallback => None,

            FunctionKind::Receive => None,
        }
    }
}

impl<'a> NodeLocation<'a> for FunctionMutability {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            FunctionMutability::Pure => None,

            FunctionMutability::View => None,

            FunctionMutability::NonPayable => None,

            FunctionMutability::Payable => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            FunctionMutability::Pure => None,

            FunctionMutability::View => None,

            FunctionMutability::NonPayable => None,

            FunctionMutability::Payable => None,
        }
    }
}

impl<'a> NodeLocation<'a> for FunctionVisibility {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            FunctionVisibility::Public => None,

            FunctionVisibility::Private => None,

            FunctionVisibility::Internal => None,

            FunctionVisibility::External => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            FunctionVisibility::Public => None,

            FunctionVisibility::Private => None,

            FunctionVisibility::Internal => None,

            FunctionVisibility::External => None,
        }
    }
}

impl<'a> NodeLocation<'a> for ImportClause<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ImportClause::PathImport(inner) => inner.calculate_file_id(),

            ImportClause::ImportDeconstruction(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ImportClause::PathImport(inner) => inner.calculate_text_range(),

            ImportClause::ImportDeconstruction(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for InequalityExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            InequalityExpressionOperator::GreaterThan(inner) => inner.calculate_file_id(),

            InequalityExpressionOperator::GreaterThanEqual(inner) => inner.calculate_file_id(),

            InequalityExpressionOperator::LessThan(inner) => inner.calculate_file_id(),

            InequalityExpressionOperator::LessThanEqual(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            InequalityExpressionOperator::GreaterThan(inner) => inner.calculate_text_range(),

            InequalityExpressionOperator::GreaterThanEqual(inner) => inner.calculate_text_range(),

            InequalityExpressionOperator::LessThan(inner) => inner.calculate_text_range(),

            InequalityExpressionOperator::LessThanEqual(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for MultiplicativeExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            MultiplicativeExpressionOperator::Asterisk(inner) => inner.calculate_file_id(),

            MultiplicativeExpressionOperator::Percent(inner) => inner.calculate_file_id(),

            MultiplicativeExpressionOperator::Slash(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            MultiplicativeExpressionOperator::Asterisk(inner) => inner.calculate_text_range(),

            MultiplicativeExpressionOperator::Percent(inner) => inner.calculate_text_range(),

            MultiplicativeExpressionOperator::Slash(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for NumberUnit<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            NumberUnit::WeiKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::GweiKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::EtherKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::SecondsKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::MinutesKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::HoursKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::DaysKeyword(inner) => inner.calculate_file_id(),

            NumberUnit::WeeksKeyword(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            NumberUnit::WeiKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::GweiKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::EtherKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::SecondsKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::MinutesKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::HoursKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::DaysKeyword(inner) => inner.calculate_text_range(),

            NumberUnit::WeeksKeyword(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for PostfixExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            PostfixExpressionOperator::MinusMinus(inner) => inner.calculate_file_id(),

            PostfixExpressionOperator::PlusPlus(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            PostfixExpressionOperator::MinusMinus(inner) => inner.calculate_text_range(),

            PostfixExpressionOperator::PlusPlus(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for Pragma<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            Pragma::VersionPragma(inner) => inner.calculate_file_id(),

            Pragma::AbicoderPragma(inner) => inner.calculate_file_id(),

            Pragma::ExperimentalPragma(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            Pragma::VersionPragma(inner) => inner.calculate_text_range(),

            Pragma::AbicoderPragma(inner) => inner.calculate_text_range(),

            Pragma::ExperimentalPragma(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for PrefixExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            PrefixExpressionOperator::Bang(inner) => inner.calculate_file_id(),

            PrefixExpressionOperator::DeleteKeyword(inner) => inner.calculate_file_id(),

            PrefixExpressionOperator::Minus(inner) => inner.calculate_file_id(),

            PrefixExpressionOperator::MinusMinus(inner) => inner.calculate_file_id(),

            PrefixExpressionOperator::PlusPlus(inner) => inner.calculate_file_id(),

            PrefixExpressionOperator::Tilde(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            PrefixExpressionOperator::Bang(inner) => inner.calculate_text_range(),

            PrefixExpressionOperator::DeleteKeyword(inner) => inner.calculate_text_range(),

            PrefixExpressionOperator::Minus(inner) => inner.calculate_text_range(),

            PrefixExpressionOperator::MinusMinus(inner) => inner.calculate_text_range(),

            PrefixExpressionOperator::PlusPlus(inner) => inner.calculate_text_range(),

            PrefixExpressionOperator::Tilde(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ShiftExpressionOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            ShiftExpressionOperator::GreaterThanGreaterThan(inner) => inner.calculate_file_id(),

            ShiftExpressionOperator::GreaterThanGreaterThanGreaterThan(inner) => {
                inner.calculate_file_id()
            }

            ShiftExpressionOperator::LessThanLessThan(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            ShiftExpressionOperator::GreaterThanGreaterThan(inner) => inner.calculate_text_range(),

            ShiftExpressionOperator::GreaterThanGreaterThanGreaterThan(inner) => {
                inner.calculate_text_range()
            }

            ShiftExpressionOperator::LessThanLessThan(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for SourceUnitMember<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            SourceUnitMember::PragmaDirective(inner) => inner.calculate_file_id(),

            SourceUnitMember::ImportClause(inner) => inner.calculate_file_id(),

            SourceUnitMember::ContractDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::InterfaceDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::LibraryDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::StructDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::EnumDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::FunctionDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::ErrorDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::UserDefinedValueTypeDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::UsingDirective(inner) => inner.calculate_file_id(),

            SourceUnitMember::EventDefinition(inner) => inner.calculate_file_id(),

            SourceUnitMember::ConstantDefinition(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            SourceUnitMember::PragmaDirective(inner) => inner.calculate_text_range(),

            SourceUnitMember::ImportClause(inner) => inner.calculate_text_range(),

            SourceUnitMember::ContractDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::InterfaceDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::LibraryDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::StructDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::EnumDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::FunctionDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::ErrorDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::UserDefinedValueTypeDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::UsingDirective(inner) => inner.calculate_text_range(),

            SourceUnitMember::EventDefinition(inner) => inner.calculate_text_range(),

            SourceUnitMember::ConstantDefinition(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for StateVariableMutability {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            StateVariableMutability::Mutable => None,

            StateVariableMutability::Constant => None,

            StateVariableMutability::Immutable => None,

            StateVariableMutability::Transient => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            StateVariableMutability::Mutable => None,

            StateVariableMutability::Constant => None,

            StateVariableMutability::Immutable => None,

            StateVariableMutability::Transient => None,
        }
    }
}

impl<'a> NodeLocation<'a> for StateVariableVisibility {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            StateVariableVisibility::Public => None,

            StateVariableVisibility::Private => None,

            StateVariableVisibility::Internal => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            StateVariableVisibility::Public => None,

            StateVariableVisibility::Private => None,

            StateVariableVisibility::Internal => None,
        }
    }
}

impl<'a> NodeLocation<'a> for Statement<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            Statement::IfStatement(inner) => inner.calculate_file_id(),

            Statement::ForStatement(inner) => inner.calculate_file_id(),

            Statement::WhileStatement(inner) => inner.calculate_file_id(),

            Statement::DoWhileStatement(inner) => inner.calculate_file_id(),

            Statement::ContinueStatement(inner) => inner.calculate_file_id(),

            Statement::BreakStatement(inner) => inner.calculate_file_id(),

            Statement::ReturnStatement(inner) => inner.calculate_file_id(),

            Statement::EmitStatement(inner) => inner.calculate_file_id(),

            Statement::TryStatement(inner) => inner.calculate_file_id(),

            Statement::RevertStatement(inner) => inner.calculate_file_id(),

            Statement::AssemblyStatement(inner) => inner.calculate_file_id(),

            Statement::Block(inner) => inner.calculate_file_id(),

            Statement::UncheckedBlock(inner) => inner.calculate_file_id(),

            Statement::VariableDeclarationStatement(inner) => inner.calculate_file_id(),

            Statement::ExpressionStatement(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            Statement::IfStatement(inner) => inner.calculate_text_range(),

            Statement::ForStatement(inner) => inner.calculate_text_range(),

            Statement::WhileStatement(inner) => inner.calculate_text_range(),

            Statement::DoWhileStatement(inner) => inner.calculate_text_range(),

            Statement::ContinueStatement(inner) => inner.calculate_text_range(),

            Statement::BreakStatement(inner) => inner.calculate_text_range(),

            Statement::ReturnStatement(inner) => inner.calculate_text_range(),

            Statement::EmitStatement(inner) => inner.calculate_text_range(),

            Statement::TryStatement(inner) => inner.calculate_text_range(),

            Statement::RevertStatement(inner) => inner.calculate_text_range(),

            Statement::AssemblyStatement(inner) => inner.calculate_text_range(),

            Statement::Block(inner) => inner.calculate_text_range(),

            Statement::UncheckedBlock(inner) => inner.calculate_text_range(),

            Statement::VariableDeclarationStatement(inner) => inner.calculate_text_range(),

            Statement::ExpressionStatement(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for StorageLocation<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            StorageLocation::MemoryKeyword(inner) => inner.calculate_file_id(),

            StorageLocation::StorageKeyword(inner) => inner.calculate_file_id(),

            StorageLocation::CallDataKeyword(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            StorageLocation::MemoryKeyword(inner) => inner.calculate_text_range(),

            StorageLocation::StorageKeyword(inner) => inner.calculate_text_range(),

            StorageLocation::CallDataKeyword(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for StringExpression<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            StringExpression::StringLiterals(inner) => inner.calculate_file_id(),

            StringExpression::HexStringLiterals(inner) => inner.calculate_file_id(),

            StringExpression::UnicodeStringLiterals(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            StringExpression::StringLiterals(inner) => inner.calculate_text_range(),

            StringExpression::HexStringLiterals(inner) => inner.calculate_text_range(),

            StringExpression::UnicodeStringLiterals(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for TypeName<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            TypeName::ArrayTypeName(inner) => inner.calculate_file_id(),

            TypeName::FunctionType(inner) => inner.calculate_file_id(),

            TypeName::MappingType(inner) => inner.calculate_file_id(),

            TypeName::ElementaryType(inner) => inner.calculate_file_id(),

            TypeName::IdentifierPath(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            TypeName::ArrayTypeName(inner) => inner.calculate_text_range(),

            TypeName::FunctionType(inner) => inner.calculate_text_range(),

            TypeName::MappingType(inner) => inner.calculate_text_range(),

            TypeName::ElementaryType(inner) => inner.calculate_text_range(),

            TypeName::IdentifierPath(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for UsingClause<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            UsingClause::IdentifierPath(inner) => inner.calculate_file_id(),

            UsingClause::UsingDeconstruction(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            UsingClause::IdentifierPath(inner) => inner.calculate_text_range(),

            UsingClause::UsingDeconstruction(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for UsingOperator<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            UsingOperator::Ampersand(inner) => inner.calculate_file_id(),

            UsingOperator::Asterisk(inner) => inner.calculate_file_id(),

            UsingOperator::BangEqual(inner) => inner.calculate_file_id(),

            UsingOperator::Bar(inner) => inner.calculate_file_id(),

            UsingOperator::Caret(inner) => inner.calculate_file_id(),

            UsingOperator::EqualEqual(inner) => inner.calculate_file_id(),

            UsingOperator::GreaterThan(inner) => inner.calculate_file_id(),

            UsingOperator::GreaterThanEqual(inner) => inner.calculate_file_id(),

            UsingOperator::LessThan(inner) => inner.calculate_file_id(),

            UsingOperator::LessThanEqual(inner) => inner.calculate_file_id(),

            UsingOperator::Minus(inner) => inner.calculate_file_id(),

            UsingOperator::Percent(inner) => inner.calculate_file_id(),

            UsingOperator::Plus(inner) => inner.calculate_file_id(),

            UsingOperator::Slash(inner) => inner.calculate_file_id(),

            UsingOperator::Tilde(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            UsingOperator::Ampersand(inner) => inner.calculate_text_range(),

            UsingOperator::Asterisk(inner) => inner.calculate_text_range(),

            UsingOperator::BangEqual(inner) => inner.calculate_text_range(),

            UsingOperator::Bar(inner) => inner.calculate_text_range(),

            UsingOperator::Caret(inner) => inner.calculate_text_range(),

            UsingOperator::EqualEqual(inner) => inner.calculate_text_range(),

            UsingOperator::GreaterThan(inner) => inner.calculate_text_range(),

            UsingOperator::GreaterThanEqual(inner) => inner.calculate_text_range(),

            UsingOperator::LessThan(inner) => inner.calculate_text_range(),

            UsingOperator::LessThanEqual(inner) => inner.calculate_text_range(),

            UsingOperator::Minus(inner) => inner.calculate_text_range(),

            UsingOperator::Percent(inner) => inner.calculate_text_range(),

            UsingOperator::Plus(inner) => inner.calculate_text_range(),

            UsingOperator::Slash(inner) => inner.calculate_text_range(),

            UsingOperator::Tilde(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for UsingTarget<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            UsingTarget::TypeName(inner) => inner.calculate_file_id(),

            UsingTarget::Asterisk(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            UsingTarget::TypeName(inner) => inner.calculate_text_range(),

            UsingTarget::Asterisk(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for VariableDeclarationTarget<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            VariableDeclarationTarget::SingleTypedDeclaration(inner) => inner.calculate_file_id(),

            VariableDeclarationTarget::MultiTypedDeclaration(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            VariableDeclarationTarget::SingleTypedDeclaration(inner) => {
                inner.calculate_text_range()
            }

            VariableDeclarationTarget::MultiTypedDeclaration(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaComponent {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            VersionPragmaComponent::Wildcard => None,

            VersionPragmaComponent::Unrecognized => None,

            VersionPragmaComponent::Number(_) => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            VersionPragmaComponent::Wildcard => None,

            VersionPragmaComponent::Unrecognized => None,

            VersionPragmaComponent::Number(_) => None,
        }
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaOperator {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            VersionPragmaOperator::Caret => None,

            VersionPragmaOperator::Tilde => None,

            VersionPragmaOperator::Equal => None,

            VersionPragmaOperator::LessThan => None,

            VersionPragmaOperator::LessThanEqual => None,

            VersionPragmaOperator::GreaterThan => None,

            VersionPragmaOperator::GreaterThanEqual => None,
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            VersionPragmaOperator::Caret => None,

            VersionPragmaOperator::Tilde => None,

            VersionPragmaOperator::Equal => None,

            VersionPragmaOperator::LessThan => None,

            VersionPragmaOperator::LessThanEqual => None,

            VersionPragmaOperator::GreaterThan => None,

            VersionPragmaOperator::GreaterThanEqual => None,
        }
    }
}

impl<'a> NodeLocation<'a> for YulExpression<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            YulExpression::YulFunctionCallExpression(inner) => inner.calculate_file_id(),

            YulExpression::YulLiteral(inner) => inner.calculate_file_id(),

            YulExpression::YulPath(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            YulExpression::YulFunctionCallExpression(inner) => inner.calculate_text_range(),

            YulExpression::YulLiteral(inner) => inner.calculate_text_range(),

            YulExpression::YulPath(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for YulLiteral<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            YulLiteral::TrueKeyword(inner) => inner.calculate_file_id(),

            YulLiteral::FalseKeyword(inner) => inner.calculate_file_id(),

            YulLiteral::DecimalLiteral(inner) => inner.calculate_file_id(),

            YulLiteral::HexLiteral(inner) => inner.calculate_file_id(),

            YulLiteral::HexStringLiteral(inner) => inner.calculate_file_id(),

            YulLiteral::StringLiteral(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            YulLiteral::TrueKeyword(inner) => inner.calculate_text_range(),

            YulLiteral::FalseKeyword(inner) => inner.calculate_text_range(),

            YulLiteral::DecimalLiteral(inner) => inner.calculate_text_range(),

            YulLiteral::HexLiteral(inner) => inner.calculate_text_range(),

            YulLiteral::HexStringLiteral(inner) => inner.calculate_text_range(),

            YulLiteral::StringLiteral(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for YulStatement<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        match self {
            YulStatement::YulBlock(inner) => inner.calculate_file_id(),

            YulStatement::YulFunctionDefinition(inner) => inner.calculate_file_id(),

            YulStatement::YulIfStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulForStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulSwitchStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulLeaveStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulBreakStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulContinueStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulVariableAssignmentStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulVariableDeclarationStatement(inner) => inner.calculate_file_id(),

            YulStatement::YulExpression(inner) => inner.calculate_file_id(),
        }
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        match self {
            YulStatement::YulBlock(inner) => inner.calculate_text_range(),

            YulStatement::YulFunctionDefinition(inner) => inner.calculate_text_range(),

            YulStatement::YulIfStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulForStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulSwitchStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulLeaveStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulBreakStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulContinueStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulVariableAssignmentStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulVariableDeclarationStatement(inner) => inner.calculate_text_range(),

            YulStatement::YulExpression(inner) => inner.calculate_text_range(),
        }
    }
}

impl<'a> NodeLocation<'a> for ArrayValuesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for CallOptionsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for CatchClausesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for ContractMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for EnumMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for HexStringLiteralsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for IdentifierPathStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for ImportDeconstructionSymbolsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for InheritanceTypesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for InterfaceMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for LibraryMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for ModifierInvocationsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for MultiTypedDeclarationElementsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for NamedArgumentsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for OverridePathsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for ParametersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for PositionalArgumentsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for SourceUnitMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for StatementsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for StringLiteralsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for StructMembersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for TupleValuesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for UnicodeStringLiteralsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for UsingDeconstructionSymbolsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaExpressionSetStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaExpressionSetsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for VersionPragmaSpecifierStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulArgumentsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulParametersStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulPathStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulPathsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulStatementsStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulValueCasesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for YulVariableNamesStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        self.ir_nodes()
            .node_id()
            .map(|node_id| self.semantic().file_id_from_node_id(node_id))
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        self.ir_nodes().calculate_text_range()
    }
}

impl<'a> NodeLocation<'a> for AmpersandStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AmpersandEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AsteriskStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for AsteriskEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BangStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BangEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BarStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BarEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BoolKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for BytesKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for CallDataKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for CaretStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for CaretEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for DaysKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for DecimalLiteralStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for DeleteKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EqualEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for EtherKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FalseKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for FixedKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanGreaterThanStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanGreaterThanEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanGreaterThanGreaterThanStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GreaterThanGreaterThanGreaterThanEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for GweiKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for HexLiteralStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for HexStringLiteralStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for HoursKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for IdentifierStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for IntKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for LessThanStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for LessThanEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for LessThanLessThanStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for LessThanLessThanEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MemoryKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MinusStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MinusEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MinusMinusStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for MinutesKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PayableKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PercentStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PercentEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PlusStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PlusEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for PlusPlusStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SecondsKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SemicolonStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SlashStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SlashEqualStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StorageKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StringKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for StringLiteralStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for SuperKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for ThisKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TildeStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for TrueKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UfixedKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UintKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for UnicodeStringLiteralStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for WeeksKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}

impl<'a> NodeLocation<'a> for WeiKeywordStruct<'a> {
    fn calculate_file_id(&self) -> Option<&'a FileId> {
        Some(self.get_file_id())
    }

    fn calculate_text_range(&self) -> Option<Range<usize>> {
        Some(self.get_text_range().clone())
    }
}
