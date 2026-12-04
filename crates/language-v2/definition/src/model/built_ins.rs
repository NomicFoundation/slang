use language_v2_internal_macros::{ParseInputTokens, WriteOutputTokens, derive_spanned_type};
use serde::{Deserialize, Serialize};

use crate::model::{Code, EvmTargetSpecifier, Identifier, VersionSpecifier};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInContext {
    pub name: Identifier,
    pub scopes: Vec<BuiltInScope>,

    /// Names that cannot be declared in this context within their own ranges,
    /// whether or not a built-in of that name is available there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserved_names: Option<Vec<ReservedName>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInScope {
    pub name: Identifier,
    pub definitions: Vec<BuiltInDefinition>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInDefinition {
    pub name: Identifier,

    /// How the built-in is spelled in source.
    pub spelling: String,

    /// The version range this built-in is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<VersionSpecifier>,

    /// The EVM target range this built-in is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evm_enabled: Option<EvmTargetSpecifier>,

    /// A verbatim Rust type to use in the definition of the variant in the
    /// internal enum if required for correct resolution or typing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_parameter: Option<Code>,

    /// The number of arguments and of return values of a Yul built-in
    /// function.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yul_arity: Option<YulArity>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct YulArity {
    pub parameters: u8,
    pub returns: u8,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct ReservedName {
    pub spelling: String,

    /// The version range the name is reserved in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<VersionSpecifier>,

    /// The EVM target range the name is reserved in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evm_enabled: Option<EvmTargetSpecifier>,
}
