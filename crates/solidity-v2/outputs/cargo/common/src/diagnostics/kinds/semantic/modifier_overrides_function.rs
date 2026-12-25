use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a modifier has the name of an inherited function or
/// `public` state variable.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ModifierOverridesFunction;

impl DiagnosticExtensions for ModifierOverridesFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/modifier-overrides-function"
    }

    fn message(&self) -> String {
        "Override changes function or public state variable to modifier.".to_string()
    }
}
