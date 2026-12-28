use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// Diagnostic emitted when a Yul `let` declares a different number of variables
/// than its value yields.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct YulDeclarationCountMismatch {
    /// The variables declared.
    pub variables: usize,
    /// The values given.
    pub values: usize,
}

impl DiagnosticExtensions for YulDeclarationCountMismatch {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "semantic/yul-declaration-count-mismatch"
    }

    fn message(&self) -> String {
        let s = if self.variables == 1 { "" } else { "s" };
        let values_s = if self.values == 1 { "" } else { "s" };
        format!(
            "The declaration has {variables} variable{s} but {values} value{values_s}.",
            variables = self.variables,
            values = self.values,
        )
    }
}
