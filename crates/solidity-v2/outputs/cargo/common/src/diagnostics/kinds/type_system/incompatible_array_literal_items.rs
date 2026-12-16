use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when the items of an array literal have no type all of
/// them can convert to, eg. `[1, true]` or `[uint8(1), int8(1)]`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IncompatibleArrayLiteralItems;

impl DiagnosticExtensions for IncompatibleArrayLiteralItems {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/incompatible-array-literal-items"
    }

    fn message(&self) -> String {
        "The items of this array literal have no common type.".to_owned()
    }
}
