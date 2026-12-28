use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul call passes a different number of arguments
/// than the function takes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulWrongArgumentCount {
    /// The called function.
    pub name: String,
    /// The parameters it takes.
    pub expected: usize,
    /// The arguments given.
    pub given: usize,
}

impl DiagnosticExtensions for YulWrongArgumentCount {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-wrong-argument-count"
    }

    fn message(&self) -> String {
        let s = if self.expected == 1 { "" } else { "s" };
        format!(
            "Function '{name}' takes {expected} argument{s} but is given {given}.",
            name = self.name,
            expected = self.expected,
            given = self.given,
        )
    }
}
