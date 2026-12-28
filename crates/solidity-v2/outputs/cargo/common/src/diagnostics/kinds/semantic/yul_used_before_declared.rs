use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul variable is referenced before its `let`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulUsedBeforeDeclared {
    /// The variable.
    pub name: String,
}

impl DiagnosticExtensions for YulUsedBeforeDeclared {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-used-before-declared"
    }

    fn message(&self) -> String {
        format!(
            "Variable '{name}' is used before it is declared.",
            name = self.name,
        )
    }
}
