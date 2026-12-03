use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul variable is called.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulCallToVariable;

impl DiagnosticExtensions for YulCallToVariable {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-call-to-variable"
    }

    fn message(&self) -> String {
        "A variable cannot be called.".to_owned()
    }
}
