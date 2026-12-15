use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted for a reference to `block.prevrandao` on an EVM target
/// older than Paris, where the opcode still returns the proof-of-work
/// difficulty.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BlockPrevrandaoNotSupported;

impl DiagnosticExtensions for BlockPrevrandaoNotSupported {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Warning
    }

    fn code(&self) -> &'static str {
        "semantic/block-prevrandao-not-supported"
    }

    fn message(&self) -> String {
        "'block.prevrandao' is not available before the Paris hard fork and reads the difficulty instead.".to_owned()
    }
}
