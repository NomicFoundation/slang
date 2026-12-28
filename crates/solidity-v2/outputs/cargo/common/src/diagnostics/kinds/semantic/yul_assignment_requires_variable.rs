use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul assignment targets a function.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulAssignmentRequiresVariable;

impl DiagnosticExtensions for YulAssignmentRequiresVariable {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-assignment-requires-variable"
    }

    fn message(&self) -> String {
        "Only a variable can be assigned to.".to_owned()
    }
}
