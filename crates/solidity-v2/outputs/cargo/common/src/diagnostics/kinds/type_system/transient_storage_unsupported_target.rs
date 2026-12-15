use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted for a transient state variable on an EVM target older
/// than Cancun. The transient storage opcodes exist only from Cancun on, so
/// the declaration itself is an error on an older target.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TransientStorageUnsupportedTarget;

impl DiagnosticExtensions for TransientStorageUnsupportedTarget {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/transient-storage-unsupported-target"
    }

    fn message(&self) -> String {
        "Transient storage is not supported by EVM targets older than Cancun.".to_owned()
    }
}
