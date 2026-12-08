use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// The target of a `revert` resolved to a declaration that is not an error.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IdentifierNotError {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for IdentifierNotError {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/identifier-not-error"
    }

    fn message(&self) -> String {
        format!(
            "Expected an error, but found {}.",
            self.found.with_article()
        )
    }
}
