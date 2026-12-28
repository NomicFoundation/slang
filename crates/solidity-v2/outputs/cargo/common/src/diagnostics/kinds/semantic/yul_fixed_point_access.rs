use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when inline assembly references a fixed-point variable.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulFixedPointAccess;

impl DiagnosticExtensions for YulFixedPointAccess {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-fixed-point-access"
    }

    fn message(&self) -> String {
        "A fixed-point variable cannot be accessed from inline assembly.".to_owned()
    }
}
