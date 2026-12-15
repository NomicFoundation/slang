use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted for a transient state variable of a reference type.
/// Transient storage holds single words, so solc only allows value types
/// there, at every language version.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TransientReferenceType;

impl DiagnosticExtensions for TransientReferenceType {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/transient-reference-type"
    }

    fn message(&self) -> String {
        "The transient data location only supports value types.".to_owned()
    }
}
