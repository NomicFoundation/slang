use paste::paste;
use ruint::aliases::U256;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_semantic::binder;
use slang_solidity_v2_semantic::context::SemanticContext;
use slang_solidity_v2_semantic::types::{
    self, CallMode, DataLocation, FunctionTypeMutability, TypeId,
};
pub use slang_solidity_v2_semantic::types::{LiteralKind, Number};

use super::Definition;

// __SLANG_TYPE_TYPES__ keep in sync with binder types
#[derive(Clone, Copy)]
pub enum Type<'a> {
    Address(AddressType),
    Array(ArrayType<'a>),
    ArraySlice(ArraySliceType<'a>),
    Boolean(BooleanType),
    ByteArray(ByteArrayType),
    Bytes(BytesType),
    Contract(ContractType<'a>),
    Enum(EnumType<'a>),
    Error(ErrorType<'a>),
    Event(EventType<'a>),
    FixedSizeArray(FixedSizeArrayType<'a>),
    FixedPointNumber(FixedPointNumberType),
    Function(FunctionType<'a>),
    Integer(IntegerType),
    Interface(InterfaceType<'a>),
    Library(LibraryType<'a>),
    Literal(LiteralType<'a>),
    Mapping(MappingType<'a>),
    MetaType(MetaType<'a>),
    String(StringType),
    Struct(StructType<'a>),
    Tuple(TupleType<'a>),
    UserDefinedValue(UserDefinedValueType<'a>),
    UserMetaType(UserMetaType<'a>),
}

macro_rules! define_value_type_variant {
    ($type:ident) => {
        paste! {
            #[derive(Clone, Copy)]
            pub struct [<$type Type>] {
                inner: types::[<$type Type>],
            }
        }
    };
}

macro_rules! define_type_variant {
    ($type:ident) => {
        paste! {
            #[derive(Clone, Copy)]
            pub struct [<$type Type>]<'a> {
                inner: &'a types::[<$type Type>],
                semantic: &'a SemanticContext,
            }
        }
    };
}

// Variants whose accessors only read fields from the inner struct, which they
// own: a literal's mobile type is one of these, and is not in the registry.
define_value_type_variant!(Address);
define_value_type_variant!(ByteArray);
define_value_type_variant!(Bytes);
define_value_type_variant!(FixedPointNumber);
define_value_type_variant!(Integer);
define_value_type_variant!(String);

// Variants that need the semantic context to resolve nested types or
// definitions, and borrow the inner struct from its registry.
define_type_variant!(Array);
define_type_variant!(ArraySlice);
define_type_variant!(Contract);
define_type_variant!(Enum);
define_type_variant!(Error);
define_type_variant!(Event);
define_type_variant!(FixedSizeArray);
define_type_variant!(Function);
define_type_variant!(Interface);
define_type_variant!(Library);
define_type_variant!(Mapping);
define_type_variant!(Meta);
define_type_variant!(Struct);
define_type_variant!(Tuple);
define_type_variant!(UserDefinedValue);
define_type_variant!(UserMeta);

#[derive(Clone, Copy)]
pub struct LiteralType<'a> {
    kind: &'a LiteralKind,
}

#[derive(Clone, Copy)]
pub struct BooleanType;

impl<'a> Type<'a> {
    pub fn try_create_for_node_id(node_id: NodeId, semantic: &'a SemanticContext) -> Option<Self> {
        let type_id = semantic.binder().node_typing(node_id).as_type_id()?;
        Some(Self::create(type_id, semantic))
    }

    pub(crate) fn create(type_id: TypeId, semantic: &'a SemanticContext) -> Self {
        match semantic.types().get_type_by_id(type_id) {
            types::Type::Address(inner) => Self::Address(AddressType { inner: *inner }),
            types::Type::Array(inner) => Self::Array(ArrayType { inner, semantic }),
            types::Type::ArraySlice(inner) => Self::ArraySlice(ArraySliceType { inner, semantic }),
            types::Type::Boolean => Self::Boolean(BooleanType),
            types::Type::ByteArray(inner) => Self::ByteArray(ByteArrayType { inner: *inner }),
            types::Type::Bytes(inner) => Self::Bytes(BytesType { inner: *inner }),
            types::Type::Contract(inner) => Self::Contract(ContractType { inner, semantic }),
            types::Type::Enum(inner) => Self::Enum(EnumType { inner, semantic }),
            types::Type::Error(inner) => Self::Error(ErrorType { inner, semantic }),
            types::Type::Event(inner) => Self::Event(EventType { inner, semantic }),
            types::Type::FixedSizeArray(inner) => {
                Self::FixedSizeArray(FixedSizeArrayType { inner, semantic })
            }
            types::Type::FixedPointNumber(inner) => {
                Self::FixedPointNumber(FixedPointNumberType { inner: *inner })
            }
            types::Type::Function(inner) => Self::Function(FunctionType { inner, semantic }),
            types::Type::Integer(inner) => Self::Integer(IntegerType { inner: *inner }),
            types::Type::Interface(inner) => Self::Interface(InterfaceType { inner, semantic }),
            types::Type::Library(inner) => Self::Library(LibraryType { inner, semantic }),
            types::Type::Literal(kind) => Self::Literal(LiteralType { kind }),
            types::Type::Mapping(inner) => Self::Mapping(MappingType { inner, semantic }),
            types::Type::MetaType(inner) => Self::MetaType(MetaType { inner, semantic }),
            types::Type::String(inner) => Self::String(StringType { inner: *inner }),
            types::Type::Struct(inner) => Self::Struct(StructType { inner, semantic }),
            types::Type::Tuple(inner) => Self::Tuple(TupleType { inner, semantic }),
            types::Type::UserDefinedValue(inner) => {
                Self::UserDefinedValue(UserDefinedValueType { inner, semantic })
            }
            types::Type::UserMetaType(inner) => {
                Self::UserMetaType(UserMetaType { inner, semantic })
            }
        }
    }

    /// Returns the data location of this type when it has one.
    ///
    /// Container types (`Array`, `Bytes`, `FixedSizeArray`, `String`, `Struct`)
    /// carry their data location explicitly. `Mapping` is always `Storage`.
    /// All other types are value types with no associated location and return
    /// `None`.
    pub fn data_location(&self) -> Option<DataLocation> {
        match self {
            Type::Array(details) => Some(details.location()),
            // A slice inherits its underlying array's location (always calldata).
            Type::ArraySlice(details) => details.array_type().data_location(),
            Type::Bytes(details) => Some(details.location()),
            Type::FixedSizeArray(details) => Some(details.location()),
            Type::String(details) => Some(details.location()),
            Type::Struct(details) => Some(details.location()),
            Type::Mapping(_) => Some(DataLocation::Storage),
            _ => None,
        }
    }

    /// Returns `true` if this type is a Solidity reference type
    /// (`array`, `fixed-size array`, `bytes`, `string`, `mapping`, `struct`).
    pub fn is_reference_type(&self) -> bool {
        matches!(
            self,
            Type::Array(_)
                | Type::ArraySlice(_)
                | Type::FixedSizeArray(_)
                | Type::Bytes(_)
                | Type::String(_)
                | Type::Mapping(_)
                | Type::Struct(_)
        )
    }
}

impl AddressType {
    pub fn is_payable(&self) -> bool {
        self.inner.is_payable
    }
}

impl<'a> ArrayType<'a> {
    pub fn element_type(&self) -> Type<'a> {
        Type::create(self.inner.element_type, self.semantic)
    }
    pub fn location(&self) -> DataLocation {
        self.inner.location
    }
}

impl<'a> ArraySliceType<'a> {
    /// The array this is a slice of (an `Array`, `Bytes`, or `String`, always in
    /// `calldata`).
    pub fn array_type(&self) -> Type<'a> {
        Type::create(self.inner.array_type_id, self.semantic)
    }
}

impl BooleanType {}

impl ByteArrayType {
    pub fn width(&self) -> u32 {
        self.inner.width
    }
}

impl BytesType {
    pub fn location(&self) -> DataLocation {
        self.inner.location
    }
}

impl<'a> ContractType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid contract definition")
    }
}

impl<'a> EnumType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid enum definition")
    }
}

impl<'a> ErrorType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid error definition")
    }
}

impl<'a> EventType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid event definition")
    }
}

impl<'a> FixedSizeArrayType<'a> {
    pub fn element_type(&self) -> Type<'a> {
        Type::create(self.inner.element_type, self.semantic)
    }
    pub fn location(&self) -> DataLocation {
        self.inner.location
    }
    pub fn size(&self) -> U256 {
        self.inner.size
    }
}

impl FixedPointNumberType {
    pub fn is_signed(&self) -> bool {
        self.inner.is_signed
    }
    pub fn bits(&self) -> u32 {
        self.inner.bits
    }
    pub fn decimal_places(&self) -> u32 {
        self.inner.decimal_places
    }
}

impl<'a> FunctionType<'a> {
    /// The function or getter this type was declared by, if it names one.
    /// A function value that flows through an expression no longer does, eg.
    /// `cond ? f : g`.
    pub fn associated_definition(&self) -> Option<Definition<'a>> {
        self.inner.definition_id.map(|definition_id| {
            Definition::try_create(definition_id, self.semantic)
                .expect("invalid function definition")
        })
    }

    pub fn implicit_receiver_type(&self) -> Option<Type<'a>> {
        self.inner
            .implicit_receiver_type
            .map(|type_id| Type::create(type_id, self.semantic))
    }

    pub fn parameter_types(&self) -> Vec<Type<'a>> {
        self.inner
            .parameter_types
            .iter()
            .map(|type_id| Type::create(*type_id, self.semantic))
            .collect()
    }

    pub fn return_type(&self) -> Type<'a> {
        Type::create(self.inner.return_type, self.semantic)
    }

    pub fn call_mode(&self) -> CallMode {
        self.inner.call_mode
    }

    pub fn mutability(&self) -> FunctionTypeMutability {
        self.inner.mutability
    }
}

impl IntegerType {
    pub fn is_signed(&self) -> bool {
        self.inner.is_signed
    }
    pub fn bits(&self) -> u32 {
        self.inner.bits
    }
}

impl<'a> InterfaceType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid interface definition")
    }
}

impl<'a> LibraryType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid library definition")
    }
}

impl<'a> LiteralType<'a> {
    /// Returns the narrowed kind of this literal type.
    pub fn kind(&self) -> &'a LiteralKind {
        self.kind
    }

    /// Returns the non-literal mobile type this literal can flow into (e.g.,
    /// the smallest integer type that fits an integer literal, the smallest
    /// fixed-point type that fits a rational literal, or `string memory`
    /// for a string literal). Returns `None` when the literal cannot be
    /// represented (eg. integer would require more than 256 bits).
    // __SLANG_MOBILE_TYPE__ keep in sync with `LiteralKind::mobile_type`
    pub fn mobile_type(&self) -> Option<Type<'a>> {
        self.kind().mobile_type().and_then(|mobile| match mobile {
            types::Type::Integer(inner) => Some(Type::Integer(IntegerType { inner })),
            types::Type::FixedPointNumber(inner) => {
                Some(Type::FixedPointNumber(FixedPointNumberType { inner }))
            }
            types::Type::String(inner) => Some(Type::String(StringType { inner })),
            _ => None,
        })
    }
}

impl<'a> MetaType<'a> {
    /// Returns the type this is a meta-type of, eg. `uint` for the meta-type of
    /// the `uint` in `uint(x)`.
    pub fn meta_type(&self) -> Type<'a> {
        Type::create(self.inner.type_id, self.semantic)
    }
}

impl<'a> UserMetaType<'a> {
    /// Returns the user-defined type definition this meta-type refers to, eg.
    /// the contract, struct or enum named by the expression.
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid user meta-type definition")
    }
}

impl<'a> MappingType<'a> {
    pub fn key_type(&self) -> Type<'a> {
        Type::create(self.inner.key_type_id, self.semantic)
    }
    pub fn value_type(&self) -> Type<'a> {
        Type::create(self.inner.value_type_id, self.semantic)
    }
}

impl StringType {
    pub fn location(&self) -> DataLocation {
        self.inner.location
    }
}

impl<'a> StructType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid struct definition")
    }
    pub fn location(&self) -> DataLocation {
        self.inner.location
    }
}

impl<'a> TupleType<'a> {
    pub fn types(&self) -> Vec<Type<'a>> {
        self.inner
            .types
            .iter()
            .map(|type_id| Type::create(*type_id, self.semantic))
            .collect()
    }
}

impl<'a> UserDefinedValueType<'a> {
    pub fn definition(&self) -> Definition<'a> {
        Definition::try_create(self.inner.definition_id, self.semantic)
            .expect("invalid user defined value definition")
    }

    /// Returns the underlying elementary type that this UDVT wraps, or `None`
    /// if the binder did not resolve a target type (e.g., the declaration is
    /// ill-formed or references an unsupported elementary type).
    pub fn target_type(&self) -> Option<Type<'a>> {
        let binder_definition = self
            .semantic
            .binder()
            .find_definition_by_id(self.inner.definition_id)?;
        let binder::Definition::UserDefinedValueType(udvt_definition) = binder_definition else {
            unreachable!("UDVT type id should map to UDVT definition");
        };
        Some(Type::create(udvt_definition.target_type_id?, self.semantic))
    }
}
