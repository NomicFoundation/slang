use itertools::Itertools;
use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::kinds::semantic::OverridableKind;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a member overrides members of two or more
/// contracts, and its override list leaves some of them out.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MissingOverriddenContracts {
    /// The kind of the overriding member.
    pub kind: OverridableKind,
    /// The names of the contracts missing from the list, sorted.
    pub contracts: Vec<String>,
}

impl DiagnosticExtensions for MissingOverriddenContracts {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/missing-overridden-contracts"
    }

    fn message(&self) -> String {
        format!(
            "The {} needs to specify overridden {} {}.",
            self.kind.as_str(),
            if self.contracts.len() > 1 {
                "contracts"
            } else {
                "contract"
            },
            self.contracts
                .iter()
                .map(|name| format!("'{name}'"))
                .join(", ")
        )
    }
}
