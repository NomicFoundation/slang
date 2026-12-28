use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul call names no Yul function or built-in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulFunctionNotFound {
    /// The called name.
    pub name: String,
}

impl DiagnosticExtensions for YulFunctionNotFound {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-function-not-found"
    }

    fn message(&self) -> String {
        format!("Function '{name}' is not declared.", name = self.name)
    }
}
