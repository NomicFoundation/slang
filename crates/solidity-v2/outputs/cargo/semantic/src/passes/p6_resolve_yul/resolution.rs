use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::resolution::IdentifierNotFound;
use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    YulAssignmentRequiresVariable, YulAssignmentTargetNotFound, YulAssignmentToBuiltIn,
    YulBuiltInNotCalled, YulCallToVariable, YulFunctionNotCalled, YulFunctionNotFound,
    YulUsedBeforeDeclared,
};
use slang_solidity_v2_ir::ir;

use super::Pass;
use super::values::YulNameValues;
use crate::binder::{Definition, Resolution, ScopeId};
use crate::built_ins::{BuiltInsResolver, InternalBuiltIn, is_built_in_available};
use crate::passes::common::filter_overridden_definitions;

/// How a Yul identifier is used.
#[derive(Clone, Copy)]
pub(super) enum YulIdentifierUse {
    /// Read as a value.
    Value,
    /// Called as a function.
    Call,
    /// Assigned to.
    AssignmentTarget,
}

impl Pass<'_> {
    /// Reports each identifier that resolved to nothing where it is used: as
    /// used before its declaration when its scope declares it later, otherwise
    /// as unknown.
    pub(super) fn report_unresolved_yul_identifiers(&mut self) {
        if self.unresolved_identifiers.is_empty() {
            return;
        }
        for (identifier, scope_id, usage) in std::mem::take(&mut self.unresolved_identifiers) {
            let name = identifier.unparse().to_owned();
            match usage {
                // TODO(validation) SDR[859]: `pc` is an instruction that inline
                // assembly disallows, not an unknown function.
                YulIdentifierUse::Call => {
                    self.push_diagnostic(&identifier, YulFunctionNotFound { name });
                }
                _ if self.is_declared_later(scope_id, &name) => {
                    self.push_diagnostic(&identifier, YulUsedBeforeDeclared { name });
                }
                YulIdentifierUse::Value => self.push_diagnostic(&identifier, IdentifierNotFound),
                YulIdentifierUse::AssignmentTarget => {
                    self.push_diagnostic(&identifier, YulAssignmentTargetNotFound);
                }
            }
        }
    }

    /// Whether `name`, unresolved in `scope_id` where it is used, names a Yul
    /// variable now that every declaration is in place.
    fn is_declared_later(&self, scope_id: ScopeId, name: &str) -> bool {
        let Resolution::Definition(definition_id) = self.binder.resolve_in_scope(scope_id, name)
        else {
            return false;
        };
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::YulVariable(_))
        )
    }

    /// Reports `identifier` when what it resolves to (`resolution`, which
    /// gives `values`) cannot be used as `usage`: a function read as a value,
    /// a variable called, a function assigned to, and so on.
    pub(super) fn check_yul_identifier_use(
        &mut self,
        identifier: &ir::Identifier,
        resolution: &Resolution,
        values: YulNameValues,
        usage: YulIdentifierUse,
    ) {
        let name = || identifier.unparse().to_owned();
        let kind: Option<DiagnosticKind> = match (resolution, values, usage) {
            (Resolution::BuiltIn(_), YulNameValues::Function { .. }, YulIdentifierUse::Value) => {
                Some(YulBuiltInNotCalled { name: name() }.into())
            }
            (
                Resolution::BuiltIn(_),
                YulNameValues::Function { .. },
                YulIdentifierUse::AssignmentTarget,
            ) => Some(YulAssignmentToBuiltIn { name: name() }.into()),
            (
                Resolution::Definition(_),
                YulNameValues::Function { .. },
                YulIdentifierUse::Value,
            ) => Some(YulFunctionNotCalled { name: name() }.into()),
            (
                Resolution::Definition(_),
                YulNameValues::Function { .. },
                YulIdentifierUse::AssignmentTarget,
            ) => Some(YulAssignmentRequiresVariable.into()),
            (Resolution::Definition(_), YulNameValues::YulVariable, YulIdentifierUse::Call) => {
                Some(YulCallToVariable.into())
            }
            (Resolution::Definition(_), YulNameValues::Value, YulIdentifierUse::Call) => {
                Some(YulFunctionNotFound { name: name() }.into())
            }
            _ => None,
        };
        if let Some(kind) = kind {
            self.push_diagnostic(identifier, kind);
        }
    }

    // Records a Solidity definition referenced from within the assembly block.
    // Yul definitions (functions/parameters/variables) and non-`Definition`
    // resolutions (built-ins, ambiguous, unresolved) are ignored, and each
    // Solidity definition is recorded at most once.
    pub(super) fn record_solidity_reference(&mut self, resolution: &Resolution) {
        let Resolution::Definition(node_id) = resolution else {
            return;
        };
        let is_solidity = self
            .binder
            .find_definition_by_id(*node_id)
            .is_some_and(|definition| !definition.is_yul());
        if is_solidity && !self.solidity_references.contains(node_id) {
            self.solidity_references.push(*node_id);
        }
    }

    // This is a "top-level" resolution method for symbols in a Yul context.
    pub(super) fn resolve_symbol_in_yul_scope(
        &self,
        scope_id: ScopeId,
        symbol: &str,
    ) -> Resolution {
        let built_in = InternalBuiltIn::lookup_yul_global(symbol);

        // An *available* built-in resolves first, since strictly speaking its
        // name is a reserved keyword. Declaring it is reported as a built-in
        // redeclaration, so no user definition can legally be in scope under
        // that name anyway.
        if built_in.is_some_and(|built_in| {
            is_built_in_available(built_in, self.binder.language_version(), self.evm_target)
        }) {
            return built_in.into();
        }

        // A built-in that isn't available for the current version/target doesn't
        // reserve its name, so it must not shadow a user definition: before
        // Cancun, `let mcopy := 1` is a legal declaration and a later `mcopy`
        // refers to that variable, not to the built-in.
        //
        // Falling back to the unavailable built-in keeps the more precise
        // "introduced in <version/target>" diagnostic for a reference that has
        // no declaration in scope.
        filter_overridden_definitions(
            self.binder,
            self.types,
            self.binder.resolve_in_scope(scope_id, symbol),
        )
        .or_else(|| built_in.into())
    }

    pub(super) fn resolve_symbol_in_enclosing_solidity_scope(&self, symbol: &str) -> Resolution {
        filter_overridden_definitions(
            self.binder,
            self.types,
            self.binder
                .resolve_in_scope(self.current_solidity_scope_id(), symbol),
        )
    }

    pub(super) fn resolve_yul_suffix(
        &self,
        symbol: &str,
        parent_resolution: &Resolution,
    ) -> Resolution {
        match parent_resolution {
            Resolution::Definition(node_id) => {
                if let Some(definition) = self.binder.find_definition_by_id(*node_id) {
                    BuiltInsResolver::lookup_yul_suffix(definition, symbol).into()
                } else {
                    Resolution::Unresolved
                }
            }
            Resolution::Unresolved | Resolution::Ambiguous(_) | Resolution::BuiltIn(_) => {
                Resolution::Unresolved
            }
        }
    }
}
