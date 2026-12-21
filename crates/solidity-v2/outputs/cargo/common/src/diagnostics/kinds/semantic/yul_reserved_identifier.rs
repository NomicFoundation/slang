use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul declaration takes the name of an EVM instruction
/// or an object built-in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulReservedIdentifier {
    /// The name.
    pub name: String,
}

impl DiagnosticExtensions for YulReservedIdentifier {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-reserved-identifier"
    }

    fn message(&self) -> String {
        format!("The identifier '{name}' is reserved.", name = self.name)
    }
}
