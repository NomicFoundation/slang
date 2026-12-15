use literals::numbers;
use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use ruint::aliases::U256;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;

pub mod literals;
mod operator_typing;
mod parsing;
mod registry;

pub use literals::numbers::Number;
pub(crate) use operator_typing::{BinaryOperator, UnaryOperator};
pub(crate) use registry::NoMobileType;
pub use registry::TypeRegistry;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeId(usize);

// __SLANG_TYPE_TYPES__ keep in sync with AST types
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Type {
    Address(AddressType),
    Array(ArrayType),
    ArraySlice(ArraySliceType),
    Boolean,
    ByteArray(ByteArrayType),
    Bytes(BytesType),
    Contract(ContractType),
    Enum(EnumType),
    /// The type of an error instantiation, eg. `E(1)` in `revert E(1)`.
    Error(ErrorType),
    /// The type of an event invocation, eg. `E(1)` in `emit E(1)`.
    Event(EventType),
    FixedPointNumber(FixedPointNumberType),
    FixedSizeArray(FixedSizeArrayType),
    Function(FunctionType),
    Integer(IntegerType),
    Interface(InterfaceType),
    Library(LibraryType),
    Literal(LiteralKind),
    Mapping(MappingType),
    /// The meta-type of an (already known) type. This is the type of an
    /// expression that refers to a type itself rather than to a value, eg. the
    /// `uint` in `uint(x)` (an explicit cast) or `bytes` in `bytes.concat(...)`.
    MetaType(MetaType),
    String(StringType),
    Struct(StructType),
    Tuple(TupleType),
    UserDefinedValue(UserDefinedValueType),
    /// The meta-type of a user defined type referred to by name, eg. the
    /// identifier of a contract, struct or enum.
    UserMetaType(UserMetaType),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AddressType {
    pub is_payable: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ArrayType {
    pub element_type: TypeId,
    pub location: DataLocation,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ArraySliceType {
    /// The underlying array type this is a slice of (an `Array`, `Bytes`, or
    /// `String`, always in `calldata`).
    pub array_type_id: TypeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ByteArrayType {
    pub width: u32,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BytesType {
    pub location: DataLocation,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ContractType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct EnumType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ErrorType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct EventType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FixedPointNumberType {
    pub is_signed: bool,
    pub bits: u32,
    pub decimal_places: u32,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FixedSizeArrayType {
    pub element_type: TypeId,
    pub location: DataLocation,
    pub size: U256,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct IntegerType {
    pub is_signed: bool,
    pub bits: u32,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct InterfaceType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LibraryType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MappingType {
    pub key_type_id: TypeId,
    pub value_type_id: TypeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct StringType {
    pub location: DataLocation,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct StructType {
    pub definition_id: NodeId,
    pub location: DataLocation,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TupleType {
    pub types: Vec<TypeId>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct UserDefinedValueType {
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MetaType {
    /// The `TypeId` of the type this is a meta-type of.
    pub type_id: TypeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct UserMetaType {
    /// The `NodeId` of the definition this meta-type refers to.
    pub definition_id: NodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum LiteralKind {
    Integer {
        value: BigInt,
    },
    /// A hex-source integer literal with an even number of digits. Carries the
    /// parsed value plus the source-text byte width (number of hex digits / 2).
    /// Odd-length hex literals are typed as plain `Integer` instead. The
    /// width is what determines convertibility with `bytesN` and is preserved
    /// distinctly from the value because `0x0012` and `0x12` share value `18`
    /// but convert to `bytes2` and `bytes1` respectively. The value is
    /// `BigUint` since hex literals are always non-negative.
    HexInteger {
        value: BigUint,
        bytes: u32,
    },
    Rational {
        value: BigRational,
    },
    /// A hex string literal, eg. `hex"a000"`, with its decoded bytes.
    HexString {
        value: Box<[u8]>,
    },
    /// A regular or unicode string literal, with its bytes once escape
    /// sequences are decoded.
    String {
        value: Box<[u8]>,
    },
}

impl LiteralKind {
    /// Returns the non-literal `Type` this literal can flow into (e.g., the
    /// smallest integer type that fits an integer literal, the smallest
    /// fixed-point type that fits a rational literal, or `string memory`
    /// for a string literal). Returns `None` when the literal cannot be
    /// represented (eg. integer would require more than 256 bits).
    // __SLANG_MOBILE_TYPE__ keep in sync with `ast::LiteralType::mobile_type`
    pub fn mobile_type(&self) -> Option<Type> {
        match self {
            LiteralKind::Integer { value } => numbers::smallest_integer_type_to_fit(value),
            LiteralKind::HexInteger { value, .. } => {
                numbers::smallest_integer_type_to_fit(&BigInt::from(value.clone()))
            }
            LiteralKind::Rational { value } => numbers::smallest_fixed_point_type_to_fit(value),
            LiteralKind::HexString { .. } | LiteralKind::String { .. } => {
                Some(Type::String(StringType {
                    location: DataLocation::Memory,
                }))
            }
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FunctionType {
    pub definition_id: Option<NodeId>, // this may point to a FunctionDefinition
    pub parameter_types: Vec<TypeId>,
    // Multiple return values are modeled by returning a tuple
    pub return_type: TypeId,
    pub mutability: FunctionTypeMutability,
    /// The type of the implicit receiver in contract or interface
    /// methods (ie. the type of `this`)
    pub implicit_receiver_type: Option<TypeId>,
    /// How the function is called where it is used.
    pub call_mode: CallMode,
}

/// How a function value is called at its use site, including what was already
/// applied to it there. This decides how it can be called and whether it can
/// be used as a value.
///
/// Whether the function is declared `public` is not part of its type: that is
/// a property of the declaration, reached through `definition_id`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CallMode {
    /// Called by jumping to the function's code, eg. a free function, a
    /// function named by its bare name, `super.f`, or a value of an `internal`
    /// function type. When `bound`, its first argument is already bound, eg.
    /// `a.foo` where `foo` is attached to the type of `a` by a `using`
    /// directive, so a call expression has one less argument than the
    /// parameters, with the receiver `a` supplying the first.
    Internal { bound: bool },
    /// Called by a message call to an address and a selector, eg. `this.f`,
    /// `c.f`, or a value of an `external` function type.
    External,
    /// An external call with pre-applied call options, eg. `c.f{value: 3}`.
    ExternalWithCallOptions,
    /// Called by a delegate call to a library, running against the caller's
    /// storage: a `public` or `external` library function reached through the
    /// library, eg. `L.f`, or bound by a `using` directive, eg. `x.f`. It has
    /// no address of its own, so it converts to no other function type and
    /// takes no call options. `bound` is as in `Internal`.
    Delegate { bound: bool },
}

impl CallMode {
    /// Whether something was applied to the function: a bound first argument
    /// or call options. Such a function can only be called, not used as a
    /// value.
    pub fn is_partially_applied(self) -> bool {
        matches!(
            self,
            Self::Internal { bound: true }
                | Self::ExternalWithCallOptions
                | Self::Delegate { bound: true }
        )
    }

    /// Whether the function's first argument is bound.
    pub fn is_bound(self) -> bool {
        matches!(
            self,
            Self::Internal { bound: true } | Self::Delegate { bound: true }
        )
    }

    /// Whether the function is called by a delegate call to a library.
    pub fn is_delegate(self) -> bool {
        matches!(self, Self::Delegate { .. })
    }

    /// Whether the function is called by a message call.
    pub fn is_external(self) -> bool {
        matches!(self, Self::External | Self::ExternalWithCallOptions)
    }

    /// Whether a call passes the declared parameters across an external
    /// boundary: an external or a delegate call.
    pub(crate) fn crosses_external_boundary(self) -> bool {
        self.is_external() || self.is_delegate()
    }

    /// The same call mode, with nothing applied.
    #[must_use]
    pub fn unapplied(self) -> Self {
        match self {
            Self::Internal { .. } => Self::Internal { bound: false },
            Self::External | Self::ExternalWithCallOptions => Self::External,
            Self::Delegate { .. } => Self::Delegate { bound: false },
        }
    }
}

impl From<&ir::FunctionVisibility> for CallMode {
    /// How a function declared with `visibility` is called when named directly:
    /// only an `external` one is called by a message call.
    fn from(visibility: &ir::FunctionVisibility) -> Self {
        match visibility {
            ir::FunctionVisibility::External => Self::External,
            ir::FunctionVisibility::Public
            | ir::FunctionVisibility::Internal
            | ir::FunctionVisibility::Private => Self::Internal { bound: false },
        }
    }
}

// Mirrors `ir::FunctionMutability`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FunctionTypeMutability {
    Pure,
    View,
    NonPayable,
    Payable,
}

impl From<&ir::FunctionMutability> for FunctionTypeMutability {
    fn from(value: &ir::FunctionMutability) -> Self {
        match value {
            ir::FunctionMutability::Pure => Self::Pure,
            ir::FunctionMutability::View => Self::View,
            ir::FunctionMutability::NonPayable => Self::NonPayable,
            ir::FunctionMutability::Payable => Self::Payable,
        }
    }
}

/// Why a value of one type does not convert to another. Where a conversion is
/// checked decides which diagnostic, if any, reports it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ConversionError {
    /// No conversion rule applies to the pair of types.
    NotAllowed,
    /// A string literal whose bytes are not valid UTF-8 converts to `bytes`,
    /// but not to `string`. `position` is the byte offset of the first invalid
    /// sequence.
    InvalidUtf8 { position: usize },
}

pub(crate) trait ImplicitlyConvertible<T> {
    fn implicitly_convertible_to(&self, target: T) -> bool;
}

impl ImplicitlyConvertible<FunctionTypeMutability> for FunctionTypeMutability {
    fn implicitly_convertible_to(&self, target: Self) -> bool {
        matches!(
            (self, target),
            // pure converts to view or non-payable
            (
                FunctionTypeMutability::Pure,
                FunctionTypeMutability::Pure | FunctionTypeMutability::View | FunctionTypeMutability::NonPayable,
            )
                // view converts to non-payable
                | (
                FunctionTypeMutability::View,
                FunctionTypeMutability::View | FunctionTypeMutability::NonPayable
            )
                // non-payable does not implicitly convert to any other kind
                | (FunctionTypeMutability::NonPayable, FunctionTypeMutability::NonPayable)
                // payable converts to non-payable
                | (
                    FunctionTypeMutability::Payable,
                    FunctionTypeMutability::Payable | FunctionTypeMutability::NonPayable,
                )
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DataLocation {
    Memory,
    Storage,
    Calldata,

    // This applies to struct fields of reference types, where the data location is the struct's.
    Inherited,
}

impl DataLocation {
    // When calling external functions, it is irrelevant if the data location of
    // the parameters is ``calldata`` or ``memory``, the encoding of the data
    // does not change. Because of that, changing the data location when
    // overriding external functions is allowed.
    // See https://github.com/argotorg/solidity/pull/12850
    pub fn overrides_in_external_function(&self, target: Self) -> bool {
        *self == target
            || (*self == Self::Memory && target == Self::Calldata)
            || (*self == Self::Calldata && target == Self::Memory)
    }
}

impl From<&ir::StorageLocation> for DataLocation {
    fn from(value: &ir::StorageLocation) -> Self {
        match value {
            ir::StorageLocation::MemoryKeyword(_) => Self::Memory,
            ir::StorageLocation::StorageKeyword(_) => Self::Storage,
            ir::StorageLocation::CallDataKeyword(_) => Self::Calldata,
        }
    }
}

impl ImplicitlyConvertible<DataLocation> for DataLocation {
    fn implicitly_convertible_to(&self, target: Self) -> bool {
        match (self, target) {
            (from, to) if *from == to => true,
            (DataLocation::Storage | DataLocation::Calldata, DataLocation::Memory) => true,
            _ => false,
        }
    }
}

impl Type {
    /// Whether the type is a reference type: one that lives in a data
    /// location rather than directly in a word.
    pub fn is_reference_type(&self) -> bool {
        self.data_location().is_some()
    }

    pub fn data_location(&self) -> Option<DataLocation> {
        match self {
            Self::Array(ArrayType { location, .. })
            | Self::Bytes(BytesType { location })
            | Self::FixedSizeArray(FixedSizeArrayType { location, .. })
            | Self::String(StringType { location })
            | Self::Struct(StructType { location, .. }) => Some(*location),
            Self::Mapping(_) => Some(DataLocation::Storage),
            // A slice only ever wraps a calldata array (see `ArraySliceType`),
            // so its location is always calldata.
            Self::ArraySlice(_) => Some(DataLocation::Calldata),
            _ => None,
        }
    }

    pub fn is_inherited_location(&self) -> bool {
        self.data_location()
            .is_some_and(|location| location == DataLocation::Inherited)
    }

    /// This function determines whether a type can be returned directly from
    /// a getter function without any extra parameter.
    ///
    /// Arrays and mapping can't
    pub fn can_return_from_getter_directly(&self) -> bool {
        match self {
            Type::Address(_)
            | Type::Boolean
            | Type::ByteArray(_)
            | Type::Bytes(_)
            | Type::Contract(_)
            | Type::Enum(_)
            | Type::FixedPointNumber(_)
            | Type::Integer(_)
            | Type::Interface(_)
            | Type::String(_)
            | Type::Struct(_)
            | Type::UserDefinedValue(_) => true,
            Type::Function(FunctionType { call_mode, .. }) => {
                // Function types can only be returned if they're external
                call_mode.is_external()
            }

            // Can be returned, just not inside a struct
            Type::Array(_)
            | Type::ArraySlice(_)
            | Type::FixedSizeArray(_)
            | Type::Mapping(_)
            // Actually can't return from a getter
            // TODO(validation) SDR[1394]: Not sure if this is the best place for this check,
            // but it's related.
            | Type::Literal(_)
            | Type::Library(_)
            | Type::Tuple(_)
            // Meta-types are not real values and can never be returned.
            | Type::MetaType(_)
            | Type::UserMetaType(_)
            // Neither are error/event instantiations.
            | Type::Error(_)
            | Type::Event(_) => false,
        }
    }

    pub fn is_literal_number(&self) -> bool {
        matches!(
            self,
            Type::Literal(
                LiteralKind::Integer { .. }
                    | LiteralKind::HexInteger { .. }
                    | LiteralKind::Rational { .. }
            )
        )
    }

    /// For literal numeric types, return their value.
    pub fn number_value(&self) -> Option<Number> {
        match self {
            Type::Literal(kind) => Number::from_literal_kind(kind),
            _ => None,
        }
    }

    pub fn is_contract_or_interface(&self) -> bool {
        matches!(self, Type::Contract(_) | Type::Interface(_))
    }

    /// Whether this is a meta-type, ie. the type of an expression that refers
    /// to a type rather than a value (see [`Type::MetaType`] and
    /// [`Type::UserMetaType`]).
    pub(crate) fn is_meta_type(&self) -> bool {
        matches!(self, Type::MetaType(_) | Type::UserMetaType(_))
    }

    pub(crate) fn get_definition_id(&self) -> Option<NodeId> {
        match self {
            Type::Contract(ContractType { definition_id })
            | Type::Enum(EnumType { definition_id })
            | Type::Interface(InterfaceType { definition_id })
            | Type::Library(LibraryType { definition_id })
            | Type::Struct(StructType { definition_id, .. })
            | Type::UserDefinedValue(UserDefinedValueType { definition_id }) => {
                Some(*definition_id)
            }
            _ => None,
        }
    }

    /// Whether this type can appear as the element type of an array literal.
    ///
    /// TODO: This probably has a better way to resolve it, looking at the storage location
    pub(crate) fn can_be_array_element(&self) -> bool {
        !matches!(
            self,
            Type::Mapping(_) | Type::Tuple(_) | Type::MetaType(_) | Type::UserMetaType(_)
        )
    }
}
