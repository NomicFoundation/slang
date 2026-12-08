use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// The target of an `emit` resolved to a declaration that is not an event.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IdentifierNotEvent {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for IdentifierNotEvent {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/identifier-not-event"
    }

    fn message(&self) -> String {
        format!(
            "Expected an event, but found {}.",
            self.found.with_article()
        )
    }
}
