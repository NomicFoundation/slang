use serde::Serialize;

use super::DeclarationKind;
use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// A type name resolved to a declaration that is not a type, like a variable, a
/// function, an event, or a library outside of `type(...)`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IdentifierNotTypeName {
    /// What the identifier names instead.
    pub found: DeclarationKind,
}

impl DiagnosticExtensions for IdentifierNotTypeName {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/identifier-not-type-name"
    }

    fn message(&self) -> String {
        format!(
            "Expected a type name, but found {}.",
            self.found.with_article()
        )
    }
}
