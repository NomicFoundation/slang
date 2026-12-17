use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::kinds::semantic::StateMutability;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a `pure` or `view` function modifies the state,
/// itself or through a modifier.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FunctionModifiesState {
    /// The mutability the function declares, `pure` or `view`.
    pub mutability: StateMutability,
}

impl DiagnosticExtensions for FunctionModifiesState {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/function-modifies-state"
    }

    fn message(&self) -> String {
        format!(
            "A '{mutability}' function cannot modify the state.",
            mutability = self.mutability.as_str()
        )
    }
}
