use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when the common type of the items of an array literal
/// cannot be written as a type name, so it cannot be the element type of an
/// array, eg. a tuple in `[(1, 2)]` or a public library function in `[L.f]`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ArrayLiteralTypeNotNameable;

impl DiagnosticExtensions for ArrayLiteralTypeNotNameable {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/array-literal-type-not-nameable"
    }

    fn message(&self) -> String {
        "The items of this array literal have no type that can be named.".to_owned()
    }
}
