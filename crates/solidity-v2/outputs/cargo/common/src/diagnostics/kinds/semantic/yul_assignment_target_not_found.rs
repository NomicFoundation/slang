use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul assignment targets a name that resolves to
/// nothing.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulAssignmentTargetNotFound;

impl DiagnosticExtensions for YulAssignmentTargetNotFound {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-assignment-target-not-found"
    }

    fn message(&self) -> String {
        "The assignment target is not a declared variable.".to_owned()
    }
}
