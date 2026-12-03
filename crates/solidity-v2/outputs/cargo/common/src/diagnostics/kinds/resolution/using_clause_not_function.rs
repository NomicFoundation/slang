use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// A symbol in a `using {...} for` directive names a declaration that is not a
/// function.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UsingClauseNotFunction;

impl DiagnosticExtensions for UsingClauseNotFunction {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/using-clause-not-function"
    }

    fn message(&self) -> String {
        "Identifier is not a function name.".to_owned()
    }
}
