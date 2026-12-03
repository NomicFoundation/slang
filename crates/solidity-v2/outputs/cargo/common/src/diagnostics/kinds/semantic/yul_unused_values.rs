use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul expression statement yields values.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulUnusedValues {
    /// The values it yields.
    pub count: usize,
}

impl DiagnosticExtensions for YulUnusedValues {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-unused-values"
    }

    fn message(&self) -> String {
        format!(
            "An expression statement must yield no value, but this one yields {count}.",
            count = self.count,
        )
    }
}
