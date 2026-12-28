mod base_constructor_call_without_parentheses;
mod bytecode_dependency_validator_exhausted;
mod cyclic_bytecode_dependency;
mod cyclic_constant_definition;
mod cyclic_constant_dependency;
mod cyclic_dependency_validator_exhausted;
mod cyclic_inheritance;
mod linearisation_impossible;
mod missing_override_specifier;
mod overridable_kind;
mod override_changes_modifier_signature;
mod override_changes_state_mutability;
mod override_parameter_location_differs;
mod override_return_location_differs;
mod override_return_types_differ;
mod override_visibility_differs;
mod overriding_non_virtual_member;
mod overriding_public_state_variable;
mod public_state_variable_overrides_non_external;
mod recursive_struct;
mod recursive_struct_validator_exhausted;
mod unimplemented_override_of_implemented;
mod yul_assignment_count_mismatch;
mod yul_assignment_requires_variable;
mod yul_assignment_target_not_found;
mod yul_assignment_to_built_in;
mod yul_assignment_to_constant;
mod yul_assignment_to_non_variable;
mod yul_assignment_to_offset;
mod yul_assignment_to_state_variable;
mod yul_built_in_not_called;
mod yul_call_to_variable;
mod yul_calldata_array_access;
mod yul_calldata_suffix;
mod yul_declaration_count_mismatch;
mod yul_duplicate_assignment_target;
mod yul_expected_single_value;
mod yul_external_function_access;
mod yul_fixed_point_access;
mod yul_forward_referenced_constant;
mod yul_function_not_called;
mod yul_function_not_found;
mod yul_function_pointer_suffix;
mod yul_immutable_access;
mod yul_internal_function_pointer_suffix;
mod yul_local_variable_in_function;
mod yul_multiple_suffixes;
mod yul_reserved_identifier;
mod yul_storage_suffix;
mod yul_storage_variable_access;
mod yul_string_literal_too_long;
mod yul_suffix_on_constant;
mod yul_unsupported_constant;
mod yul_unsupported_reference;
mod yul_unsupported_suffix;
mod yul_unused_values;
mod yul_used_before_declared;
mod yul_wrong_argument_count;

pub use base_constructor_call_without_parentheses::BaseConstructorCallWithoutParentheses;
pub use bytecode_dependency_validator_exhausted::BytecodeDependencyValidatorExhausted;
pub use cyclic_bytecode_dependency::CyclicBytecodeDependency;
pub use cyclic_constant_definition::CyclicConstantDefinition;
pub use cyclic_constant_dependency::CyclicConstantDependency;
pub use cyclic_dependency_validator_exhausted::CyclicDependencyValidatorExhausted;
pub use cyclic_inheritance::CyclicInheritance;
pub use linearisation_impossible::LinearisationImpossible;
pub use missing_override_specifier::MissingOverrideSpecifier;
pub use overridable_kind::OverridableKind;
pub use override_changes_modifier_signature::OverrideChangesModifierSignature;
pub use override_changes_state_mutability::{OverrideChangesStateMutability, StateMutability};
pub use override_parameter_location_differs::OverrideParameterLocationDiffers;
pub use override_return_location_differs::OverrideReturnLocationDiffers;
pub use override_return_types_differ::OverrideReturnTypesDiffer;
pub use override_visibility_differs::OverrideVisibilityDiffers;
pub use overriding_non_virtual_member::OverridingNonVirtualMember;
pub use overriding_public_state_variable::OverridingPublicStateVariable;
pub use public_state_variable_overrides_non_external::PublicStateVariableOverridesNonExternal;
pub use recursive_struct::RecursiveStruct;
pub use recursive_struct_validator_exhausted::RecursiveStructValidatorExhausted;
use serde::Serialize;
pub use unimplemented_override_of_implemented::UnimplementedOverrideOfImplemented;
pub use yul_assignment_count_mismatch::YulAssignmentCountMismatch;
pub use yul_assignment_requires_variable::YulAssignmentRequiresVariable;
pub use yul_assignment_target_not_found::YulAssignmentTargetNotFound;
pub use yul_assignment_to_built_in::YulAssignmentToBuiltIn;
pub use yul_assignment_to_constant::YulAssignmentToConstant;
pub use yul_assignment_to_non_variable::YulAssignmentToNonVariable;
pub use yul_assignment_to_offset::YulAssignmentToOffset;
pub use yul_assignment_to_state_variable::YulAssignmentToStateVariable;
pub use yul_built_in_not_called::YulBuiltInNotCalled;
pub use yul_call_to_variable::YulCallToVariable;
pub use yul_calldata_array_access::YulCalldataArrayAccess;
pub use yul_calldata_suffix::YulCalldataSuffix;
pub use yul_declaration_count_mismatch::YulDeclarationCountMismatch;
pub use yul_duplicate_assignment_target::YulDuplicateAssignmentTarget;
pub use yul_expected_single_value::YulExpectedSingleValue;
pub use yul_external_function_access::YulExternalFunctionAccess;
pub use yul_fixed_point_access::YulFixedPointAccess;
pub use yul_forward_referenced_constant::YulForwardReferencedConstant;
pub use yul_function_not_called::YulFunctionNotCalled;
pub use yul_function_not_found::YulFunctionNotFound;
pub use yul_function_pointer_suffix::YulFunctionPointerSuffix;
pub use yul_immutable_access::YulImmutableAccess;
pub use yul_internal_function_pointer_suffix::YulInternalFunctionPointerSuffix;
pub use yul_local_variable_in_function::YulLocalVariableInFunction;
pub use yul_multiple_suffixes::YulMultipleSuffixes;
pub use yul_reserved_identifier::YulReservedIdentifier;
pub use yul_storage_suffix::YulStorageSuffix;
pub use yul_storage_variable_access::YulStorageVariableAccess;
pub use yul_string_literal_too_long::YulStringLiteralTooLong;
pub use yul_suffix_on_constant::YulSuffixOnConstant;
pub use yul_unsupported_constant::YulUnsupportedConstant;
pub use yul_unsupported_reference::{UnsupportedReferenceKind, YulUnsupportedReference};
pub use yul_unsupported_suffix::YulUnsupportedSuffix;
pub use yul_unused_values::YulUnusedValues;
pub use yul_used_before_declared::YulUsedBeforeDeclared;
pub use yul_wrong_argument_count::YulWrongArgumentCount;

use crate::diagnostics::kinds::DiagnosticKind;
use crate::diagnostics::kinds::utils::define_diagnostic_kind;

define_diagnostic_kind! {
    parent_kind = DiagnosticKind::Semantic;

    /// Group of diagnostics produced by semantic analysis.
    #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
    pub enum SemanticDiagnosticKind {
        /// A base constructor is invoked in a constructor's modifier list
        /// without parentheses.
        BaseConstructorCallWithoutParentheses(BaseConstructorCallWithoutParentheses),
        /// Contract bytecode dependency graph traversal exceeded the depth
        /// limit.
        BytecodeDependencyValidatorExhausted(BytecodeDependencyValidatorExhausted),
        /// A contract references its own bytecode through a cycle of `new`
        /// or `type(...).creationCode` / `type(...).runtimeCode` uses.
        CyclicBytecodeDependency(CyclicBytecodeDependency),
        /// Compile-time constant evaluation hit a cycle or exceeded the
        /// recursion limit.
        CyclicConstantDefinition(CyclicConstantDefinition),
        /// A constant value depends on a cyclic chain of constants.
        CyclicConstantDependency(CyclicConstantDependency),
        /// Constant dependency graph traversal exceeded the depth limit.
        CyclicDependencyValidatorExhausted(CyclicDependencyValidatorExhausted),
        /// A contract's or interface's inheritance hierarchy contains a cycle.
        CyclicInheritance(CyclicInheritance),
        /// The inheritance hierarchy cannot be linearised into a consistent
        /// method resolution order.
        LinearisationImpossible(LinearisationImpossible),
        /// A struct from which a by-value cycle is reachable, so it would
        /// have infinite size.
        RecursiveStruct(RecursiveStruct),
        /// Recursive-struct detection gave up on a by-value path longer than
        /// its depth limit.
        RecursiveStructValidatorExhausted(RecursiveStructValidatorExhausted),
        /// An assembly assignment targets a constant.
        YulAssignmentToConstant(YulAssignmentToConstant),
        /// An assembly assignment targets a declaration that is not a
        /// variable.
        YulAssignmentToNonVariable(YulAssignmentToNonVariable),
        /// An assembly assignment targets the `.offset` of a storage
        /// reference variable.
        YulAssignmentToOffset(YulAssignmentToOffset),
        /// An assembly assignment targets the `.slot` or `.offset` of a state
        /// variable.
        YulAssignmentToStateVariable(YulAssignmentToStateVariable),
        /// An assembly reference accesses a dynamic calldata array without a
        /// suffix.
        YulCalldataArrayAccess(YulCalldataArrayAccess),
        /// An assembly reference accesses a dynamic calldata array through a
        /// suffix other than `.offset` or `.length`.
        YulCalldataSuffix(YulCalldataSuffix),
        /// An assembly reference accesses an external function pointer
        /// without a suffix.
        YulExternalFunctionAccess(YulExternalFunctionAccess),
        /// An assembly reference reads a constant that is declared later in
        /// the same file and whose value is not a literal.
        YulForwardReferencedConstant(YulForwardReferencedConstant),
        /// An assembly reference accesses a function pointer through a suffix
        /// other than `.selector` or `.address`.
        YulFunctionPointerSuffix(YulFunctionPointerSuffix),
        /// An assembly reference accesses an immutable variable.
        YulImmutableAccess(YulImmutableAccess),
        /// An assembly reference accesses an internal function pointer
        /// through `.selector` or `.address`.
        YulInternalFunctionPointerSuffix(YulInternalFunctionPointerSuffix),
        /// An assembly path has more than one suffix.
        YulMultipleSuffixes(YulMultipleSuffixes),
        /// An assembly reference accesses a storage variable through a suffix
        /// other than `.slot` or `.offset`.
        YulStorageSuffix(YulStorageSuffix),
        /// An assembly reference accesses a storage variable without a
        /// suffix.
        YulStorageVariableAccess(YulStorageVariableAccess),
        /// An assembly reference accesses a constant through a suffix.
        YulSuffixOnConstant(YulSuffixOnConstant),
        /// An assembly reference reads a constant that is not a direct number
        /// constant.
        YulUnsupportedConstant(YulUnsupportedConstant),
        /// An assembly reference reads a declaration that is neither a
        /// variable nor a library.
        YulUnsupportedReference(YulUnsupportedReference),
        /// An assembly path item is not a supported suffix for the referenced
        /// declaration.
        YulUnsupportedSuffix(YulUnsupportedSuffix),
        /// A Yul variable is referenced before its declaration.
        YulUsedBeforeDeclared(YulUsedBeforeDeclared),
        /// A Yul call names no function.
        YulFunctionNotFound(YulFunctionNotFound),
        /// A Yul function is referenced without being called.
        YulFunctionNotCalled(YulFunctionNotCalled),
        /// A Yul built-in function is referenced without being called.
        YulBuiltInNotCalled(YulBuiltInNotCalled),
        /// A Yul variable is called.
        YulCallToVariable(YulCallToVariable),
        /// A Yul call passes the wrong number of arguments.
        YulWrongArgumentCount(YulWrongArgumentCount),
        /// A Yul argument or condition yields other than one value.
        YulExpectedSingleValue(YulExpectedSingleValue),
        /// A Yul expression statement yields values.
        YulUnusedValues(YulUnusedValues),
        /// A Yul `let` declares a different number of variables than values.
        YulDeclarationCountMismatch(YulDeclarationCountMismatch),
        /// A Yul assignment has a different number of targets than values.
        YulAssignmentCountMismatch(YulAssignmentCountMismatch),
        /// A Yul assignment targets a variable twice.
        YulDuplicateAssignmentTarget(YulDuplicateAssignmentTarget),
        /// A Yul assignment targets a function.
        YulAssignmentRequiresVariable(YulAssignmentRequiresVariable),
        /// A Yul assignment targets a built-in.
        YulAssignmentToBuiltIn(YulAssignmentToBuiltIn),
        /// A Yul assignment targets an unknown name.
        YulAssignmentTargetNotFound(YulAssignmentTargetNotFound),
        /// A Yul declaration takes a reserved name.
        YulReservedIdentifier(YulReservedIdentifier),
        /// A Yul string literal is longer than a word.
        YulStringLiteralTooLong(YulStringLiteralTooLong),
        /// A Yul function references a local Solidity variable.
        YulLocalVariableInFunction(YulLocalVariableInFunction),
        /// Inline assembly references a fixed-point variable.
        YulFixedPointAccess(YulFixedPointAccess),

        /// A member overrides an inherited one without an `override` specifier.
        MissingOverrideSpecifier(MissingOverrideSpecifier),
        /// A member overrides an inherited `public` state variable.
        OverridingPublicStateVariable(OverridingPublicStateVariable),
        /// A member overrides an inherited function or modifier that is not `virtual`.
        OverridingNonVirtualMember(OverridingNonVirtualMember),
        /// A `public` state variable overrides a function that is not `external`.
        PublicStateVariableOverridesNonExternal(PublicStateVariableOverridesNonExternal),
        /// An overriding function changes the visibility of the overridden one.
        OverrideVisibilityDiffers(OverrideVisibilityDiffers),
        /// A function or modifier without a body overrides an implemented one.
        UnimplementedOverrideOfImplemented(UnimplementedOverrideOfImplemented),
        /// An overriding modifier declares different parameter types than the
        /// modifier it overrides.
        OverrideChangesModifierSignature(OverrideChangesModifierSignature),
        /// An overriding function or public state variable returns different
        /// types than the function it overrides.
        OverrideReturnTypesDiffer(OverrideReturnTypesDiffer),
        /// An overriding function changes the data location of a parameter of a
        /// non-`external` function.
        OverrideParameterLocationDiffers(OverrideParameterLocationDiffers),
        /// An overriding function changes the data location of a return variable
        /// of a non-`external` function.
        OverrideReturnLocationDiffers(OverrideReturnLocationDiffers),
        /// An overriding function or public state variable loosens the state
        /// mutability of the function it overrides.
        OverrideChangesStateMutability(OverrideChangesStateMutability),
    }
}
