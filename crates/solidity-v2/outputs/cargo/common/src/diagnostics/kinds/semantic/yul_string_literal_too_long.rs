use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul string literal is longer than a word.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulStringLiteralTooLong {
    /// Its length in bytes.
    pub length: usize,
}

impl DiagnosticExtensions for YulStringLiteralTooLong {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-string-literal-too-long"
    }

    fn message(&self) -> String {
        format!(
            "This string literal is {length} bytes long, more than the 32 bytes a word holds.",
            length = self.length,
        )
    }
}
