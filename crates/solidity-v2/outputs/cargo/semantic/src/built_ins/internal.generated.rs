// This file is generated automatically by infrastructure scripts. Please don't edit by hand.

use slang_solidity_v2_common::built_ins::BuiltIn;
use slang_solidity_v2_common::nodes::NodeId;

use crate::built_ins::BuiltInArity;
use crate::types::TypeId;

/// This is the internal representation of a built-in resolution and typing.
/// It's richer than the public enum defined in the `common` crate because it
/// contains additional information about the specific built-in use. Eg.
/// `.push()` or `AraryPush` needs to carry the type of the original array to
/// correctly resolve the type in a function call context.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InternalBuiltIn {
    Abi,
    Addmod,
    Assert,
    Blobhash,
    Block,
    Blockhash,
    Ecrecover,
    Erc7201,
    Gasleft,
    Keccak256,
    Msg,
    Mulmod,
    Now,
    Require,
    Revert,
    Ripemd160,
    Selfdestruct,
    Sha256,
    Sha3,
    Suicide,
    Tx,
    TypeGlobal,

    AbiDecode,
    AbiEncode,
    AbiEncodeCall,
    AbiEncodePacked,
    AbiEncodeWithSelector,
    AbiEncodeWithSignature,

    BlockBasefee,
    BlockBlobbasefee,
    BlockChainid,
    BlockCoinbase,
    BlockDifficulty,
    BlockGaslimit,
    BlockNumber,
    BlockPrevrandao,
    BlockSlotnum,
    BlockTimestamp,

    MsgData,
    MsgSender,
    MsgSig,
    MsgValue,

    TxGasPrice,
    TxOrigin,

    AddressBalance,
    AddressCall,
    AddressCode,
    AddressCodehash,
    AddressDelegatecall,
    AddressSend,
    AddressStaticcall,
    AddressTransfer,

    ArrayPop,
    ArrayPush(TypeId),
    Length,

    ByteArrayLength,

    BytesConcat,

    StringConcat,

    FunctionAddress,
    FunctionSelector,

    ErrorSelector,

    EventSelector,

    Unwrap(NodeId),
    Wrap(NodeId),

    TypeName,
    TypeCreationCode,
    TypeRuntimeCode,
    TypeInterfaceId,

    TypeEnumMin(TypeId),
    TypeEnumMax(TypeId),

    TypeMin(TypeId),
    TypeMax(TypeId),

    CallOptionGas,
    CallOptionSalt,
    CallOptionValue,

    ModifierUnderscore,
    Type(TypeId),

    YulAdd,
    YulAddmod,
    YulAddress,
    YulAnd,
    YulBalance,
    YulBasefee,
    YulBlobbasefee,
    YulBlobhash,
    YulBlockhash,
    YulByte,
    YulCall,
    YulCallcode,
    YulCalldatacopy,
    YulCalldataload,
    YulCalldatasize,
    YulCaller,
    YulCallvalue,
    YulChainid,
    YulClz,
    YulCodecopy,
    YulCodesize,
    YulCoinbase,
    YulCreate,
    YulCreate2,
    YulDelegatecall,
    YulDifficulty,
    YulDiv,
    YulEq,
    YulExp,
    YulExtcodecopy,
    YulExtcodehash,
    YulExtcodesize,
    YulGas,
    YulGaslimit,
    YulGasprice,
    YulGt,
    YulInvalid,
    YulIszero,
    YulKeccak256,
    YulLog0,
    YulLog1,
    YulLog2,
    YulLog3,
    YulLog4,
    YulLt,
    YulMcopy,
    YulMload,
    YulMod,
    YulMsize,
    YulMstore,
    YulMstore8,
    YulMul,
    YulMulmod,
    YulNot,
    YulNumber,
    YulOr,
    YulOrigin,
    YulPop,
    YulPrevrandao,
    YulReturn,
    YulReturndatacopy,
    YulReturndatasize,
    YulRevert,
    YulSar,
    YulSdiv,
    YulSelfbalance,
    YulSelfdestruct,
    YulSgt,
    YulShl,
    YulShr,
    YulSignextend,
    YulSload,
    YulSlt,
    YulSlotnum,
    YulSmod,
    YulSstore,
    YulStaticcall,
    YulStop,
    YulSub,
    YulTimestamp,
    YulTload,
    YulTstore,
    YulXor,

    YulAddressField,
    YulLengthField,
    YulOffset,
    YulSelector,
    YulSlot,
}

impl InternalBuiltIn {
    /// Converts this internal built-in representation to the public enum type
    /// defined in the `common` crate.
    #[allow(clippy::too_many_lines)]
    pub fn to_public(&self) -> BuiltIn {
        match self {
            Self::Abi => BuiltIn::Abi,
            Self::Addmod => BuiltIn::Addmod,
            Self::Assert => BuiltIn::Assert,
            Self::Blobhash => BuiltIn::Blobhash,
            Self::Block => BuiltIn::Block,
            Self::Blockhash => BuiltIn::Blockhash,
            Self::Ecrecover => BuiltIn::Ecrecover,
            Self::Erc7201 => BuiltIn::Erc7201,
            Self::Gasleft => BuiltIn::Gasleft,
            Self::Keccak256 => BuiltIn::Keccak256,
            Self::Msg => BuiltIn::Msg,
            Self::Mulmod => BuiltIn::Mulmod,
            Self::Now => BuiltIn::Now,
            Self::Require => BuiltIn::Require,
            Self::Revert => BuiltIn::Revert,
            Self::Ripemd160 => BuiltIn::Ripemd160,
            Self::Selfdestruct => BuiltIn::Selfdestruct,
            Self::Sha256 => BuiltIn::Sha256,
            Self::Sha3 => BuiltIn::Sha3,
            Self::Suicide => BuiltIn::Suicide,
            Self::Tx => BuiltIn::Tx,
            Self::TypeGlobal => BuiltIn::TypeGlobal,

            Self::AbiDecode => BuiltIn::AbiDecode,
            Self::AbiEncode => BuiltIn::AbiEncode,
            Self::AbiEncodeCall => BuiltIn::AbiEncodeCall,
            Self::AbiEncodePacked => BuiltIn::AbiEncodePacked,
            Self::AbiEncodeWithSelector => BuiltIn::AbiEncodeWithSelector,
            Self::AbiEncodeWithSignature => BuiltIn::AbiEncodeWithSignature,

            Self::BlockBasefee => BuiltIn::BlockBasefee,
            Self::BlockBlobbasefee => BuiltIn::BlockBlobbasefee,
            Self::BlockChainid => BuiltIn::BlockChainid,
            Self::BlockCoinbase => BuiltIn::BlockCoinbase,
            Self::BlockDifficulty => BuiltIn::BlockDifficulty,
            Self::BlockGaslimit => BuiltIn::BlockGaslimit,
            Self::BlockNumber => BuiltIn::BlockNumber,
            Self::BlockPrevrandao => BuiltIn::BlockPrevrandao,
            Self::BlockSlotnum => BuiltIn::BlockSlotnum,
            Self::BlockTimestamp => BuiltIn::BlockTimestamp,

            Self::MsgData => BuiltIn::MsgData,
            Self::MsgSender => BuiltIn::MsgSender,
            Self::MsgSig => BuiltIn::MsgSig,
            Self::MsgValue => BuiltIn::MsgValue,

            Self::TxGasPrice => BuiltIn::TxGasPrice,
            Self::TxOrigin => BuiltIn::TxOrigin,

            Self::AddressBalance => BuiltIn::AddressBalance,
            Self::AddressCall => BuiltIn::AddressCall,
            Self::AddressCode => BuiltIn::AddressCode,
            Self::AddressCodehash => BuiltIn::AddressCodehash,
            Self::AddressDelegatecall => BuiltIn::AddressDelegatecall,
            Self::AddressSend => BuiltIn::AddressSend,
            Self::AddressStaticcall => BuiltIn::AddressStaticcall,
            Self::AddressTransfer => BuiltIn::AddressTransfer,

            Self::ArrayPop => BuiltIn::ArrayPop,
            Self::ArrayPush(_) => BuiltIn::ArrayPush,
            Self::Length => BuiltIn::Length,

            Self::ByteArrayLength => BuiltIn::ByteArrayLength,

            Self::BytesConcat => BuiltIn::BytesConcat,

            Self::StringConcat => BuiltIn::StringConcat,

            Self::FunctionAddress => BuiltIn::FunctionAddress,
            Self::FunctionSelector => BuiltIn::FunctionSelector,

            Self::ErrorSelector => BuiltIn::ErrorSelector,

            Self::EventSelector => BuiltIn::EventSelector,

            Self::Unwrap(_) => BuiltIn::Unwrap,
            Self::Wrap(_) => BuiltIn::Wrap,

            Self::TypeName => BuiltIn::TypeName,
            Self::TypeCreationCode => BuiltIn::TypeCreationCode,
            Self::TypeRuntimeCode => BuiltIn::TypeRuntimeCode,
            Self::TypeInterfaceId => BuiltIn::TypeInterfaceId,

            Self::TypeEnumMin(_) => BuiltIn::TypeEnumMin,
            Self::TypeEnumMax(_) => BuiltIn::TypeEnumMax,

            Self::TypeMin(_) => BuiltIn::TypeMin,
            Self::TypeMax(_) => BuiltIn::TypeMax,

            Self::CallOptionGas => BuiltIn::CallOptionGas,
            Self::CallOptionSalt => BuiltIn::CallOptionSalt,
            Self::CallOptionValue => BuiltIn::CallOptionValue,

            Self::ModifierUnderscore => BuiltIn::ModifierUnderscore,
            Self::Type(_) => BuiltIn::Type,

            Self::YulAdd => BuiltIn::YulAdd,
            Self::YulAddmod => BuiltIn::YulAddmod,
            Self::YulAddress => BuiltIn::YulAddress,
            Self::YulAnd => BuiltIn::YulAnd,
            Self::YulBalance => BuiltIn::YulBalance,
            Self::YulBasefee => BuiltIn::YulBasefee,
            Self::YulBlobbasefee => BuiltIn::YulBlobbasefee,
            Self::YulBlobhash => BuiltIn::YulBlobhash,
            Self::YulBlockhash => BuiltIn::YulBlockhash,
            Self::YulByte => BuiltIn::YulByte,
            Self::YulCall => BuiltIn::YulCall,
            Self::YulCallcode => BuiltIn::YulCallcode,
            Self::YulCalldatacopy => BuiltIn::YulCalldatacopy,
            Self::YulCalldataload => BuiltIn::YulCalldataload,
            Self::YulCalldatasize => BuiltIn::YulCalldatasize,
            Self::YulCaller => BuiltIn::YulCaller,
            Self::YulCallvalue => BuiltIn::YulCallvalue,
            Self::YulChainid => BuiltIn::YulChainid,
            Self::YulClz => BuiltIn::YulClz,
            Self::YulCodecopy => BuiltIn::YulCodecopy,
            Self::YulCodesize => BuiltIn::YulCodesize,
            Self::YulCoinbase => BuiltIn::YulCoinbase,
            Self::YulCreate => BuiltIn::YulCreate,
            Self::YulCreate2 => BuiltIn::YulCreate2,
            Self::YulDelegatecall => BuiltIn::YulDelegatecall,
            Self::YulDifficulty => BuiltIn::YulDifficulty,
            Self::YulDiv => BuiltIn::YulDiv,
            Self::YulEq => BuiltIn::YulEq,
            Self::YulExp => BuiltIn::YulExp,
            Self::YulExtcodecopy => BuiltIn::YulExtcodecopy,
            Self::YulExtcodehash => BuiltIn::YulExtcodehash,
            Self::YulExtcodesize => BuiltIn::YulExtcodesize,
            Self::YulGas => BuiltIn::YulGas,
            Self::YulGaslimit => BuiltIn::YulGaslimit,
            Self::YulGasprice => BuiltIn::YulGasprice,
            Self::YulGt => BuiltIn::YulGt,
            Self::YulInvalid => BuiltIn::YulInvalid,
            Self::YulIszero => BuiltIn::YulIszero,
            Self::YulKeccak256 => BuiltIn::YulKeccak256,
            Self::YulLog0 => BuiltIn::YulLog0,
            Self::YulLog1 => BuiltIn::YulLog1,
            Self::YulLog2 => BuiltIn::YulLog2,
            Self::YulLog3 => BuiltIn::YulLog3,
            Self::YulLog4 => BuiltIn::YulLog4,
            Self::YulLt => BuiltIn::YulLt,
            Self::YulMcopy => BuiltIn::YulMcopy,
            Self::YulMload => BuiltIn::YulMload,
            Self::YulMod => BuiltIn::YulMod,
            Self::YulMsize => BuiltIn::YulMsize,
            Self::YulMstore => BuiltIn::YulMstore,
            Self::YulMstore8 => BuiltIn::YulMstore8,
            Self::YulMul => BuiltIn::YulMul,
            Self::YulMulmod => BuiltIn::YulMulmod,
            Self::YulNot => BuiltIn::YulNot,
            Self::YulNumber => BuiltIn::YulNumber,
            Self::YulOr => BuiltIn::YulOr,
            Self::YulOrigin => BuiltIn::YulOrigin,
            Self::YulPop => BuiltIn::YulPop,
            Self::YulPrevrandao => BuiltIn::YulPrevrandao,
            Self::YulReturn => BuiltIn::YulReturn,
            Self::YulReturndatacopy => BuiltIn::YulReturndatacopy,
            Self::YulReturndatasize => BuiltIn::YulReturndatasize,
            Self::YulRevert => BuiltIn::YulRevert,
            Self::YulSar => BuiltIn::YulSar,
            Self::YulSdiv => BuiltIn::YulSdiv,
            Self::YulSelfbalance => BuiltIn::YulSelfbalance,
            Self::YulSelfdestruct => BuiltIn::YulSelfdestruct,
            Self::YulSgt => BuiltIn::YulSgt,
            Self::YulShl => BuiltIn::YulShl,
            Self::YulShr => BuiltIn::YulShr,
            Self::YulSignextend => BuiltIn::YulSignextend,
            Self::YulSload => BuiltIn::YulSload,
            Self::YulSlt => BuiltIn::YulSlt,
            Self::YulSlotnum => BuiltIn::YulSlotnum,
            Self::YulSmod => BuiltIn::YulSmod,
            Self::YulSstore => BuiltIn::YulSstore,
            Self::YulStaticcall => BuiltIn::YulStaticcall,
            Self::YulStop => BuiltIn::YulStop,
            Self::YulSub => BuiltIn::YulSub,
            Self::YulTimestamp => BuiltIn::YulTimestamp,
            Self::YulTload => BuiltIn::YulTload,
            Self::YulTstore => BuiltIn::YulTstore,
            Self::YulXor => BuiltIn::YulXor,

            Self::YulAddressField => BuiltIn::YulAddressField,
            Self::YulLengthField => BuiltIn::YulLengthField,
            Self::YulOffset => BuiltIn::YulOffset,
            Self::YulSelector => BuiltIn::YulSelector,
            Self::YulSlot => BuiltIn::YulSlot,
        }
    }

    /// The arity of this built-in, `None` if it is not a function.
    #[allow(clippy::too_many_lines)]
    pub fn arity(&self) -> Option<BuiltInArity> {
        match self {
            Self::Addmod => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 1,
            }),
            Self::Assert => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),
            Self::Blobhash => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Blockhash => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Ecrecover => Some(BuiltInArity::Fixed {
                parameters: 4,
                returns: 1,
            }),
            Self::Erc7201 => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Gasleft => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::Keccak256 => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Mulmod => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 1,
            }),
            Self::Require => Some(BuiltInArity::Overloaded),
            Self::Revert => Some(BuiltInArity::Overloaded),
            Self::Ripemd160 => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Selfdestruct => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),
            Self::Sha256 => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Sha3 => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Suicide => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),

            Self::AbiDecode => Some(BuiltInArity::Variadic),
            Self::AbiEncode => Some(BuiltInArity::Variadic),
            Self::AbiEncodeCall => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::AbiEncodePacked => Some(BuiltInArity::Variadic),
            Self::AbiEncodeWithSelector => Some(BuiltInArity::Variadic),
            Self::AbiEncodeWithSignature => Some(BuiltInArity::Variadic),

            Self::AddressCall => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 2,
            }),
            Self::AddressDelegatecall => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 2,
            }),
            Self::AddressSend => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::AddressStaticcall => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 2,
            }),
            Self::AddressTransfer => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),

            Self::ArrayPop => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 0,
            }),
            Self::ArrayPush(_) => Some(BuiltInArity::Overloaded),

            Self::BytesConcat => Some(BuiltInArity::Variadic),

            Self::StringConcat => Some(BuiltInArity::Variadic),

            Self::Unwrap(_) => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::Wrap(_) => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),

            Self::YulAdd => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulAddmod => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 1,
            }),
            Self::YulAddress => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulAnd => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulBalance => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulBasefee => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulBlobbasefee => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulBlobhash => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulBlockhash => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulByte => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulCall => Some(BuiltInArity::Fixed {
                parameters: 7,
                returns: 1,
            }),
            Self::YulCallcode => Some(BuiltInArity::Fixed {
                parameters: 7,
                returns: 1,
            }),
            Self::YulCalldatacopy => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 0,
            }),
            Self::YulCalldataload => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulCalldatasize => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulCaller => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulCallvalue => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulChainid => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulClz => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulCodecopy => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 0,
            }),
            Self::YulCodesize => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulCoinbase => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulCreate => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 1,
            }),
            Self::YulCreate2 => Some(BuiltInArity::Fixed {
                parameters: 4,
                returns: 1,
            }),
            Self::YulDelegatecall => Some(BuiltInArity::Fixed {
                parameters: 6,
                returns: 1,
            }),
            Self::YulDifficulty => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulDiv => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulEq => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulExp => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulExtcodecopy => Some(BuiltInArity::Fixed {
                parameters: 4,
                returns: 0,
            }),
            Self::YulExtcodehash => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulExtcodesize => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulGas => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulGaslimit => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulGasprice => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulGt => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulInvalid => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 0,
            }),
            Self::YulIszero => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulKeccak256 => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulLog0 => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulLog1 => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 0,
            }),
            Self::YulLog2 => Some(BuiltInArity::Fixed {
                parameters: 4,
                returns: 0,
            }),
            Self::YulLog3 => Some(BuiltInArity::Fixed {
                parameters: 5,
                returns: 0,
            }),
            Self::YulLog4 => Some(BuiltInArity::Fixed {
                parameters: 6,
                returns: 0,
            }),
            Self::YulLt => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulMcopy => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 0,
            }),
            Self::YulMload => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulMod => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulMsize => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulMstore => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulMstore8 => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulMul => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulMulmod => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 1,
            }),
            Self::YulNot => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulNumber => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulOr => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulOrigin => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulPop => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),
            Self::YulPrevrandao => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulReturn => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulReturndatacopy => Some(BuiltInArity::Fixed {
                parameters: 3,
                returns: 0,
            }),
            Self::YulReturndatasize => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulRevert => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulSar => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSdiv => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSelfbalance => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulSelfdestruct => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 0,
            }),
            Self::YulSgt => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulShl => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulShr => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSignextend => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSload => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulSlt => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSlotnum => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulSmod => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulSstore => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulStaticcall => Some(BuiltInArity::Fixed {
                parameters: 6,
                returns: 1,
            }),
            Self::YulStop => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 0,
            }),
            Self::YulSub => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),
            Self::YulTimestamp => Some(BuiltInArity::Fixed {
                parameters: 0,
                returns: 1,
            }),
            Self::YulTload => Some(BuiltInArity::Fixed {
                parameters: 1,
                returns: 1,
            }),
            Self::YulTstore => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 0,
            }),
            Self::YulXor => Some(BuiltInArity::Fixed {
                parameters: 2,
                returns: 1,
            }),

            _ => None,
        }
    }

    /// Every Solidity built-in. One with an internal parameter carries the
    /// argument of that type.
    #[cfg(test)]
    #[allow(clippy::too_many_lines)]
    pub(crate) fn all_in_solidity_context(type_id: TypeId, node_id: NodeId) -> Vec<Self> {
        vec![
            Self::Abi,
            Self::Addmod,
            Self::Assert,
            Self::Blobhash,
            Self::Block,
            Self::Blockhash,
            Self::Ecrecover,
            Self::Erc7201,
            Self::Gasleft,
            Self::Keccak256,
            Self::Msg,
            Self::Mulmod,
            Self::Now,
            Self::Require,
            Self::Revert,
            Self::Ripemd160,
            Self::Selfdestruct,
            Self::Sha256,
            Self::Sha3,
            Self::Suicide,
            Self::Tx,
            Self::TypeGlobal,
            Self::AbiDecode,
            Self::AbiEncode,
            Self::AbiEncodeCall,
            Self::AbiEncodePacked,
            Self::AbiEncodeWithSelector,
            Self::AbiEncodeWithSignature,
            Self::BlockBasefee,
            Self::BlockBlobbasefee,
            Self::BlockChainid,
            Self::BlockCoinbase,
            Self::BlockDifficulty,
            Self::BlockGaslimit,
            Self::BlockNumber,
            Self::BlockPrevrandao,
            Self::BlockSlotnum,
            Self::BlockTimestamp,
            Self::MsgData,
            Self::MsgSender,
            Self::MsgSig,
            Self::MsgValue,
            Self::TxGasPrice,
            Self::TxOrigin,
            Self::AddressBalance,
            Self::AddressCall,
            Self::AddressCode,
            Self::AddressCodehash,
            Self::AddressDelegatecall,
            Self::AddressSend,
            Self::AddressStaticcall,
            Self::AddressTransfer,
            Self::ArrayPop,
            Self::ArrayPush(type_id),
            Self::Length,
            Self::ByteArrayLength,
            Self::BytesConcat,
            Self::StringConcat,
            Self::FunctionAddress,
            Self::FunctionSelector,
            Self::ErrorSelector,
            Self::EventSelector,
            Self::Unwrap(node_id),
            Self::Wrap(node_id),
            Self::TypeName,
            Self::TypeCreationCode,
            Self::TypeRuntimeCode,
            Self::TypeInterfaceId,
            Self::TypeEnumMin(type_id),
            Self::TypeEnumMax(type_id),
            Self::TypeMin(type_id),
            Self::TypeMax(type_id),
            Self::CallOptionGas,
            Self::CallOptionSalt,
            Self::CallOptionValue,
            Self::ModifierUnderscore,
            Self::Type(type_id),
        ]
    }

    /// Every Yul built-in.
    #[cfg(test)]
    #[allow(clippy::too_many_lines)]
    pub(crate) fn all_in_yul_context() -> Vec<Self> {
        vec![
            Self::YulAdd,
            Self::YulAddmod,
            Self::YulAddress,
            Self::YulAnd,
            Self::YulBalance,
            Self::YulBasefee,
            Self::YulBlobbasefee,
            Self::YulBlobhash,
            Self::YulBlockhash,
            Self::YulByte,
            Self::YulCall,
            Self::YulCallcode,
            Self::YulCalldatacopy,
            Self::YulCalldataload,
            Self::YulCalldatasize,
            Self::YulCaller,
            Self::YulCallvalue,
            Self::YulChainid,
            Self::YulClz,
            Self::YulCodecopy,
            Self::YulCodesize,
            Self::YulCoinbase,
            Self::YulCreate,
            Self::YulCreate2,
            Self::YulDelegatecall,
            Self::YulDifficulty,
            Self::YulDiv,
            Self::YulEq,
            Self::YulExp,
            Self::YulExtcodecopy,
            Self::YulExtcodehash,
            Self::YulExtcodesize,
            Self::YulGas,
            Self::YulGaslimit,
            Self::YulGasprice,
            Self::YulGt,
            Self::YulInvalid,
            Self::YulIszero,
            Self::YulKeccak256,
            Self::YulLog0,
            Self::YulLog1,
            Self::YulLog2,
            Self::YulLog3,
            Self::YulLog4,
            Self::YulLt,
            Self::YulMcopy,
            Self::YulMload,
            Self::YulMod,
            Self::YulMsize,
            Self::YulMstore,
            Self::YulMstore8,
            Self::YulMul,
            Self::YulMulmod,
            Self::YulNot,
            Self::YulNumber,
            Self::YulOr,
            Self::YulOrigin,
            Self::YulPop,
            Self::YulPrevrandao,
            Self::YulReturn,
            Self::YulReturndatacopy,
            Self::YulReturndatasize,
            Self::YulRevert,
            Self::YulSar,
            Self::YulSdiv,
            Self::YulSelfbalance,
            Self::YulSelfdestruct,
            Self::YulSgt,
            Self::YulShl,
            Self::YulShr,
            Self::YulSignextend,
            Self::YulSload,
            Self::YulSlt,
            Self::YulSlotnum,
            Self::YulSmod,
            Self::YulSstore,
            Self::YulStaticcall,
            Self::YulStop,
            Self::YulSub,
            Self::YulTimestamp,
            Self::YulTload,
            Self::YulTstore,
            Self::YulXor,
            Self::YulAddressField,
            Self::YulLengthField,
            Self::YulOffset,
            Self::YulSelector,
            Self::YulSlot,
        ]
    }

    /// Looks up `symbol` in the `Global` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_global_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "abi" => Some(Self::Abi),
            "addmod" => Some(Self::Addmod),
            "assert" => Some(Self::Assert),
            "blobhash" => Some(Self::Blobhash),
            "block" => Some(Self::Block),
            "blockhash" => Some(Self::Blockhash),
            "ecrecover" => Some(Self::Ecrecover),
            "erc7201" => Some(Self::Erc7201),
            "gasleft" => Some(Self::Gasleft),
            "keccak256" => Some(Self::Keccak256),
            "msg" => Some(Self::Msg),
            "mulmod" => Some(Self::Mulmod),
            "now" => Some(Self::Now),
            "require" => Some(Self::Require),
            "revert" => Some(Self::Revert),
            "ripemd160" => Some(Self::Ripemd160),
            "selfdestruct" => Some(Self::Selfdestruct),
            "sha256" => Some(Self::Sha256),
            "sha3" => Some(Self::Sha3),
            "suicide" => Some(Self::Suicide),
            "tx" => Some(Self::Tx),
            "type" => Some(Self::TypeGlobal),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Abi` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_abi_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "decode" => Some(Self::AbiDecode),
            "encode" => Some(Self::AbiEncode),
            "encodeCall" => Some(Self::AbiEncodeCall),
            "encodePacked" => Some(Self::AbiEncodePacked),
            "encodeWithSelector" => Some(Self::AbiEncodeWithSelector),
            "encodeWithSignature" => Some(Self::AbiEncodeWithSignature),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Block` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_block_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "basefee" => Some(Self::BlockBasefee),
            "blobbasefee" => Some(Self::BlockBlobbasefee),
            "chainid" => Some(Self::BlockChainid),
            "coinbase" => Some(Self::BlockCoinbase),
            "difficulty" => Some(Self::BlockDifficulty),
            "gaslimit" => Some(Self::BlockGaslimit),
            "number" => Some(Self::BlockNumber),
            "prevrandao" => Some(Self::BlockPrevrandao),
            "slotnum" => Some(Self::BlockSlotnum),
            "timestamp" => Some(Self::BlockTimestamp),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Msg` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_msg_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "data" => Some(Self::MsgData),
            "sender" => Some(Self::MsgSender),
            "sig" => Some(Self::MsgSig),
            "value" => Some(Self::MsgValue),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Tx` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_tx_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "gasprice" => Some(Self::TxGasPrice),
            "origin" => Some(Self::TxOrigin),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Address` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_address_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "balance" => Some(Self::AddressBalance),
            "call" => Some(Self::AddressCall),
            "code" => Some(Self::AddressCode),
            "codehash" => Some(Self::AddressCodehash),
            "delegatecall" => Some(Self::AddressDelegatecall),
            "send" => Some(Self::AddressSend),
            "staticcall" => Some(Self::AddressStaticcall),
            "transfer" => Some(Self::AddressTransfer),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Array` scope of the Solidity built-ins.
    /// The built-in found carries `parameter`, if it has an internal parameter.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_array_scope(symbol: &str, parameter: TypeId) -> Option<Self> {
        match symbol {
            "pop" => Some(Self::ArrayPop),
            "push" => Some(Self::ArrayPush(parameter)),
            "length" => Some(Self::Length),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `ByteArray` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_byte_array_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "length" => Some(Self::ByteArrayLength),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `BytesType` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_bytes_type_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "concat" => Some(Self::BytesConcat),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `StringType` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_string_type_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "concat" => Some(Self::StringConcat),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Function` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_function_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "address" => Some(Self::FunctionAddress),
            "selector" => Some(Self::FunctionSelector),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Error` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_error_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "selector" => Some(Self::ErrorSelector),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Event` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_event_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "selector" => Some(Self::EventSelector),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `UserDefinedValueType` scope of the Solidity built-ins.
    /// The built-in found carries `parameter`, if it has an internal parameter.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_user_defined_value_type_scope(
        symbol: &str,
        parameter: NodeId,
    ) -> Option<Self> {
        match symbol {
            "unwrap" => Some(Self::Unwrap(parameter)),
            "wrap" => Some(Self::Wrap(parameter)),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `TypeContract` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_type_contract_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "name" => Some(Self::TypeName),
            "creationCode" => Some(Self::TypeCreationCode),
            "runtimeCode" => Some(Self::TypeRuntimeCode),
            "interfaceId" => Some(Self::TypeInterfaceId),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `TypeEnum` scope of the Solidity built-ins.
    /// The built-in found carries `parameter`, if it has an internal parameter.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_type_enum_scope(symbol: &str, parameter: TypeId) -> Option<Self> {
        match symbol {
            "min" => Some(Self::TypeEnumMin(parameter)),
            "max" => Some(Self::TypeEnumMax(parameter)),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `TypeInteger` scope of the Solidity built-ins.
    /// The built-in found carries `parameter`, if it has an internal parameter.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_type_integer_scope(symbol: &str, parameter: TypeId) -> Option<Self> {
        match symbol {
            "min" => Some(Self::TypeMin(parameter)),
            "max" => Some(Self::TypeMax(parameter)),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `CallOption` scope of the Solidity built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_call_option_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "gas" => Some(Self::CallOptionGas),
            "salt" => Some(Self::CallOptionSalt),
            "value" => Some(Self::CallOptionValue),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Contextual` scope of the Solidity built-ins.
    /// The built-in found carries `parameter`, if it has an internal parameter.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_solidity_contextual_scope(symbol: &str, parameter: TypeId) -> Option<Self> {
        match symbol {
            "_" => Some(Self::ModifierUnderscore),
            "type" => Some(Self::Type(parameter)),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Global` scope of the Yul built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_yul_global_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "add" => Some(Self::YulAdd),
            "addmod" => Some(Self::YulAddmod),
            "address" => Some(Self::YulAddress),
            "and" => Some(Self::YulAnd),
            "balance" => Some(Self::YulBalance),
            "basefee" => Some(Self::YulBasefee),
            "blobbasefee" => Some(Self::YulBlobbasefee),
            "blobhash" => Some(Self::YulBlobhash),
            "blockhash" => Some(Self::YulBlockhash),
            "byte" => Some(Self::YulByte),
            "call" => Some(Self::YulCall),
            "callcode" => Some(Self::YulCallcode),
            "calldatacopy" => Some(Self::YulCalldatacopy),
            "calldataload" => Some(Self::YulCalldataload),
            "calldatasize" => Some(Self::YulCalldatasize),
            "caller" => Some(Self::YulCaller),
            "callvalue" => Some(Self::YulCallvalue),
            "chainid" => Some(Self::YulChainid),
            "clz" => Some(Self::YulClz),
            "codecopy" => Some(Self::YulCodecopy),
            "codesize" => Some(Self::YulCodesize),
            "coinbase" => Some(Self::YulCoinbase),
            "create" => Some(Self::YulCreate),
            "create2" => Some(Self::YulCreate2),
            "delegatecall" => Some(Self::YulDelegatecall),
            "difficulty" => Some(Self::YulDifficulty),
            "div" => Some(Self::YulDiv),
            "eq" => Some(Self::YulEq),
            "exp" => Some(Self::YulExp),
            "extcodecopy" => Some(Self::YulExtcodecopy),
            "extcodehash" => Some(Self::YulExtcodehash),
            "extcodesize" => Some(Self::YulExtcodesize),
            "gas" => Some(Self::YulGas),
            "gaslimit" => Some(Self::YulGaslimit),
            "gasprice" => Some(Self::YulGasprice),
            "gt" => Some(Self::YulGt),
            "invalid" => Some(Self::YulInvalid),
            "iszero" => Some(Self::YulIszero),
            "keccak256" => Some(Self::YulKeccak256),
            "log0" => Some(Self::YulLog0),
            "log1" => Some(Self::YulLog1),
            "log2" => Some(Self::YulLog2),
            "log3" => Some(Self::YulLog3),
            "log4" => Some(Self::YulLog4),
            "lt" => Some(Self::YulLt),
            "mcopy" => Some(Self::YulMcopy),
            "mload" => Some(Self::YulMload),
            "mod" => Some(Self::YulMod),
            "msize" => Some(Self::YulMsize),
            "mstore" => Some(Self::YulMstore),
            "mstore8" => Some(Self::YulMstore8),
            "mul" => Some(Self::YulMul),
            "mulmod" => Some(Self::YulMulmod),
            "not" => Some(Self::YulNot),
            "number" => Some(Self::YulNumber),
            "or" => Some(Self::YulOr),
            "origin" => Some(Self::YulOrigin),
            "pop" => Some(Self::YulPop),
            "prevrandao" => Some(Self::YulPrevrandao),
            "return" => Some(Self::YulReturn),
            "returndatacopy" => Some(Self::YulReturndatacopy),
            "returndatasize" => Some(Self::YulReturndatasize),
            "revert" => Some(Self::YulRevert),
            "sar" => Some(Self::YulSar),
            "sdiv" => Some(Self::YulSdiv),
            "selfbalance" => Some(Self::YulSelfbalance),
            "selfdestruct" => Some(Self::YulSelfdestruct),
            "sgt" => Some(Self::YulSgt),
            "shl" => Some(Self::YulShl),
            "shr" => Some(Self::YulShr),
            "signextend" => Some(Self::YulSignextend),
            "sload" => Some(Self::YulSload),
            "slt" => Some(Self::YulSlt),
            "slotnum" => Some(Self::YulSlotnum),
            "smod" => Some(Self::YulSmod),
            "sstore" => Some(Self::YulSstore),
            "staticcall" => Some(Self::YulStaticcall),
            "stop" => Some(Self::YulStop),
            "sub" => Some(Self::YulSub),
            "timestamp" => Some(Self::YulTimestamp),
            "tload" => Some(Self::YulTload),
            "tstore" => Some(Self::YulTstore),
            "xor" => Some(Self::YulXor),
            _ => None,
        }
    }

    /// Looks up `symbol` in the `Suffix` scope of the Yul built-ins.
    #[allow(clippy::too_many_lines)]
    pub fn lookup_in_yul_suffix_scope(symbol: &str) -> Option<Self> {
        match symbol {
            "address" => Some(Self::YulAddressField),
            "length" => Some(Self::YulLengthField),
            "offset" => Some(Self::YulOffset),
            "selector" => Some(Self::YulSelector),
            "slot" => Some(Self::YulSlot),
            _ => None,
        }
    }
}
