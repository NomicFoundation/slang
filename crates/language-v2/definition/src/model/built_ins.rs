use std::rc::Rc;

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
#[serde(tag = "type")]
pub enum BuiltInDefinition {
    BuiltInFunction { item: Rc<BuiltInFunction> },
    BuiltInSymbol { item: Rc<BuiltInSymbol> },
}

/// A built-in that is called.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInFunction {
    pub name: Identifier,

    /// The symbol that names the built-in in source, unique within its scope.
    pub symbol: String,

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

    pub arity: BuiltInArity,
}

/// A built-in that is not called: a value, or a namespace that holds other
/// built-ins.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct BuiltInSymbol {
    pub name: Identifier,

    /// The symbol that names the built-in in source, unique within its scope.
    pub symbol: String,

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

/// How many arguments a built-in function takes, and how many values it
/// returns.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
#[serde(tag = "type")]
pub enum BuiltInArity {
    /// The same numbers in every call.
    Fixed { parameters: u8, returns: u8 },
    /// A number of arguments, or of returned values, that each call chooses.
    Variadic,
    /// One of several signatures, which the arguments of each call select.
    Overloaded,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[derive_spanned_type(Clone, Debug, ParseInputTokens, WriteOutputTokens)]
pub struct ReservedName {
    pub symbol: String,

    /// The version range the name is reserved in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<VersionSpecifier>,

    /// The EVM target range the name is reserved in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evm_enabled: Option<EvmTargetSpecifier>,
}
