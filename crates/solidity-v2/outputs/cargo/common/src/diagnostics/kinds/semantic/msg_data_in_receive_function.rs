use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a `receive` function reads `msg.data`, which is
/// always empty there.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MsgDataInReceiveFunction;

impl DiagnosticExtensions for MsgDataInReceiveFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/msg-data-in-receive-function"
    }

    fn message(&self) -> String {
        "A 'receive' function cannot read 'msg.data'.".to_owned()
    }
}
