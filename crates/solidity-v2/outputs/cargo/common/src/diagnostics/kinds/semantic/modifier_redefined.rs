use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a modifier has the name of an inherited modifier,
/// in a version where modifiers cannot be overridden.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ModifierRedefined {
    /// The name of the modifier.
    pub name: String,
}

impl DiagnosticExtensions for ModifierRedefined {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/modifier-redefined"
    }

    fn message(&self) -> String {
        format!(
            "Modifier '{}' is already defined in a base contract and cannot be overridden.",
            self.name
        )
    }
}
