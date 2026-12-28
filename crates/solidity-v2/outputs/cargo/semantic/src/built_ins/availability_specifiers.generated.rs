// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

use slang_solidity_v2_common::evm_targets::{EvmTarget, EvmTargetSpecifier};
use slang_solidity_v2_common::versions::{LanguageVersion, LanguageVersionSpecifier};

use crate::built_ins::InternalBuiltIn;

/// The language version and EVM target ranges `built_in` is defined for, taken
/// from `enabled` / `evm_enabled` in the language definition. `None` on an axis
/// means the built-in is unrestricted along it.
#[allow(clippy::too_many_lines)]
pub(crate) fn built_in_specifiers(
    built_in: InternalBuiltIn,
) -> (Option<LanguageVersionSpecifier>, Option<EvmTargetSpecifier>) {
    match built_in {
        InternalBuiltIn::Blobhash => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::Erc7201 => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_35)),
            None,
        ),
        InternalBuiltIn::Now => (Some(LanguageVersionSpecifier::Never), None),
        InternalBuiltIn::Sha3 => (Some(LanguageVersionSpecifier::Never), None),
        InternalBuiltIn::Suicide => (Some(LanguageVersionSpecifier::Never), None),
        InternalBuiltIn::TypeGlobal => (Some(LanguageVersionSpecifier::Never), None),
        InternalBuiltIn::AbiEncodeCall => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_11)),
            None,
        ),
        InternalBuiltIn::BlockBasefee => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_7)),
            Some(EvmTargetSpecifier::from(EvmTarget::London)),
        ),
        InternalBuiltIn::BlockBlobbasefee => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::BlockChainid => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Istanbul)))
        }
        InternalBuiltIn::BlockPrevrandao => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_18)),
            None,
        ),
        InternalBuiltIn::BlockSlotnum => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_37)),
            Some(EvmTargetSpecifier::from(EvmTarget::Amsterdam)),
        ),
        InternalBuiltIn::AddressCodehash => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::AddressDelegatecall => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Homestead)))
        }
        InternalBuiltIn::AddressStaticcall => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Byzantium)))
        }
        InternalBuiltIn::ErrorSelector => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_4)),
            None,
        ),
        InternalBuiltIn::EventSelector => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_15)),
            None,
        ),
        InternalBuiltIn::Unwrap(_) => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_8)),
            None,
        ),
        InternalBuiltIn::Wrap(_) => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_8)),
            None,
        ),
        InternalBuiltIn::TypeEnumMin(_) => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_8)),
            None,
        ),
        InternalBuiltIn::TypeEnumMax(_) => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_8)),
            None,
        ),
        InternalBuiltIn::YulBasefee => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_7)),
            Some(EvmTargetSpecifier::from(EvmTarget::London)),
        ),
        InternalBuiltIn::YulBlobbasefee => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::YulBlobhash => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::YulChainid => (None, Some(EvmTargetSpecifier::from(EvmTarget::Istanbul))),
        InternalBuiltIn::YulClz => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_31)),
            Some(EvmTargetSpecifier::from(EvmTarget::Osaka)),
        ),
        InternalBuiltIn::YulCreate2 => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::YulDifficulty => (None, Some(EvmTargetSpecifier::till(EvmTarget::Paris))),
        InternalBuiltIn::YulExtcodehash => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::YulMcopy => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::YulPrevrandao => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_18)),
            Some(EvmTargetSpecifier::from(EvmTarget::Paris)),
        ),
        InternalBuiltIn::YulReturndatacopy => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Byzantium)))
        }
        InternalBuiltIn::YulReturndatasize => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Byzantium)))
        }
        InternalBuiltIn::YulSar => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::YulSelfbalance => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Istanbul)))
        }
        InternalBuiltIn::YulShl => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::YulShr => (
            None,
            Some(EvmTargetSpecifier::from(EvmTarget::Constantinople)),
        ),
        InternalBuiltIn::YulSlotnum => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_37)),
            Some(EvmTargetSpecifier::from(EvmTarget::Amsterdam)),
        ),
        InternalBuiltIn::YulStaticcall => {
            (None, Some(EvmTargetSpecifier::from(EvmTarget::Byzantium)))
        }
        InternalBuiltIn::YulTload => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::YulTstore => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_24)),
            Some(EvmTargetSpecifier::from(EvmTarget::Cancun)),
        ),
        InternalBuiltIn::YulAddressField => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_10)),
            None,
        ),
        InternalBuiltIn::YulSelector => (
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_10)),
            None,
        ),

        _ => (None, None),
    }
}

/// The language version and EVM target ranges `symbol` is listed as reserved for
/// in the Yul context, `None` for a name not on that list. `None`
/// on an axis means the name is reserved along all of it.
#[allow(clippy::match_same_arms, clippy::too_many_lines)]
pub(crate) fn reserved_yul_name_specifiers(
    symbol: &str,
) -> Option<(Option<LanguageVersionSpecifier>, Option<EvmTargetSpecifier>)> {
    match symbol {
        "pc" => Some((None, None)),
        "jump" => Some((None, None)),
        "jumpi" => Some((None, None)),
        "jumpdest" => Some((None, None)),
        "chainid" => Some((None, None)),
        "create2" => Some((None, None)),
        "extcodehash" => Some((None, None)),
        "returndatacopy" => Some((None, None)),
        "returndatasize" => Some((None, None)),
        "sar" => Some((None, None)),
        "selfbalance" => Some((None, None)),
        "shl" => Some((None, None)),
        "shr" => Some((None, None)),
        "staticcall" => Some((None, None)),
        "difficulty" => Some((None, None)),
        "datasize" => Some((None, None)),
        "dataoffset" => Some((None, None)),
        "datacopy" => Some((None, None)),
        "linkersymbol" => Some((None, None)),
        "setimmutable" => Some((None, None)),
        "loadimmutable" => Some((None, None)),
        "push0" => Some((
            Some(LanguageVersionSpecifier::from(LanguageVersion::V0_8_20)),
            None,
        )),
        "push1" => Some((None, None)),
        "push2" => Some((None, None)),
        "push3" => Some((None, None)),
        "push4" => Some((None, None)),
        "push5" => Some((None, None)),
        "push6" => Some((None, None)),
        "push7" => Some((None, None)),
        "push8" => Some((None, None)),
        "push9" => Some((None, None)),
        "push10" => Some((None, None)),
        "push11" => Some((None, None)),
        "push12" => Some((None, None)),
        "push13" => Some((None, None)),
        "push14" => Some((None, None)),
        "push15" => Some((None, None)),
        "push16" => Some((None, None)),
        "push17" => Some((None, None)),
        "push18" => Some((None, None)),
        "push19" => Some((None, None)),
        "push20" => Some((None, None)),
        "push21" => Some((None, None)),
        "push22" => Some((None, None)),
        "push23" => Some((None, None)),
        "push24" => Some((None, None)),
        "push25" => Some((None, None)),
        "push26" => Some((None, None)),
        "push27" => Some((None, None)),
        "push28" => Some((None, None)),
        "push29" => Some((None, None)),
        "push30" => Some((None, None)),
        "push31" => Some((None, None)),
        "push32" => Some((None, None)),
        "dup1" => Some((None, None)),
        "dup2" => Some((None, None)),
        "dup3" => Some((None, None)),
        "dup4" => Some((None, None)),
        "dup5" => Some((None, None)),
        "dup6" => Some((None, None)),
        "dup7" => Some((None, None)),
        "dup8" => Some((None, None)),
        "dup9" => Some((None, None)),
        "dup10" => Some((None, None)),
        "dup11" => Some((None, None)),
        "dup12" => Some((None, None)),
        "dup13" => Some((None, None)),
        "dup14" => Some((None, None)),
        "dup15" => Some((None, None)),
        "dup16" => Some((None, None)),
        "swap1" => Some((None, None)),
        "swap2" => Some((None, None)),
        "swap3" => Some((None, None)),
        "swap4" => Some((None, None)),
        "swap5" => Some((None, None)),
        "swap6" => Some((None, None)),
        "swap7" => Some((None, None)),
        "swap8" => Some((None, None)),
        "swap9" => Some((None, None)),
        "swap10" => Some((None, None)),
        "swap11" => Some((None, None)),
        "swap12" => Some((None, None)),
        "swap13" => Some((None, None)),
        "swap14" => Some((None, None)),
        "swap15" => Some((None, None)),
        "swap16" => Some((None, None)),
        _ => None,
    }
}
