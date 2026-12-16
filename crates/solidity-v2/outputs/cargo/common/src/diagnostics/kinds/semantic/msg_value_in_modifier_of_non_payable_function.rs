use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a `public` or `external` function, or a
/// constructor, invokes a modifier that reads `msg.value` without being
/// `payable`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MsgValueInModifierOfNonPayableFunction;

impl DiagnosticExtensions for MsgValueInModifierOfNonPayableFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/msg-value-in-modifier-of-non-payable-function"
    }

    fn message(&self) -> String {
        "A public function or constructor must be 'payable' to invoke a modifier that reads 'msg.value'.".to_owned()
    }
}
