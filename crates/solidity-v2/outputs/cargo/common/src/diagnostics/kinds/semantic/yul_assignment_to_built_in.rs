use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul assignment targets a built-in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulAssignmentToBuiltIn {
    /// The built-in.
    pub name: String,
}

impl DiagnosticExtensions for YulAssignmentToBuiltIn {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-assignment-to-built-in"
    }

    fn message(&self) -> String {
        format!(
            "Built-in function '{name}' cannot be assigned to.",
            name = self.name,
        )
    }
}
