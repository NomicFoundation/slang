use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_common::versions::{LanguageVersion, LanguageVersionSpecifier};

use crate::built_ins::InternalBuiltIn;
use crate::built_ins::availability_specifiers::{
    built_in_specifiers, reserved_yul_name_specifiers,
};

/// Whether `built_in` exists as a usable built-in for the given language version
/// and EVM target.
///
/// Both axes have to allow it, since they gate independent things: a built-in the
/// compiler doesn't know about yet is just as unusable as one whose opcode the
/// target lacks. `clz`, for example, needs both 0.8.31 (when Solidity learned it)
/// and Osaka (when the opcode appears).
pub(crate) fn is_built_in_available(
    built_in: InternalBuiltIn,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
) -> bool {
    let (versions, targets) = built_in_specifiers(built_in);

    versions.is_none_or(|versions| versions.contains(language_version))
        && targets.is_none_or(|targets| targets.contains(evm_target))
}

/// Whether a declaration named after `built_in` shadows it, for the given
/// language version and EVM target.
///
/// That's every available built-in, plus the deprecated ones (e.g. `now`).
pub(crate) fn is_built_in_shadowable(
    built_in: InternalBuiltIn,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
) -> bool {
    let (versions, targets) = built_in_specifiers(built_in);

    versions.is_none_or(|versions| match versions {
        LanguageVersionSpecifier::From { from } => from <= language_version,
        LanguageVersionSpecifier::Till { .. } => true,
        LanguageVersionSpecifier::Range { from, .. } => from <= language_version,
        LanguageVersionSpecifier::Never => true,
    }) && targets.is_none_or(|targets| targets.contains(evm_target))
}

/// Whether `symbol` is listed as a reserved Yul identifier for the given
/// language version and EVM target.
pub(crate) fn is_reserved_yul_identifier(
    symbol: &str,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
) -> bool {
    reserved_yul_name_specifiers(symbol).is_some_and(|(versions, targets)| {
        versions.is_none_or(|versions| versions.contains(language_version))
            && targets.is_none_or(|targets| targets.contains(evm_target))
    })
}
