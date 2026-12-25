use itertools::Itertools;
use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when an override list names contracts whose members the
/// member does not override.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct InvalidOverrideListContracts {
    /// The names of those contracts, sorted.
    pub contracts: Vec<String>,
}

impl DiagnosticExtensions for InvalidOverrideListContracts {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/invalid-override-list-contracts"
    }

    fn message(&self) -> String {
        format!(
            "Invalid {} {} specified in override list.",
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
