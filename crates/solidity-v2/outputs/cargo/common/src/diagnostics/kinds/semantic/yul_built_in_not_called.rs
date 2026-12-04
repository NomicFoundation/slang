use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul built-in function is referenced as a value.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulBuiltInNotCalled {
    /// The built-in.
    pub name: String,
}

impl DiagnosticExtensions for YulBuiltInNotCalled {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-built-in-not-called"
    }

    fn message(&self) -> String {
        format!(
            "Built-in function '{name}' must be called.",
            name = self.name,
        )
    }
}
