use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when the items of an array literal hold a mapping,
/// directly or through a struct or an array, eg. `[m]` for a state variable
/// `mapping(uint => uint) m`. An array literal lives in memory, and a mapping
/// can only live in storage.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ArrayLiteralHoldsMapping;

impl DiagnosticExtensions for ArrayLiteralHoldsMapping {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/array-literal-holds-mapping"
    }

    fn message(&self) -> String {
        "An array literal cannot hold a mapping.".to_owned()
    }
}
