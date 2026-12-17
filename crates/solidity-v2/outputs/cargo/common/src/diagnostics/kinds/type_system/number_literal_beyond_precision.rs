use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a decimal number literal with an exponent has a
/// numerator or denominator beyond the 4096 bits of a rational constant.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct NumberLiteralBeyondPrecision;

impl DiagnosticExtensions for NumberLiteralBeyondPrecision {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/number-literal-beyond-precision"
    }

    fn message(&self) -> String {
        "Number literal exceeds the 4096-bit precision of a rational constant.".to_owned()
    }
}
