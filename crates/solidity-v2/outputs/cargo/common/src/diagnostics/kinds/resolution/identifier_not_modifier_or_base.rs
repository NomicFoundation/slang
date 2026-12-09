use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// A modifier invocation in a constructor's header resolved to a declaration
/// that is neither a modifier nor a base of the enclosing contract, whose
/// constructor it would invoke.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IdentifierNotModifierOrBase {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for IdentifierNotModifierOrBase {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/identifier-not-modifier-or-base"
    }

    fn message(&self) -> String {
        format!(
            "Expected a modifier or a base contract, but found {}.",
            self.found.with_article()
        )
    }
}
