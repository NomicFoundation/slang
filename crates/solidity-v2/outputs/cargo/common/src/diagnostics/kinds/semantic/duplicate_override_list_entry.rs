use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when an override list names the same contract more than
/// once. Reported on each repeated entry after the first.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DuplicateOverrideListEntry {
    /// The repeated entry, as written.
    pub contract: String,
    /// The name of the member declaring the list.
    pub member: String,
}

impl DiagnosticExtensions for DuplicateOverrideListEntry {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/duplicate-override-list-entry"
    }

    fn message(&self) -> String {
        format!(
            "Duplicate contract '{}' found in override list of '{}'.",
            self.contract, self.member
        )
    }
}
