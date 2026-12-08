use serde::Serialize;

/// The kind of declaration an identifier path names, where the context
/// expected a different kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum DeclarationKind {
    Contract,
    Interface,
    Library,
    Struct,
    Enum,
    EnumMember,
    UserDefinedValueType,
    Function,
    Modifier,
    Event,
    Error,
    StateVariable,
    Constant,
    LocalVariable,
    Parameter,
    ImportAlias,
}

impl DeclarationKind {
    /// The kind as it reads in a diagnostic message, with its article (e.g.
    /// `an event`).
    pub(crate) fn with_article(self) -> &'static str {
        match self {
            Self::Contract => "a contract",
            Self::Interface => "an interface",
            Self::Library => "a library",
            Self::Struct => "a struct",
            Self::Enum => "an enum",
            Self::EnumMember => "an enum member",
            Self::UserDefinedValueType => "a user-defined value type",
            Self::Function => "a function",
            Self::Modifier => "a modifier",
            Self::Event => "an event",
            Self::Error => "an error",
            Self::StateVariable => "a state variable",
            Self::Constant => "a constant",
            Self::LocalVariable => "a local variable",
            Self::Parameter => "a parameter",
            Self::ImportAlias => "an import alias",
        }
    }
}
