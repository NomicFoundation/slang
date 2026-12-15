use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted for every reference to `selfdestruct`, deprecated
/// since Solidity 0.8.18. From 0.8.24 the wording explains the EIP-6780
/// behavior change that shipped with Cancun.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DeprecatedSelfdestruct {
    /// Whether the wording explains EIP-6780 (language version 0.8.24 and
    /// later).
    pub eip6780: bool,
}

impl DiagnosticExtensions for DeprecatedSelfdestruct {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Warning
    }

    fn code(&self) -> &'static str {
        "semantic/deprecated-selfdestruct"
    }

    fn message(&self) -> String {
        if self.eip6780 {
            "`selfdestruct` is deprecated. Since the Cancun hard fork the opcode only transfers the contract's Ether and no longer deletes its code and data, unless executed in the transaction that created the contract (EIP-6780)."
        } else {
            "`selfdestruct` is deprecated, and the underlying opcode will eventually undergo breaking changes."
        }
        .to_owned()
    }
}
