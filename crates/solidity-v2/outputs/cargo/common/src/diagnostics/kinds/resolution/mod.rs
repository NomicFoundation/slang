mod ambiguous_reference;
mod ambiguous_yul_reference;
mod built_in_redeclaration;
mod contract_not_base;
mod declaration_kind;
mod duplicate_event_definition;
mod duplicate_function_definition;
mod external_declaration_shadowing;
mod identifier_not_error;
mod identifier_not_event;
mod identifier_not_found;
mod identifier_not_modifier;
mod identifier_not_modifier_or_base;
mod identifier_not_namespace;
mod identifier_not_type_name;
mod identifier_redeclaration;
mod imported_declaration_not_found;
mod incompatible_built_in_target;
mod incompatible_built_in_version;
mod member_not_found;
mod modifier_not_in_contract_hierarchy;
mod namespace_member_not_found;
mod no_matching_callable_declaration;
mod override_not_a_contract;
mod using_clause_function_not_free_or_library;
mod using_clause_not_function;
mod using_clause_not_library;

pub use ambiguous_reference::AmbiguousReference;
pub use ambiguous_yul_reference::AmbiguousYulReference;
pub use built_in_redeclaration::BuiltInRedeclaration;
pub use contract_not_base::ContractNotBase;
pub use declaration_kind::DeclarationKind;
pub use duplicate_event_definition::DuplicateEventDefinition;
pub use duplicate_function_definition::DuplicateFunctionDefinition;
pub use external_declaration_shadowing::ExternalDeclarationShadowing;
pub use identifier_not_error::IdentifierNotError;
pub use identifier_not_event::IdentifierNotEvent;
pub use identifier_not_found::IdentifierNotFound;
pub use identifier_not_modifier::IdentifierNotModifier;
pub use identifier_not_modifier_or_base::IdentifierNotModifierOrBase;
pub use identifier_not_namespace::IdentifierNotNamespace;
pub use identifier_not_type_name::IdentifierNotTypeName;
pub use identifier_redeclaration::IdentifierRedeclaration;
pub use imported_declaration_not_found::ImportedDeclarationNotFound;
pub use incompatible_built_in_target::IncompatibleBuiltInTarget;
pub use incompatible_built_in_version::IncompatibleBuiltInVersion;
pub use member_not_found::MemberNotFound;
pub use modifier_not_in_contract_hierarchy::ModifierNotInContractHierarchy;
pub use namespace_member_not_found::NamespaceMemberNotFound;
pub use no_matching_callable_declaration::NoMatchingCallableDeclaration;
pub use override_not_a_contract::OverrideNotAContract;
use serde::Serialize;
pub use using_clause_function_not_free_or_library::UsingClauseFunctionNotFreeOrLibrary;
pub use using_clause_not_function::UsingClauseNotFunction;
pub use using_clause_not_library::UsingClauseNotLibrary;

use crate::diagnostics::kinds::DiagnosticKind;
use crate::diagnostics::kinds::utils::define_diagnostic_kind;

define_diagnostic_kind! {
    parent_kind = DiagnosticKind::Resolution;

    /// Group of diagnostics for undeclared identifiers, duplicate
    /// definitions, import failures, shadowing, ambiguous references,
    /// scope errors, and incompatible built-ins.
    #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
    pub enum ResolutionDiagnosticKind {
        /// An identifier could not be resolved.
        IdentifierNotFound(IdentifierNotFound),
        /// An identifier was declared more than once in the same scope.
        IdentifierRedeclaration(IdentifierRedeclaration),
        /// Two functions visible under the same name have parameter lists that
        /// an external call cannot tell apart.
        DuplicateFunctionDefinition(DuplicateFunctionDefinition),
        /// Two events visible under the same name have parameter lists that an
        /// external call cannot tell apart.
        DuplicateEventDefinition(DuplicateEventDefinition),
        /// A Yul declaration reused the reserved name of a Yul built-in.
        BuiltInRedeclaration(BuiltInRedeclaration),
        /// A Yul variable declaration shadows a declaration (Solidity or
        /// built-in) visible from outside the assembly block.
        ExternalDeclarationShadowing(ExternalDeclarationShadowing),
        /// A symbol in an import deconstruction is not declared in the
        /// imported file.
        ImportedDeclarationNotFound(ImportedDeclarationNotFound),
        /// A reference matches more than one declaration, and neither the call
        /// arguments nor the context narrow it down to a single one.
        AmbiguousReference(AmbiguousReference),
        /// A Yul identifier matches more than one declaration, which Yul cannot
        /// disambiguate.
        AmbiguousYulReference(AmbiguousYulReference),
        /// No overload of a call's operand accepts the arguments given.
        NoMatchingCallableDeclaration(NoMatchingCallableDeclaration),
        /// A member access named something its operand's type does not
        /// provide.
        MemberNotFound(MemberNotFound),
        /// An identifier path named something its qualifier does not provide.
        NamespaceMemberNotFound(NamespaceMemberNotFound),
        /// A qualifier in an identifier path names a declaration that has no
        /// members.
        IdentifierNotNamespace(IdentifierNotNamespace),

        /// A symbol in a `using {...} for` directive names a declaration that
        /// is not a function.
        UsingClauseNotFunction(UsingClauseNotFunction),
        /// A `using {...} for` directive attached a function that is neither
        /// file-level nor a library function.
        UsingClauseFunctionNotFreeOrLibrary(UsingClauseFunctionNotFreeOrLibrary),
        /// The library name in a `using ... for` directive names a declaration
        /// that is not a library.
        UsingClauseNotLibrary(UsingClauseNotLibrary),
        /// A modifier invocation names a modifier from outside the enclosing
        /// contract's hierarchy.
        ModifierNotInContractHierarchy(ModifierNotInContractHierarchy),
        /// The target of a `revert` is not an error.
        IdentifierNotError(IdentifierNotError),
        /// The target of an `emit` is not an event.
        IdentifierNotEvent(IdentifierNotEvent),
        /// A modifier invocation in the header of a function other than a
        /// constructor does not name a modifier.
        IdentifierNotModifier(IdentifierNotModifier),
        /// A modifier invocation in a constructor's header names neither a
        /// modifier nor a base contract.
        IdentifierNotModifierOrBase(IdentifierNotModifierOrBase),
        /// A modifier invocation in a constructor's header names a contract
        /// or interface that is not a base of the constructor's contract.
        ContractNotBase(ContractNotBase),
        /// An entry of an `override` list is neither a contract nor an
        /// interface.
        OverrideNotAContract(OverrideNotAContract),
        /// A type name resolved to a declaration that is not a type.
        IdentifierNotTypeName(IdentifierNotTypeName),

        /// A built-in is not compatible with the currently selected language version.
        IncompatibleBuiltInVersion(IncompatibleBuiltInVersion),
        /// A built-in is not compatible with the currently selected EVM target.
        IncompatibleBuiltInTarget(IncompatibleBuiltInTarget),
    }
}
