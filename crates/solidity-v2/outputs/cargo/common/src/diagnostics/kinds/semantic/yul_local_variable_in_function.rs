use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul function references a local Solidity variable.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulLocalVariableInFunction;

impl DiagnosticExtensions for YulLocalVariableInFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-local-variable-in-function"
    }

    fn message(&self) -> String {
        "Cannot access local Solidity variables from inside an inline assembly function.".to_owned()
    }
}
