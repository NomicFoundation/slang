use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// The library name in a `using ... for` directive names a declaration that is
/// not a library.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct UsingClauseNotLibrary {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for UsingClauseNotLibrary {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/using-clause-not-library"
    }

    fn message(&self) -> String {
        format!(
            "Expected a library, but found {}.",
            self.found.with_article()
        )
    }
}
