use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a `public` or `external` function, or a
/// constructor, reads `msg.value` without being `payable`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MsgValueInNonPayableFunction;

impl DiagnosticExtensions for MsgValueInNonPayableFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/msg-value-in-non-payable-function"
    }

    fn message(&self) -> String {
        "A public function or constructor must be 'payable' to read 'msg.value'.".to_owned()
    }
}
