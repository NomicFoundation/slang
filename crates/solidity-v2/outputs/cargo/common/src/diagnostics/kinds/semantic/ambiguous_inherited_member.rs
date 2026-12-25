use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::kinds::semantic::OverridableKind;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a contract or interface inherits two or more
/// definitions of the same function or modifier from different bases, and
/// does not override it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AmbiguousInheritedMember {
    /// The kind of the inherited definitions. A public state variable counts
    /// as a function.
    pub kind: OverridableKind,
    /// The name of the inherited definitions, or the keyword of a fallback or
    /// receive.
    pub name: String,
}

impl DiagnosticExtensions for AmbiguousInheritedMember {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/ambiguous-inherited-member"
    }

    fn message(&self) -> String {
        format!(
            "Derived contract must override {} '{}', which two or more base classes define with the same {}.",
            self.kind.as_str(),
            self.name,
            match self.kind {
                OverridableKind::Modifier => "name",
                OverridableKind::Function | OverridableKind::PublicStateVariable => {
                    "name and parameter types"
                }
            }
        )
    }
}
