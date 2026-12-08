use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// A modifier invocation in the header of a function other than a constructor
/// resolved to a declaration that is not a modifier.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IdentifierNotModifier {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for IdentifierNotModifier {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/identifier-not-modifier"
    }

    fn message(&self) -> String {
        format!(
            "Expected a modifier, but found {}.",
            self.found.with_article()
        )
    }
}
