use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::type_system::ExpressionNotCallable;
use slang_solidity_v2_common::nodes::NodeId;

use super::binder::{Binder, Definition, Typing};
use super::types::{
    AddressType, ArrayType, BytesType, CallMode, ContractType, DataLocation, FunctionType,
    MetaType, TupleType, Type, TypeId, TypeRegistry, UserDefinedValueType, UserMetaType,
};

mod arguments;
mod availability;
#[path = "availability_specifiers.generated.rs"]
mod availability_specifiers;
#[path = "internal.generated.rs"]
mod internal;

pub(crate) use arguments::BuiltInOverloadMatch;
pub(crate) use availability::{is_built_in_available, is_built_in_name_reserved};
pub(crate) use availability_specifiers::built_in_specifiers;
pub use internal::InternalBuiltIn;

/// Reason why a call to a built-in has no result type.
#[derive(Debug)]
pub(crate) enum BuiltInCallError {
    /// The call is invalid, and this is the diagnostic to report for it.
    Diagnostic(DiagnosticKind),
    /// The arguments of the call are invalid, which checking them reports.
    InvalidArguments,
    /// A type the call depends on failed to resolve. That failure is reported
    /// where it happens, and the call has no result type only as a
    /// consequence, so reporting again here would just cascade.
    UnresolvedDependency,
}

pub(crate) struct BuiltInsResolver<'a> {
    binder: &'a Binder,
    types: &'a mut TypeRegistry,
}

impl<'a> BuiltInsResolver<'a> {
    pub(crate) fn new(binder: &'a Binder, types: &'a mut TypeRegistry) -> Self {
        Self { binder, types }
    }

    pub(crate) fn lookup_global(symbol: &str) -> Option<InternalBuiltIn> {
        match symbol {
            "abi" => Some(InternalBuiltIn::Abi),
            "addmod" => Some(InternalBuiltIn::Addmod),
            "assert" => Some(InternalBuiltIn::Assert),
            "blobhash" => Some(InternalBuiltIn::Blobhash),
            "block" => Some(InternalBuiltIn::Block),
            "blockhash" => Some(InternalBuiltIn::Blockhash),
            "ecrecover" => Some(InternalBuiltIn::Ecrecover),
            "erc7201" => Some(InternalBuiltIn::Erc7201),
            "gasleft" => Some(InternalBuiltIn::Gasleft),
            "keccak256" => Some(InternalBuiltIn::Keccak256),
            "msg" => Some(InternalBuiltIn::Msg),
            "mulmod" => Some(InternalBuiltIn::Mulmod),
            "now" => Some(InternalBuiltIn::Now),
            "require" => Some(InternalBuiltIn::Require),
            "revert" => Some(InternalBuiltIn::Revert),
            "ripemd160" => Some(InternalBuiltIn::Ripemd160),
            "selfdestruct" => Some(InternalBuiltIn::Selfdestruct),
            "sha256" => Some(InternalBuiltIn::Sha256),
            "sha3" => Some(InternalBuiltIn::Sha3),
            "suicide" => Some(InternalBuiltIn::Suicide),
            "tx" => Some(InternalBuiltIn::Tx),
            "type" => Some(InternalBuiltIn::TypeGlobal),
            _ => None,
        }
    }

    pub(crate) fn lookup_yul_global(symbol: &str) -> Option<InternalBuiltIn> {
        // TODO(validation) SDR[18]: Yul built-in function names should be considered reserved words.
        // They're currently parsed as Identifiers to facilitate their manipulation.
        match symbol {
            "add" => Some(InternalBuiltIn::YulAdd),
            "addmod" => Some(InternalBuiltIn::YulAddmod),
            "address" => Some(InternalBuiltIn::YulAddress),
            "and" => Some(InternalBuiltIn::YulAnd),
            "balance" => Some(InternalBuiltIn::YulBalance),
            "basefee" => Some(InternalBuiltIn::YulBasefee),
            "blobbasefee" => Some(InternalBuiltIn::YulBlobbasefee),
            "blobhash" => Some(InternalBuiltIn::YulBlobhash),
            "blockhash" => Some(InternalBuiltIn::YulBlockhash),
            "byte" => Some(InternalBuiltIn::YulByte),
            "callcode" => Some(InternalBuiltIn::YulCallcode),
            "calldatacopy" => Some(InternalBuiltIn::YulCalldatacopy),
            "calldataload" => Some(InternalBuiltIn::YulCalldataload),
            "calldatasize" => Some(InternalBuiltIn::YulCalldatasize),
            "caller" => Some(InternalBuiltIn::YulCaller),
            "call" => Some(InternalBuiltIn::YulCall),
            "callvalue" => Some(InternalBuiltIn::YulCallvalue),
            "chainid" => Some(InternalBuiltIn::YulChainid),
            "clz" => Some(InternalBuiltIn::YulClz),
            "codecopy" => Some(InternalBuiltIn::YulCodecopy),
            "codesize" => Some(InternalBuiltIn::YulCodesize),
            "coinbase" => Some(InternalBuiltIn::YulCoinbase),
            "create" => Some(InternalBuiltIn::YulCreate),
            "create2" => Some(InternalBuiltIn::YulCreate2),
            "delegatecall" => Some(InternalBuiltIn::YulDelegatecall),
            "difficulty" => Some(InternalBuiltIn::YulDifficulty),
            "div" => Some(InternalBuiltIn::YulDiv),
            "eq" => Some(InternalBuiltIn::YulEq),
            "exp" => Some(InternalBuiltIn::YulExp),
            "extcodecopy" => Some(InternalBuiltIn::YulExtcodecopy),
            "extcodehash" => Some(InternalBuiltIn::YulExtcodehash),
            "extcodesize" => Some(InternalBuiltIn::YulExtcodesize),
            "gas" => Some(InternalBuiltIn::YulGas),
            "gaslimit" => Some(InternalBuiltIn::YulGaslimit),
            "gasprice" => Some(InternalBuiltIn::YulGasprice),
            "gt" => Some(InternalBuiltIn::YulGt),
            "invalid" => Some(InternalBuiltIn::YulInvalid),
            "iszero" => Some(InternalBuiltIn::YulIszero),
            "keccak256" => Some(InternalBuiltIn::YulKeccak256),
            "log0" | "log1" | "log2" | "log3" | "log4" => {
                let arity = symbol.as_bytes()[3] - b'0';
                Some(InternalBuiltIn::YulLog(arity))
            }
            "lt" => Some(InternalBuiltIn::YulLt),
            "mcopy" => Some(InternalBuiltIn::YulMcopy),
            "mload" => Some(InternalBuiltIn::YulMload),
            "mod" => Some(InternalBuiltIn::YulMod),
            "msize" => Some(InternalBuiltIn::YulMsize),
            "mstore8" => Some(InternalBuiltIn::YulMstore8),
            "mstore" => Some(InternalBuiltIn::YulMstore),
            "mul" => Some(InternalBuiltIn::YulMul),
            "mulmod" => Some(InternalBuiltIn::YulMulmod),
            "not" => Some(InternalBuiltIn::YulNot),
            "number" => Some(InternalBuiltIn::YulNumber),
            "or" => Some(InternalBuiltIn::YulOr),
            "origin" => Some(InternalBuiltIn::YulOrigin),
            "pop" => Some(InternalBuiltIn::YulPop),
            "prevrandao" => Some(InternalBuiltIn::YulPrevrandao),
            "return" => Some(InternalBuiltIn::YulReturn),
            "returndatacopy" => Some(InternalBuiltIn::YulReturndatacopy),
            "returndatasize" => Some(InternalBuiltIn::YulReturndatasize),
            "revert" => Some(InternalBuiltIn::YulRevert),
            "sar" => Some(InternalBuiltIn::YulSar),
            "sdiv" => Some(InternalBuiltIn::YulSdiv),
            "selfbalance" => Some(InternalBuiltIn::YulSelfbalance),
            "selfdestruct" => Some(InternalBuiltIn::YulSelfdestruct),
            "sgt" => Some(InternalBuiltIn::YulSgt),
            "shl" => Some(InternalBuiltIn::YulShl),
            "shr" => Some(InternalBuiltIn::YulShr),
            "signextend" => Some(InternalBuiltIn::YulSignextend),
            "sload" => Some(InternalBuiltIn::YulSload),
            "slt" => Some(InternalBuiltIn::YulSlt),
            "slotnum" => Some(InternalBuiltIn::YulSlotnum),
            "smod" => Some(InternalBuiltIn::YulSmod),
            "sstore" => Some(InternalBuiltIn::YulSstore),
            "staticcall" => Some(InternalBuiltIn::YulStaticcall),
            "stop" => Some(InternalBuiltIn::YulStop),
            "sub" => Some(InternalBuiltIn::YulSub),
            "timestamp" => Some(InternalBuiltIn::YulTimestamp),
            "tload" => Some(InternalBuiltIn::YulTload),
            "tstore" => Some(InternalBuiltIn::YulTstore),
            "xor" => Some(InternalBuiltIn::YulXor),

            _ => None,
        }
    }

    fn is_abstract_contract(&self, definition_id: NodeId) -> bool {
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::Contract(contract)) if contract.ir_node.is_abstract
        )
    }

    pub(crate) fn lookup_member_of(
        &self,
        built_in: &InternalBuiltIn,
        symbol: &str,
    ) -> Option<InternalBuiltIn> {
        match built_in {
            InternalBuiltIn::Abi => match symbol {
                "decode" => Some(InternalBuiltIn::AbiDecode),
                "encode" => Some(InternalBuiltIn::AbiEncode),
                "encodeCall" => Some(InternalBuiltIn::AbiEncodeCall),
                "encodePacked" => Some(InternalBuiltIn::AbiEncodePacked),
                "encodeWithSelector" => Some(InternalBuiltIn::AbiEncodeWithSelector),
                "encodeWithSignature" => Some(InternalBuiltIn::AbiEncodeWithSignature),
                _ => None,
            },
            InternalBuiltIn::Block => match symbol {
                "basefee" => Some(InternalBuiltIn::BlockBasefee),
                "blobbasefee" => Some(InternalBuiltIn::BlockBlobbasefee),
                "chainid" => Some(InternalBuiltIn::BlockChainid),
                "coinbase" => Some(InternalBuiltIn::BlockCoinbase),
                "difficulty" => Some(InternalBuiltIn::BlockDifficulty),
                "gaslimit" => Some(InternalBuiltIn::BlockGaslimit),
                "number" => Some(InternalBuiltIn::BlockNumber),
                "prevrandao" => Some(InternalBuiltIn::BlockPrevrandao),
                "slotnum" => Some(InternalBuiltIn::BlockSlotnum),
                "timestamp" => Some(InternalBuiltIn::BlockTimestamp),
                _ => None,
            },
            InternalBuiltIn::Tx => match symbol {
                "gasprice" => Some(InternalBuiltIn::TxGasPrice),
                "origin" => Some(InternalBuiltIn::TxOrigin),
                _ => None,
            },
            InternalBuiltIn::Type(type_id) => match self.types.get_type_by_id(*type_id) {
                Type::Contract(ContractType { definition_id }) => {
                    let is_abstract = self.is_abstract_contract(*definition_id);
                    match symbol {
                        "name" => Some(InternalBuiltIn::TypeName),
                        // An abstract contract has no bytecode of its own.
                        "creationCode" if !is_abstract => Some(InternalBuiltIn::TypeCreationCode),
                        "runtimeCode" if !is_abstract => Some(InternalBuiltIn::TypeRuntimeCode),
                        "interfaceId" if is_abstract => Some(InternalBuiltIn::TypeInterfaceId),
                        _ => None,
                    }
                }
                Type::Library(_) => match symbol {
                    "name" => Some(InternalBuiltIn::TypeName),
                    "creationCode" => Some(InternalBuiltIn::TypeCreationCode),
                    "runtimeCode" => Some(InternalBuiltIn::TypeRuntimeCode),
                    _ => None,
                },
                Type::Interface(_) => match symbol {
                    "name" => Some(InternalBuiltIn::TypeName),
                    "interfaceId" => Some(InternalBuiltIn::TypeInterfaceId),
                    _ => None,
                },
                Type::Enum(_) => match symbol {
                    "min" => Some(InternalBuiltIn::TypeEnumMin(*type_id)),
                    "max" => Some(InternalBuiltIn::TypeEnumMax(*type_id)),
                    _ => None,
                },
                Type::Integer(_) => match symbol {
                    "min" => Some(InternalBuiltIn::TypeMin(*type_id)),
                    "max" => Some(InternalBuiltIn::TypeMax(*type_id)),
                    _ => None,
                },
                _ => None,
            },
            InternalBuiltIn::Msg => match symbol {
                "data" => Some(InternalBuiltIn::MsgData),
                "sender" => Some(InternalBuiltIn::MsgSender),
                "sig" => Some(InternalBuiltIn::MsgSig),
                "value" => Some(InternalBuiltIn::MsgValue),
                _ => None,
            },
            _ => None,
        }
    }

    fn lookup_member_of_user_definition(
        definition: &Definition,
        symbol: &str,
    ) -> Option<InternalBuiltIn> {
        match definition {
            Definition::Error(_) => match symbol {
                "selector" => Some(InternalBuiltIn::ErrorSelector),
                _ => None,
            },
            Definition::Event(event) => match symbol {
                "selector" if !event.ir_node.is_anonymous => Some(InternalBuiltIn::EventSelector),
                _ => None,
            },
            Definition::UserDefinedValueType(_) => match symbol {
                "wrap" => Some(InternalBuiltIn::Wrap(definition.node_id())),
                "unwrap" => Some(InternalBuiltIn::Unwrap(definition.node_id())),
                _ => None,
            },
            Definition::Function(_) => match symbol {
                "selector" => Some(InternalBuiltIn::FunctionSelector),
                _ => None,
            },
            _ => None,
        }
    }

    fn lookup_member_of_address(symbol: &str, payable: bool) -> Option<InternalBuiltIn> {
        match symbol {
            "balance" => Some(InternalBuiltIn::AddressBalance),
            "code" => Some(InternalBuiltIn::AddressCode),
            "codehash" => Some(InternalBuiltIn::AddressCodehash),
            "call" => Some(InternalBuiltIn::AddressCall),
            "delegatecall" => Some(InternalBuiltIn::AddressDelegatecall),
            "send" if payable => Some(InternalBuiltIn::AddressSend),
            "staticcall" => Some(InternalBuiltIn::AddressStaticcall),
            "transfer" if payable => Some(InternalBuiltIn::AddressTransfer),
            _ => None,
        }
    }

    /// The members of a function value depend on how it is called:
    /// - an external function has an address and a selector;
    /// - a library call has no address of its own, only the selector of the
    ///   function it names;
    /// - an internal function only has a selector when it names a `public` or
    ///   `external` function of another contract, eg. `B.f` or `super.f` in a
    ///   contract deriving from `B`.
    ///
    /// A function value that does not name its declaration (eg. the result of
    /// a conditional) has no selector unless it is external.
    fn lookup_member_of_function_type(
        &self,
        function_type: &FunctionType,
        symbol: &str,
        current_contract_id: Option<NodeId>,
    ) -> Option<InternalBuiltIn> {
        match symbol {
            "address" => function_type
                .call_mode
                .is_external()
                .then_some(InternalBuiltIn::FunctionAddress),
            "selector" => {
                match function_type.call_mode {
                    CallMode::External | CallMode::ExternalWithCallOptions => true,
                    CallMode::Delegate { .. } => function_type.definition_id.is_some(),
                    CallMode::Internal { .. } => {
                        function_type.definition_id.is_some_and(|definition_id| {
                            // `public` functions are typed with an internal call
                            // mode by default, but they expose a selector if
                            // queried outside the contract/library they are defined
                            // in.
                            self.is_externally_visible_function_of_another_contract(
                                definition_id,
                                current_contract_id,
                            )
                        })
                    }
                }
                .then_some(InternalBuiltIn::FunctionSelector)
            }
            _ => None,
        }
    }

    /// Whether `definition_id` is a `public` or `external` function declared
    /// in a contract other than `current_contract_id`.
    fn is_externally_visible_function_of_another_contract(
        &self,
        definition_id: NodeId,
        current_contract_id: Option<NodeId>,
    ) -> bool {
        let Some(current_contract_id) = current_contract_id else {
            return false;
        };
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::Function(function_definition))
                if function_definition.ir_node.is_externally_visible()
        ) && self
            .binder
            .enclosing_definition_node_id(definition_id)
            .is_some_and(|contract_id| contract_id != current_contract_id)
    }

    /// Looks up the built-in member `symbol` of a value of type `type_id`,
    /// accessed from within `current_contract_id` (if any).
    pub(crate) fn lookup_member_of_type_id(
        &self,
        type_id: TypeId,
        symbol: &str,
        current_contract_id: Option<NodeId>,
    ) -> Option<InternalBuiltIn> {
        let type_ = self.types.get_type_by_id(type_id);
        match type_ {
            Type::Address(AddressType { is_payable }) => {
                Self::lookup_member_of_address(symbol, *is_payable)
            }
            Type::Array(ArrayType {
                element_type,
                location,
            }) => match symbol {
                "length" => Some(InternalBuiltIn::Length),
                "pop" if *location == DataLocation::Storage => Some(InternalBuiltIn::ArrayPop),
                "push" if *location == DataLocation::Storage => {
                    Some(InternalBuiltIn::ArrayPush(*element_type))
                }
                _ => None,
            },
            Type::ArraySlice(_) => None,
            Type::Boolean => None,
            Type::ByteArray(_) => match symbol {
                "length" => Some(InternalBuiltIn::ByteArrayLength),
                _ => None,
            },
            Type::Bytes(BytesType { location }) => match symbol {
                "length" => Some(InternalBuiltIn::Length),
                "pop" if *location == DataLocation::Storage => Some(InternalBuiltIn::ArrayPop),
                "push" if *location == DataLocation::Storage => {
                    Some(InternalBuiltIn::ArrayPush(self.types.bytes1()))
                }
                _ => None,
            },
            Type::Contract(_) | Type::Interface(_) | Type::Library(_) => None,
            Type::Enum(_) => None,
            Type::Error(_) | Type::Event(_) => None,
            Type::FixedPointNumber(_) => None,
            Type::FixedSizeArray(_) => match symbol {
                "length" => Some(InternalBuiltIn::Length),
                _ => None,
            },
            Type::Function(function_type) => {
                self.lookup_member_of_function_type(function_type, symbol, current_contract_id)
            }
            Type::Integer(_) => None,
            Type::Literal(_) => None,
            Type::Mapping(_) => None,
            // The meta-type of `bytes`/`string` exposes the `concat` built-in.
            Type::MetaType(MetaType { type_id }) => match self.types.get_type_by_id(*type_id) {
                Type::Bytes(_) => match symbol {
                    "concat" => Some(InternalBuiltIn::BytesConcat),
                    _ => None,
                },
                Type::String(_) => match symbol {
                    "concat" => Some(InternalBuiltIn::StringConcat),
                    _ => None,
                },
                _ => None,
            },
            // The meta-type of a named user definition exposes the built-in
            // members of that definition (eg. `MyError.selector`,
            // `MyUDVT.wrap`). Its *namespace* members (eg. enum variants,
            // library functions) are resolved in `resolve_member`, in
            // `p5_resolve_references`, which has the scope-resolution machinery
            // this resolver lacks.
            Type::UserMetaType(UserMetaType { definition_id }) => self
                .binder
                .find_definition_by_id(*definition_id)
                .and_then(|definition| Self::lookup_member_of_user_definition(definition, symbol)),
            // A string has no members: `bytes(s).length` reads its length.
            Type::String(_) => None,
            Type::Struct(_) => None,
            Type::Tuple(_) => None,
            Type::UserDefinedValue(_) => None,
        }
    }

    pub(crate) fn lookup_yul_suffix(
        definition: &Definition,
        symbol: &str,
    ) -> Option<InternalBuiltIn> {
        match definition {
            Definition::StateVariable(_) => match symbol {
                "offset" => Some(InternalBuiltIn::YulOffset),
                "slot" => Some(InternalBuiltIn::YulSlot),
                _ => None,
            },
            Definition::Parameter(_) | Definition::Variable(_) => match symbol {
                "address" => Some(InternalBuiltIn::YulAddressField),
                "length" => Some(InternalBuiltIn::YulLengthField),
                "offset" => Some(InternalBuiltIn::YulOffset),
                "selector" => Some(InternalBuiltIn::YulSelector),
                "slot" => Some(InternalBuiltIn::YulSlot),
                _ => None,
            },
            _ => None,
        }
    }

    pub(crate) fn lookup_call_option(symbol: &str) -> Option<InternalBuiltIn> {
        match symbol {
            "gas" => Some(InternalBuiltIn::CallOptionGas),
            "salt" => Some(InternalBuiltIn::CallOptionSalt),
            "value" => Some(InternalBuiltIn::CallOptionValue),
            _ => None,
        }
    }

    pub(crate) fn typing_of(&self, built_in: &InternalBuiltIn) -> Typing {
        match built_in {
            // variables and members
            InternalBuiltIn::Address | InternalBuiltIn::FunctionAddress => {
                Typing::Resolved(self.types.address())
            }
            InternalBuiltIn::AddressBalance => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::AddressCode => Typing::Resolved(self.types.bytes_memory()),
            InternalBuiltIn::AddressCodehash => Typing::Resolved(self.types.bytes32()),
            InternalBuiltIn::BlockBasefee => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockBlobbasefee => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockChainid => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockCoinbase => Typing::Resolved(self.types.address_payable()),
            InternalBuiltIn::BlockDifficulty => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockGaslimit => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockNumber => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockPrevrandao => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::BlockSlotnum => Typing::Resolved(self.types.uint64()),
            InternalBuiltIn::BlockTimestamp => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::ByteArrayLength => Typing::Resolved(self.types.uint8()),
            InternalBuiltIn::Length => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::MsgData => Typing::Resolved(self.types.bytes_calldata()),
            InternalBuiltIn::MsgSender => Typing::Resolved(self.types.address()),
            InternalBuiltIn::MsgSig => Typing::Resolved(self.types.bytes4()),
            InternalBuiltIn::MsgValue => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::Now => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::ErrorSelector | InternalBuiltIn::FunctionSelector => {
                Typing::Resolved(self.types.bytes4())
            }
            InternalBuiltIn::EventSelector => Typing::Resolved(self.types.bytes32()),
            InternalBuiltIn::TxGasPrice => Typing::Resolved(self.types.uint256()),
            InternalBuiltIn::TxOrigin => Typing::Resolved(self.types.address()),
            InternalBuiltIn::TypeName => Typing::Resolved(self.types.string_memory()),
            InternalBuiltIn::TypeCreationCode => Typing::Resolved(self.types.bytes_memory()),
            InternalBuiltIn::TypeRuntimeCode => Typing::Resolved(self.types.bytes_memory()),
            InternalBuiltIn::TypeInterfaceId => Typing::Resolved(self.types.bytes4()),
            InternalBuiltIn::TypeEnumMin(type_id) | InternalBuiltIn::TypeMin(type_id) => {
                Typing::Resolved(*type_id)
            }
            InternalBuiltIn::TypeEnumMax(type_id) | InternalBuiltIn::TypeMax(type_id) => {
                Typing::Resolved(*type_id)
            }

            // built-in functions and types
            InternalBuiltIn::Abi
            | InternalBuiltIn::AbiDecode
            | InternalBuiltIn::AbiEncode
            | InternalBuiltIn::AbiEncodeCall
            | InternalBuiltIn::AbiEncodePacked
            | InternalBuiltIn::AbiEncodeWithSelector
            | InternalBuiltIn::AbiEncodeWithSignature
            | InternalBuiltIn::AddressCall
            | InternalBuiltIn::AddressDelegatecall
            | InternalBuiltIn::AddressSend
            | InternalBuiltIn::AddressStaticcall
            | InternalBuiltIn::AddressTransfer
            | InternalBuiltIn::Addmod
            | InternalBuiltIn::ArrayPop
            | InternalBuiltIn::ArrayPush(_)
            | InternalBuiltIn::Assert
            | InternalBuiltIn::Blobhash
            | InternalBuiltIn::Block
            | InternalBuiltIn::Blockhash
            | InternalBuiltIn::BytesConcat
            | InternalBuiltIn::Ecrecover
            | InternalBuiltIn::Erc7201
            | InternalBuiltIn::Gasleft
            | InternalBuiltIn::Keccak256
            | InternalBuiltIn::ModifierUnderscore
            | InternalBuiltIn::Mulmod
            | InternalBuiltIn::Msg
            | InternalBuiltIn::Require
            | InternalBuiltIn::Revert
            | InternalBuiltIn::Ripemd160
            | InternalBuiltIn::Selfdestruct
            | InternalBuiltIn::Sha256
            | InternalBuiltIn::Sha3
            | InternalBuiltIn::StringConcat
            | InternalBuiltIn::Suicide
            | InternalBuiltIn::Tx
            | InternalBuiltIn::Wrap(_)
            | InternalBuiltIn::Unwrap(_) => Typing::BuiltIn(*built_in),

            // others
            _ => Typing::Unresolved,
        }
    }

    /// The result type of a call to `built_in`, or why it has none.
    pub(crate) fn type_of_function_call(
        &mut self,
        built_in: &InternalBuiltIn,
        argument_types: Option<&[TypeId]>,
    ) -> Result<TypeId, BuiltInCallError> {
        // If any of the arguments failed to type, we don't attempt to resolve
        // the built-in call.
        let Some(argument_types) = argument_types else {
            return Err(BuiltInCallError::UnresolvedDependency);
        };
        let type_id = match built_in {
            InternalBuiltIn::AbiDecode => {
                let [_, types] = argument_types else {
                    return Err(BuiltInCallError::InvalidArguments);
                };
                self.decoded_type_of(*types)
                    .ok_or(BuiltInCallError::InvalidArguments)?
            }
            InternalBuiltIn::AbiEncode => self.types.bytes_memory(),
            InternalBuiltIn::AbiEncodeCall => {
                self.externalize_encode_call_callee(argument_types);
                self.types.bytes_memory()
            }
            InternalBuiltIn::AbiEncodePacked => self.types.bytes_memory(),
            InternalBuiltIn::AbiEncodeWithSelector => self.types.bytes_memory(),
            InternalBuiltIn::AbiEncodeWithSignature => self.types.bytes_memory(),
            InternalBuiltIn::Addmod => self.types.uint256(),
            InternalBuiltIn::AddressCall => self.types.boolean_bytes_tuple(),
            InternalBuiltIn::AddressDelegatecall => self.types.boolean_bytes_tuple(),
            InternalBuiltIn::AddressSend => self.types.boolean(),
            InternalBuiltIn::AddressStaticcall => self.types.boolean_bytes_tuple(),
            InternalBuiltIn::AddressTransfer => self.types.void(),
            InternalBuiltIn::ArrayPush(type_id) => {
                // `push()` yields a reference to the new element, `push(v)`
                // yields nothing.
                if argument_types.is_empty() {
                    *type_id
                } else {
                    self.types.void()
                }
            }
            InternalBuiltIn::ArrayPop => self.types.void(),
            InternalBuiltIn::Assert => self.types.void(),
            InternalBuiltIn::Blobhash => self.types.bytes32(),
            InternalBuiltIn::Blockhash => self.types.bytes32(),
            InternalBuiltIn::BytesConcat => self.types.bytes_memory(),
            InternalBuiltIn::Ecrecover => self.types.address(),
            InternalBuiltIn::Erc7201 => self.types.uint256(),
            InternalBuiltIn::Gasleft => self.types.uint256(),
            InternalBuiltIn::Keccak256 => self.types.bytes32(),
            InternalBuiltIn::Mulmod => self.types.uint256(),
            InternalBuiltIn::Require => self.types.void(),
            InternalBuiltIn::Revert => self.types.void(),
            InternalBuiltIn::Ripemd160 => self.types.bytes20(),
            InternalBuiltIn::Selfdestruct => self.types.void(),
            InternalBuiltIn::Sha256 => self.types.bytes32(),
            InternalBuiltIn::Sha3 => self.types.bytes32(),
            InternalBuiltIn::StringConcat => self.types.string_memory(),
            InternalBuiltIn::Suicide => self.types.void(),
            InternalBuiltIn::Unwrap(definition_id) => {
                let Some(Definition::UserDefinedValueType(udvt)) =
                    self.binder.find_definition_by_id(*definition_id)
                else {
                    unreachable!("definition bound to unwrap built-in is not a UDVT");
                };
                // The UDVT's underlying type failed to resolve.
                udvt.target_type_id
                    .ok_or(BuiltInCallError::UnresolvedDependency)?
            }
            InternalBuiltIn::Wrap(definition_id) => {
                let Some(Definition::UserDefinedValueType(_)) =
                    self.binder.find_definition_by_id(*definition_id)
                else {
                    unreachable!("definition bound to wrap built-in is not a UDVT");
                };
                self.types
                    .register_type(Type::UserDefinedValue(UserDefinedValueType {
                        definition_id: *definition_id,
                    }))
            }
            _ => {
                // Other built-ins are not functions: a namespace such as `abi`
                // or `msg`, or a name for a type or a value. None of them can
                // be called.
                return Err(BuiltInCallError::Diagnostic(ExpressionNotCallable.into()));
            }
        };
        Ok(type_id)
    }

    /// Interns the externalized type of an `External` callee for the AST to look up.
    /// A `public` function named without a receiver is called internally; a
    /// declaration reached through a type name was already externalized by p3.
    fn externalize_encode_call_callee(&mut self, argument_types: &[TypeId]) {
        let Some(&callee) = argument_types.first() else {
            return;
        };
        if let Type::Function(function_type) = self.types.get_type_by_id(callee)
            && function_type.call_mode == CallMode::External
        {
            self.types.externalize_function_type(callee);
        }
    }

    /// The type `abi.decode` decodes to, given the type of its second
    /// argument, which names the types to decode. Returns `None` when it is
    /// not a type name or a tuple of type names.
    pub(crate) fn decoded_type_of(&mut self, type_id: TypeId) -> Option<TypeId> {
        // `abi.decode(data, (T))`: a single-element tuple collapses to the
        // meta-type of `T`, which decodes to `T` itself.
        if let Some(decoded) = self.decoded_type_of_meta_type(type_id) {
            return Some(decoded);
        }

        // `abi.decode(data, (T1, T2, ...))`: a tuple of meta-types decodes to
        // the tuple of the types they denote. A nested tuple element is not a
        // type name, eg. in `abi.decode(data, (uint, (bool, bool)))`.
        let Type::Tuple(TupleType { types }) = self.types.get_type_by_id(type_id) else {
            return None;
        };
        let element_ids = types.clone();
        let mut decoded = Vec::with_capacity(element_ids.len());
        for element_id in element_ids {
            decoded.push(self.decoded_type_of_meta_type(element_id)?);
        }
        Some(
            self.types
                .register_type(Type::Tuple(TupleType { types: decoded })),
        )
    }

    /// Returns the type a meta-type decodes to: `type(T)` unwraps to `T`, and
    /// the meta-type of a named definition to the definition's type. An
    /// `address` decodes as `address payable`, which a type argument cannot
    /// spell.
    /// Returns `None` when `type_id` is not a meta-type.
    fn decoded_type_of_meta_type(&mut self, type_id: TypeId) -> Option<TypeId> {
        match self.types.get_type_by_id(type_id) {
            Type::MetaType(MetaType { type_id }) => Some(if *type_id == self.types.address() {
                self.types.address_payable()
            } else {
                *type_id
            }),
            Type::UserMetaType(UserMetaType { definition_id }) => {
                let definition_id = *definition_id;
                let definition = self.binder.find_definition_by_id(definition_id)?;
                let type_ = definition.try_into().ok()?;
                Some(self.types.register_type(type_))
            }
            _ => None,
        }
    }
}
