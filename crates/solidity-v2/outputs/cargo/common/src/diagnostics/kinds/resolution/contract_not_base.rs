use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// A modifier invocation in a constructor's header names a contract or
/// interface that is not a base of the contract declaring the constructor, so
/// it has no base constructor to invoke.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ContractNotBase {
    /// The name of the contract or interface invoked.
    pub name: String,
    /// The name of the contract declaring the constructor.
    pub contract_name: String,
}

impl DiagnosticExtensions for ContractNotBase {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "resolution/contract-not-base"
    }

    fn message(&self) -> String {
        format!(
            "Expected a base contract, but '{}' is not a base of '{}'.",
            self.name, self.contract_name
        )
    }
}
