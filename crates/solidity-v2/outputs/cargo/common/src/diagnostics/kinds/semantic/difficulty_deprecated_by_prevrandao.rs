use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted for a reference to `block.difficulty` on a Paris or
/// newer EVM target, where the opcode returns the beacon-chain randomness
/// instead of the proof-of-work difficulty.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DifficultyDeprecatedByPrevrandao;

impl DiagnosticExtensions for DifficultyDeprecatedByPrevrandao {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Warning
    }

    fn code(&self) -> &'static str {
        "semantic/difficulty-deprecated-by-prevrandao"
    }

    fn message(&self) -> String {
        "Since the Paris hard fork `block.difficulty` is replaced by `block.prevrandao` and returns a random number based on the beacon chain.".to_owned()
    }
}
