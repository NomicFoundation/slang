use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a state variable that is not `public` has an
/// `override` specifier.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OverrideOnNonPublicStateVariable;

impl DiagnosticExtensions for OverrideOnNonPublicStateVariable {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "structure/override-on-non-public-state-variable"
    }

    fn message(&self) -> String {
        "'override' can only be used with 'public' state variables.".to_string()
    }
}
