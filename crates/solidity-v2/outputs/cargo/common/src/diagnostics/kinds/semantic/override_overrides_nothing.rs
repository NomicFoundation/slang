use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::kinds::semantic::OverridableKind;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a member has an `override` specifier but overrides
/// no inherited member.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OverrideOverridesNothing {
    /// The kind of the member with the specifier.
    pub kind: OverridableKind,
}

impl DiagnosticExtensions for OverrideOverridesNothing {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/override-overrides-nothing"
    }

    fn message(&self) -> String {
        format!(
            "The {} has 'override' specified but does not override anything.",
            self.kind.as_str()
        )
    }
}
