use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul argument or condition yields other than one
/// value.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulExpectedSingleValue {
    /// The values it yields.
    pub count: usize,
}

impl DiagnosticExtensions for YulExpectedSingleValue {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-expected-single-value"
    }

    fn message(&self) -> String {
        format!(
            "This expression must yield one value, but yields {count}.",
            count = self.count,
        )
    }
}
