use serde::Serialize;

use crate::diagnostics::extensions::DiagnosticExtensions;
use crate::diagnostics::severity::DiagnosticSeverity;

/// What has no value.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum ComponentKind {
    /// An item of an array literal, eg. `[f()]`.
    ArrayLiteralItem,
    /// A component of a tuple, eg. `(f(), 1)`.
    TupleComponent,
}

/// Diagnostic emitted when an item of an array literal or a component of a
/// tuple has no value, such as a call to a function that returns nothing, eg.
/// `[f()]` or `(f(), 1)`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ComponentWithoutValue {
    /// What has no value.
    pub kind: ComponentKind,
}

impl DiagnosticExtensions for ComponentWithoutValue {
    fn severity(&self) -> DiagnosticSeverity {
        DiagnosticSeverity::Error
    }

    fn code(&self) -> &'static str {
        "type-system/component-without-value"
    }

    fn message(&self) -> String {
        match self.kind {
            ComponentKind::ArrayLiteralItem => "This array literal item has no value.",
            ComponentKind::TupleComponent => "This tuple component has no value.",
        }
        .to_owned()
    }
}
