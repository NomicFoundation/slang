use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul function is referenced as a value.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulFunctionNotCalled {
    /// The function.
    pub name: String,
}

impl DiagnosticExtensions for YulFunctionNotCalled {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-function-not-called"
    }

    fn message(&self) -> String {
        format!("Function '{name}' must be called.", name = self.name)
    }
}
