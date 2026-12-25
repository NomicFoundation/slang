use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a contract or interface inherits two or more
/// modifiers of the same name from different bases, in a version where
/// modifiers cannot be overridden.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AmbiguousInheritedModifier {
    /// The name of the modifiers.
    pub name: String,
}

impl DiagnosticExtensions for AmbiguousInheritedModifier {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/ambiguous-inherited-modifier"
    }

    fn message(&self) -> String {
        format!(
            "Two or more base classes define modifier with the same name: '{}'.",
            self.name
        )
    }
}
