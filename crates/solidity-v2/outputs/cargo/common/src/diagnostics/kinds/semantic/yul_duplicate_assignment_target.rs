use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul assignment targets a variable twice.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulDuplicateAssignmentTarget {
    /// The variable.
    pub name: String,
}

impl DiagnosticExtensions for YulDuplicateAssignmentTarget {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-duplicate-assignment-target"
    }

    fn message(&self) -> String {
        format!(
            "Variable '{name}' is assigned more than once in the same assignment.",
            name = self.name,
        )
    }
}
