use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a `pure` function reads the state or the
/// environment, itself or through a modifier.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PureFunctionReadsState;

impl DiagnosticExtensions for PureFunctionReadsState {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/pure-function-reads-state"
    }

    fn message(&self) -> String {
        "A 'pure' function cannot read the state or the environment.".to_owned()
    }
}
