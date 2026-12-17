use language_v2_internal_macros::{ParseInputTokens, WriteOutputTokens, derive_spanned_type};
use serde::{Deserialize, Serialize};

use crate::model::{Code, EvmTargetSpecifier, Identifier, VersionSpecifier};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInContext {
    pub name: Identifier,
    pub scopes: Vec<BuiltInScope>,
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

    /// The state mutability of this built-in, as the contract ABI defines it.
    /// Defaults to `pure`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutability: Option<BuiltInMutability>,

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
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub enum BuiltInMutability {
    /// The built-in reads the state or the environment.
    View,
    /// The built-in modifies the state.
    NonPayable,
    /// The built-in reads the value sent with the call.
    Payable,
}
