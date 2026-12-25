mod abstract_contract_public_constructor;
mod anonymous_event_with_too_many_indexed_parameters;
mod break_outside_loop;
mod conflicting_mapping_parameter_name;
mod constructor_not_in_contract;
mod continue_outside_loop;
mod contract_should_be_abstract;
mod deprecated_assembly_natspec;
mod duplicate_abicoder_specifier;
mod duplicate_assembly_flag;
mod duplicate_catch_clause;
mod duplicate_named_argument;
mod duplicate_switch_default_case;
mod duplicate_yul_switch_case;
mod empty_enum;
mod empty_struct;
mod empty_tuple_component;
mod empty_tuple_on_lhs;
mod enum_with_too_many_members;
mod event_with_too_many_indexed_parameters;
mod free_function_payable;
mod free_function_visibility;
mod free_function_with_modifiers;
mod free_function_with_override;
mod function_must_be_implemented;
mod function_name_matches_container;
mod global_using_for_inside_contract;
mod global_using_for_wildcard;
mod interface_function_cannot_be_implemented;
mod interface_function_not_external;
mod interface_function_with_modifiers;
mod invalid_catch_clause_name;
mod invalid_using_directive_container;
mod library_fallback_function;
mod library_non_constant_state_variable;
mod library_payable_function;
mod library_receive_function;
mod library_virtual_function;
mod library_virtual_modifier;
mod missing_function_visibility;
mod modifier_body_without_placeholder;
mod modifier_in_interface;
mod multiple_constructors;
mod multiple_fallback_functions;
mod multiple_receive_functions;
mod named_function_type_return_parameter;
mod nested_unchecked_block;
mod non_abstract_contract_internal_constructor;
mod override_on_non_public_state_variable;
mod payable_internal_or_private_function;
mod placeholder_in_unchecked_block;
mod redefined_built_in_error;
mod return_value_in_modifier;
mod storage_layout_for_abstract_contract;
mod trailing_switch_value_case;
mod unchecked_block_not_in_regular_block;
mod unimplemented_function_with_modifiers;
mod unimplemented_modifier_must_be_virtual;
mod uninitialized_constant;
mod unrecognized_assembly_natspec;
mod using_for_functions_with_wildcard;
mod using_for_wildcard_at_file_level;
mod variable_declaration_not_in_block;
mod variable_in_interface;
mod virtual_free_function;
mod virtual_private_function;
mod yul_break_continue_outside_for_loop;
mod yul_function_in_for_loop_init;
mod yul_leave_outside_function;

pub use abstract_contract_public_constructor::AbstractContractPublicConstructor;
pub use anonymous_event_with_too_many_indexed_parameters::AnonymousEventWithTooManyIndexedParameters;
pub use break_outside_loop::BreakOutsideLoop;
pub use conflicting_mapping_parameter_name::ConflictingMappingParameterName;
pub use constructor_not_in_contract::ConstructorNotInContract;
pub use continue_outside_loop::ContinueOutsideLoop;
pub use contract_should_be_abstract::ContractShouldBeAbstract;
pub use deprecated_assembly_natspec::DeprecatedAssemblyNatSpec;
pub use duplicate_abicoder_specifier::DuplicateAbicoderSpecifier;
pub use duplicate_assembly_flag::DuplicateAssemblyFlag;
pub use duplicate_catch_clause::{CatchClauseKind, DuplicateCatchClause};
pub use duplicate_named_argument::DuplicateNamedArgument;
pub use duplicate_switch_default_case::DuplicateSwitchDefaultCase;
pub use duplicate_yul_switch_case::DuplicateYulSwitchCase;
pub use empty_enum::EmptyEnum;
pub use empty_struct::EmptyStruct;
pub use empty_tuple_component::EmptyTupleComponent;
pub use empty_tuple_on_lhs::EmptyTupleOnLhs;
pub use enum_with_too_many_members::EnumWithTooManyMembers;
pub use event_with_too_many_indexed_parameters::EventWithTooManyIndexedParameters;
pub use free_function_payable::FreeFunctionPayable;
pub use free_function_visibility::FreeFunctionVisibility;
pub use free_function_with_modifiers::FreeFunctionWithModifiers;
pub use free_function_with_override::FreeFunctionWithOverride;
pub use function_must_be_implemented::FunctionMustBeImplemented;
pub use function_name_matches_container::FunctionNameMatchesContainer;
pub use global_using_for_inside_contract::GlobalUsingForInsideContract;
pub use global_using_for_wildcard::GlobalUsingForWildcard;
pub use interface_function_cannot_be_implemented::InterfaceFunctionCannotBeImplemented;
pub use interface_function_not_external::InterfaceFunctionNotExternal;
pub use interface_function_with_modifiers::InterfaceFunctionWithModifiers;
pub use invalid_catch_clause_name::InvalidCatchClauseName;
pub use invalid_using_directive_container::InvalidUsingDirectiveContainer;
pub use library_fallback_function::LibraryFallbackFunction;
pub use library_non_constant_state_variable::LibraryNonConstantStateVariable;
pub use library_payable_function::LibraryPayableFunction;
pub use library_receive_function::LibraryReceiveFunction;
pub use library_virtual_function::LibraryVirtualFunction;
pub use library_virtual_modifier::LibraryVirtualModifier;
pub use missing_function_visibility::MissingFunctionVisibility;
pub use modifier_body_without_placeholder::ModifierBodyWithoutPlaceholder;
pub use modifier_in_interface::ModifierInInterface;
pub use multiple_constructors::MultipleConstructors;
pub use multiple_fallback_functions::MultipleFallbackFunctions;
pub use multiple_receive_functions::MultipleReceiveFunctions;
pub use named_function_type_return_parameter::NamedFunctionTypeReturnParameter;
pub use nested_unchecked_block::NestedUncheckedBlock;
pub use non_abstract_contract_internal_constructor::NonAbstractContractInternalConstructor;
pub use override_on_non_public_state_variable::OverrideOnNonPublicStateVariable;
pub use payable_internal_or_private_function::PayableInternalOrPrivateFunction;
pub use placeholder_in_unchecked_block::PlaceholderInUncheckedBlock;
pub use redefined_built_in_error::RedefinedBuiltInError;
pub use return_value_in_modifier::ReturnValueInModifier;
use serde::Serialize;
pub use storage_layout_for_abstract_contract::StorageLayoutForAbstractContract;
pub use trailing_switch_value_case::TrailingSwitchValueCase;
pub use unchecked_block_not_in_regular_block::UncheckedBlockNotInRegularBlock;
pub use unimplemented_function_with_modifiers::UnimplementedFunctionWithModifiers;
pub use unimplemented_modifier_must_be_virtual::UnimplementedModifierMustBeVirtual;
pub use uninitialized_constant::UninitializedConstant;
pub use unrecognized_assembly_natspec::UnrecognizedAssemblyNatSpec;
pub use using_for_functions_with_wildcard::UsingForFunctionsWithWildcard;
pub use using_for_wildcard_at_file_level::UsingForWildcardAtFileLevel;
pub use variable_declaration_not_in_block::VariableDeclarationNotInBlock;
pub use variable_in_interface::VariableInInterface;
pub use virtual_free_function::VirtualFreeFunction;
pub use virtual_private_function::VirtualPrivateFunction;
pub use yul_break_continue_outside_for_loop::YulBreakContinueOutsideForLoop;
pub use yul_function_in_for_loop_init::YulFunctionInForLoopInit;
pub use yul_leave_outside_function::YulLeaveOutsideFunction;

use crate::diagnostics::kinds::DiagnosticKind;
use crate::diagnostics::kinds::utils::define_diagnostic_kind;

define_diagnostic_kind! {
    parent_kind = DiagnosticKind::Structure;

    /// Group of diagnostics about structural shape.
    #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
    pub enum StructureDiagnosticKind {
        /// A `break` statement appears outside of any loop.
        BreakOutsideLoop(BreakOutsideLoop),

        /// A `try` statement has more than one catch clause of the same kind
        /// (two `Error`, two `Panic`, or two low-level clauses).
        DuplicateCatchClause(DuplicateCatchClause),
        /// A `try` statement declares a catch clause with an invalid selector
        /// name (not `Error`, `Panic`, or a low-level clause).
        InvalidCatchClauseName(InvalidCatchClauseName),

        /// A `continue` statement appears outside of any loop.
        ContinueOutsideLoop(ContinueOutsideLoop),

        /// A Yul `switch` statement declares more than one case with the same value.
        DuplicateYulSwitchCase(DuplicateYulSwitchCase),

        /// A Yul `break` or `continue` keyword appears outside of any for-loop body.
        YulBreakContinueOutsideForLoop(YulBreakContinueOutsideForLoop),
        /// A Yul function definition appears in the init block of a for-loop.
        YulFunctionInForLoopInit(YulFunctionInForLoopInit),
        /// A Yul `leave` keyword appears outside of a function.
        YulLeaveOutsideFunction(YulLeaveOutsideFunction),

        /// Using directives are only allowed at the file level, or inside contracts and libraries.
        InvalidUsingDirectiveContainer(InvalidUsingDirectiveContainer),
        /// A file-level `using` directive targets the wildcard type (`*`).
        UsingForWildcardAtFileLevel(UsingForWildcardAtFileLevel),
        /// A `using` directive attaching specific functions targets the wildcard type (`*`).
        UsingForFunctionsWithWildcard(UsingForFunctionsWithWildcard),
        /// A `global` `using` directive appears inside a contract, library or interface.
        GlobalUsingForInsideContract(GlobalUsingForInsideContract),
        /// A `global` `using` directive targets the wildcard type (`*`).
        GlobalUsingForWildcard(GlobalUsingForWildcard),

        /// A function has the same name as its enclosing container.
        FunctionNameMatchesContainer(FunctionNameMatchesContainer),

        /// A free function specifies a visibility modifier.
        FreeFunctionVisibility(FreeFunctionVisibility),
        /// A free function has one or more modifier invocations.
        FreeFunctionWithModifiers(FreeFunctionWithModifiers),
        /// A free function carries an `override` specifier.
        FreeFunctionWithOverride(FreeFunctionWithOverride),

        /// A non-free, non-constructor function does not specify a visibility modifier.
        MissingFunctionVisibility(MissingFunctionVisibility),

        /// A function declared in an interface is not `external`.
        InterfaceFunctionNotExternal(InterfaceFunctionNotExternal),

        /// A function declared in an interface has an implementation body.
        InterfaceFunctionCannotBeImplemented(InterfaceFunctionCannotBeImplemented),
        /// A function declared in an interface has one or more modifier invocations.
        InterfaceFunctionWithModifiers(InterfaceFunctionWithModifiers),
        /// A function without an implementation body has one or more modifier
        /// invocations.
        UnimplementedFunctionWithModifiers(UnimplementedFunctionWithModifiers),
        /// A function that requires an implementation body (a free function or a
        /// library function) has none.
        FunctionMustBeImplemented(FunctionMustBeImplemented),

        /// A non-`abstract` contract has an unimplemented function or modifier.
        ContractShouldBeAbstract(ContractShouldBeAbstract),
        /// A contract defines more than one constructor.
        MultipleConstructors(MultipleConstructors),
        /// A constructor is declared outside of a contract (i.e. in an interface or library).
        ConstructorNotInContract(ConstructorNotInContract),

        /// A function call's named-argument list contains two arguments with the same name.
        DuplicateNamedArgument(DuplicateNamedArgument),

        /// An assembly statement lists the same flag more than once.
        DuplicateAssemblyFlag(DuplicateAssemblyFlag),
        /// The `NatSpec` comment of an assembly statement isn't the one marking it as
        /// memory safe.
        UnrecognizedAssemblyNatSpec(UnrecognizedAssemblyNatSpec),
        /// An assembly statement is marked as memory safe with its `NatSpec` comment,
        /// instead of the `memory-safe` flag.
        DeprecatedAssemblyNatSpec(DeprecatedAssemblyNatSpec),

        /// A named parameter of a mapping type reuses a name already used by
        /// another parameter in the same or a nested mapping type.
        ConflictingMappingParameterName(ConflictingMappingParameterName),

        /// A constructor in an abstract contract is declared `public`.
        AbstractContractPublicConstructor(AbstractContractPublicConstructor),
        /// A constructor in a non-abstract contract is declared `internal`.
        NonAbstractContractInternalConstructor(NonAbstractContractInternalConstructor),

        /// An enum declares more than 256 members.
        EnumWithTooManyMembers(EnumWithTooManyMembers),
        /// An enum declares no members.
        EmptyEnum(EmptyEnum),

        /// A struct declares no members.
        EmptyStruct(EmptyStruct),

        /// A non-anonymous event declares more than 3 `indexed` parameters.
        EventWithTooManyIndexedParameters(EventWithTooManyIndexedParameters),
        /// An anonymous event declares more than 4 `indexed` parameters.
        AnonymousEventWithTooManyIndexedParameters(AnonymousEventWithTooManyIndexedParameters),

        /// An empty tuple appears on the left hand side of an assignment.
        EmptyTupleOnLhs(EmptyTupleOnLhs),
        /// A tuple expression used in a read position has a missing (empty)
        /// component.
        EmptyTupleComponent(EmptyTupleComponent),

        /// A contract defines more than one fallback function.
        MultipleFallbackFunctions(MultipleFallbackFunctions),
        /// A contract defines more than one receive function.
        MultipleReceiveFunctions(MultipleReceiveFunctions),

        /// An error is defined with a name reserved for a built-in error
        /// (`Error` or `Panic`).
        RedefinedBuiltInError(RedefinedBuiltInError),

        /// A library declares a fallback function.
        LibraryFallbackFunction(LibraryFallbackFunction),
        /// A library declares a receive function.
        LibraryReceiveFunction(LibraryReceiveFunction),
        /// A function declared in a library is marked `payable`.
        LibraryPayableFunction(LibraryPayableFunction),
        /// A library declares a state variable that is not `constant`.
        LibraryNonConstantStateVariable(LibraryNonConstantStateVariable),
        /// A function declared in a library is marked `virtual`.
        LibraryVirtualFunction(LibraryVirtualFunction),
        /// A modifier declared in a library is marked `virtual`.
        LibraryVirtualModifier(LibraryVirtualModifier),

        /// A modifier without an implementation body is not marked `virtual`.
        UnimplementedModifierMustBeVirtual(UnimplementedModifierMustBeVirtual),
        /// A modifier is defined or declared in an interface.
        ModifierInInterface(ModifierInInterface),

        /// An implemented modifier's body does not contain a placeholder statement (`_`).
        ModifierBodyWithoutPlaceholder(ModifierBodyWithoutPlaceholder),

        /// A placeholder statement (`_`) appears inside an `unchecked` block.
        PlaceholderInUncheckedBlock(PlaceholderInUncheckedBlock),

        /// A `return` statement in a modifier's body carries a value.
        ReturnValueInModifier(ReturnValueInModifier),

        /// A free function is marked `virtual`.
        VirtualFreeFunction(VirtualFreeFunction),
        /// A function is marked both `virtual` and `private`.
        VirtualPrivateFunction(VirtualPrivateFunction),

        /// An `internal` or `private` function is marked `payable`.
        PayableInternalOrPrivateFunction(PayableInternalOrPrivateFunction),
        /// A free function is marked `payable`.
        FreeFunctionPayable(FreeFunctionPayable),

        /// A `constant` is declared without an initializer value.
        UninitializedConstant(UninitializedConstant),

        /// A state variable that is not `public` has an `override` specifier.
        OverrideOnNonPublicStateVariable(OverrideOnNonPublicStateVariable),

        /// A variable declaration is used as the un-braced body of a control-flow
        /// statement, rather than inside a block.
        VariableDeclarationNotInBlock(VariableDeclarationNotInBlock),

        /// An `unchecked` block is used as the un-braced body of a control-flow
        /// statement, rather than directly inside a regular block.
        UncheckedBlockNotInRegularBlock(UncheckedBlockNotInRegularBlock),
        /// An `unchecked` block appears inside another `unchecked` block.
        NestedUncheckedBlock(NestedUncheckedBlock),

        /// A variable is declared in an interface.
        VariableInInterface(VariableInInterface),

        /// A return parameter of a function type is given a name.
        NamedFunctionTypeReturnParameter(NamedFunctionTypeReturnParameter),

        /// An abstract contract declares a storage layout (`layout at`) specifier.
        StorageLayoutForAbstractContract(StorageLayoutForAbstractContract),

        /// A Yul `switch` statement declared more than one `default` case.
        DuplicateSwitchDefaultCase(DuplicateSwitchDefaultCase),
        /// A Yul `switch` statement declared a `value` case after its `default` case.
        TrailingSwitchValueCase(TrailingSwitchValueCase),

        /// A diagnostic that is emitted when `pragma experimental ABIEncoderV2` or
        /// `pragma abicoder v2` is specified more than once in a Solidity source file.
        DuplicateAbicoderSpecifier(DuplicateAbicoderSpecifier),
    }
}
