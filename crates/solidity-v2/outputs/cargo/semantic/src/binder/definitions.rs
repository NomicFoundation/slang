use std::sync::Arc;

use ruint::aliases::U256;
use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;
use smallvec::SmallVec;

use super::ScopeId;
use crate::types::{
    ContractType, DataLocation, EnumType, InterfaceType, LibraryType, StructType, Type, TypeId,
    UserDefinedValueType,
};

//////////////////////////////////////////////////////////////////////////////
// Definitions

// __SLANG_DEFINITION_TYPES__ keep in sync with AST type
#[derive(Debug)]
pub enum Definition {
    Constant(ConstantDefinition),
    Contract(ContractDefinition),
    Enum(EnumDefinition),
    EnumMember(EnumMemberDefinition),
    Error(ErrorDefinition),
    Event(EventDefinition),
    Function(FunctionDefinition),
    Import(ImportDefinition),
    ImportedSymbol(ImportedSymbolDefinition),
    Interface(InterfaceDefinition),
    Library(LibraryDefinition),
    Modifier(ModifierDefinition),
    Parameter(ParameterDefinition),
    StateVariable(StateVariableDefinition),
    Struct(StructDefinition),
    StructMember(StructMemberDefinition),
    TypeParameter(TypeParameterDefinition),
    UserDefinedValueType(UserDefinedValueTypeDefinition),
    Variable(VariableDefinition),
    YulFunction(YulFunctionDefinition),
    YulParameter(YulParameterDefinition),
    YulVariable(YulVariableDefinition),
}

#[derive(Debug)]
pub struct ConstantDefinition {
    pub ir_node: ir::ConstantDefinition,
    // This is the scope the constant is defined in, and is used to change the
    // resolution context in the `CompileConstantEvaluator`.
    pub(crate) enclosing_scope_id: ScopeId,
}

#[derive(Debug)]
pub struct ContractDefinition {
    pub ir_node: ir::ContractDefinition,
    pub bases: Option<Vec<NodeId>>,
    pub(crate) constructor_parameters_scope_id: Option<ScopeId>,
    /// The effective base slot to use for this contract. `None` if not
    /// computed yet, or the `layout at` specifier failed to evaluate.
    pub effective_base_slot: Option<U256>,
}

#[derive(Debug)]
pub struct EnumDefinition {
    pub ir_node: ir::EnumDefinition,
}

#[derive(Debug)]
pub struct EnumMemberDefinition {
    pub ir_node: ir::Identifier,
}

#[derive(Debug)]
pub struct ErrorDefinition {
    pub ir_node: ir::ErrorDefinition,
    pub(crate) parameters_scope_id: ScopeId,
}

#[derive(Debug)]
pub struct EventDefinition {
    pub ir_node: ir::EventDefinition,
    pub(crate) parameters_scope_id: ScopeId,
}

#[derive(Debug)]
pub struct FunctionDefinition {
    pub ir_node: ir::FunctionDefinition,
    pub(crate) parameters_scope_id: ScopeId,
}

#[derive(Debug)]
pub struct ImportDefinition {
    pub ir_node: ir::PathImport,
    pub resolved_file_id: Option<FileId>,
}

/// The declarations an imported symbol resolves to, empty when it resolves to
/// none. Stored inline: all but an imported overload set names a single
/// declaration, and this is held on every imported symbol, so spilling to the
/// heap for the common case would cost more than it saves.
pub(crate) type ResolvedDefinitions = SmallVec<[NodeId; 1]>;

#[derive(Debug)]
pub struct ImportedSymbolDefinition {
    pub ir_node: ir::ImportDeconstructionSymbol,
    pub symbol: String,
    pub resolved_file_id: Option<FileId>,
    /// The declarations this symbol ultimately names, with any intermediate
    /// imports already followed, in resolution order. Empty until
    /// `precompute_imported_symbol_definitions` runs at the end of
    /// `p1_collect_definitions`, and also afterwards when the symbol resolves
    /// to nothing (the import path didn't name a file, the imported file
    /// doesn't declare the symbol, or the chain of imports closes a cycle).
    pub(crate) resolved_definitions: ResolvedDefinitions,
}

#[derive(Debug)]
pub struct InterfaceDefinition {
    pub ir_node: ir::InterfaceDefinition,
    pub bases: Option<Vec<NodeId>>,
}

#[derive(Debug)]
pub struct LibraryDefinition {
    pub ir_node: ir::LibraryDefinition,
}

#[derive(Debug)]
pub struct ModifierDefinition {
    pub ir_node: ir::ModifierDefinition,
    pub(crate) parameters_scope_id: ScopeId,
}

#[derive(Debug)]
pub struct ParameterDefinition {
    pub ir_node: ir::Parameter,
}

#[derive(Debug)]
pub struct StateVariableDefinition {
    pub ir_node: ir::StateVariableDefinition,
    /// The generated getter. Only a public variable has one, and only once
    /// its type can be computed.
    pub getter: Option<StateVariableGetter>,
    // This is the scope the variable is defined in, and is used to change the
    // resolution context in the `CompileConstantEvaluator`.
    pub(crate) enclosing_scope_id: ScopeId,
}

impl StateVariableDefinition {
    pub fn getter_type_id(&self) -> Option<TypeId> {
        self.getter.as_ref().map(|getter| getter.type_id)
    }
}

/// The getter generated for a public state variable.
#[derive(Debug)]
pub struct StateVariableGetter {
    /// The getter's function type.
    pub type_id: TypeId,
    /// The getter's inputs, one per mapping key or array index, in nesting
    /// order.
    pub(crate) parameters_scope_id: ScopeId,
    /// The getter's outputs, matching its return type: one per returned struct
    /// member, or the single returned value. Never empty.
    pub return_parameters: Vec<super::scopes::ParameterSlot>,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RecursionKind {
    NonRecursive,
    ByFunctionType,
    ByReference,
    ByValue,
}

#[derive(Debug)]
pub struct StructDefinition {
    pub ir_node: ir::StructDefinition,
    pub recursive: Option<RecursionKind>,
    /// Whether the struct has a fixed size: it holds no dynamically-sized
    /// array, `bytes` or `string`, in a member or nested in a member's struct or
    /// fixed-size array type. False until p3.
    pub(crate) is_fixed_size: bool,
    /// The structs held by value (directly or through fixed-size arrays), in
    /// member declaration order. Empty until p3.
    pub(crate) by_value_dependencies: Box<[NodeId]>,
    /// Whether the struct holds a mapping, in a member or nested in a member's
    /// struct or array type, which makes it usable only in storage. False until
    /// p3.
    pub(crate) contains_mapping: bool,
}

#[derive(Debug)]
pub struct StructMemberDefinition {
    pub ir_node: ir::StructMember,
}

#[derive(Debug)]
pub struct TypeParameterDefinition {
    pub ir_node: ir::Parameter,
}

#[derive(Debug)]
pub struct UserDefinedValueTypeDefinition {
    pub ir_node: ir::UserDefinedValueTypeDefinition,
    pub target_type_id: Option<TypeId>,
}

#[derive(Debug)]
pub struct VariableDefinition {
    pub ir_node: ir::VariableDeclaration,
}

#[derive(Debug)]
pub struct YulFunctionDefinition {
    pub ir_node: ir::YulFunctionDefinition,
}

#[derive(Debug)]
pub struct YulParameterDefinition {
    pub ir_node: ir::Identifier,
}

#[derive(Debug)]
pub struct YulVariableDefinition {
    pub ir_node: ir::Identifier,
}

impl Definition {
    pub fn node_id(&self) -> NodeId {
        match self {
            Self::Constant(constant_definition) => constant_definition.ir_node.id(),
            Self::Contract(contract_definition) => contract_definition.ir_node.id(),
            Self::Enum(enum_definition) => enum_definition.ir_node.id(),
            Self::EnumMember(enum_member_definition) => enum_member_definition.ir_node.id(),
            Self::Error(error_definition) => error_definition.ir_node.id(),
            Self::Event(event_definition) => event_definition.ir_node.id(),
            Self::Function(function_definition) => function_definition.ir_node.id(),
            Self::Import(import_definition) => import_definition.ir_node.id(),
            Self::ImportedSymbol(imported_symbol_definition) => {
                imported_symbol_definition.ir_node.id()
            }
            Self::Interface(interface_definition) => interface_definition.ir_node.id(),
            Self::Library(library_definition) => library_definition.ir_node.id(),
            Self::Modifier(modifier_definition) => modifier_definition.ir_node.id(),
            Self::Parameter(parameter_definition) => parameter_definition.ir_node.id(),
            Self::StateVariable(state_variable_definition) => {
                state_variable_definition.ir_node.id()
            }
            Self::Struct(struct_definition) => struct_definition.ir_node.id(),
            Self::StructMember(struct_member_definition) => struct_member_definition.ir_node.id(),
            Self::TypeParameter(parameter_definition) => parameter_definition.ir_node.id(),
            Self::UserDefinedValueType(udvt_definition) => udvt_definition.ir_node.id(),
            Self::Variable(variable_definition) => variable_definition.ir_node.id(),
            Self::YulFunction(function_definition) => function_definition.ir_node.id(),
            Self::YulParameter(parameter_definition) => parameter_definition.ir_node.id(),
            Self::YulVariable(variable_definition) => variable_definition.ir_node.id(),
        }
    }

    pub fn identifier(&self) -> &ir::Identifier {
        match self {
            Self::Constant(constant_definition) => &constant_definition.ir_node.name,
            Self::Contract(contract_definition) => &contract_definition.ir_node.name,
            Self::Enum(enum_definition) => &enum_definition.ir_node.name,
            Self::EnumMember(enum_member_definition) => &enum_member_definition.ir_node,
            Self::Error(error_definition) => &error_definition.ir_node.name,
            Self::Event(event_definition) => &event_definition.ir_node.name,
            Self::Function(function_definition) => {
                // Function definitions are only created for *named* functions
                function_definition.ir_node.name.as_ref().unwrap()
            }
            Self::Import(import_definition) => {
                // Definitions are created only for aliased imports
                import_definition.ir_node.alias.as_ref().unwrap()
            }
            Self::ImportedSymbol(symbol_definition) => {
                // This is the "local" identifier for the imported symbol, ie. the alias
                symbol_definition
                    .ir_node
                    .alias
                    .as_ref()
                    .unwrap_or(&symbol_definition.ir_node.name)
            }
            Self::Interface(interface_definition) => &interface_definition.ir_node.name,
            Self::Library(library_definition) => &library_definition.ir_node.name,
            Self::Modifier(modifier_definition) => &modifier_definition.ir_node.name,
            Self::Parameter(parameter_definition) => {
                // Definitions are created only for named parameters
                parameter_definition.ir_node.name.as_ref().unwrap()
            }
            Self::StateVariable(state_variable_definition) => {
                &state_variable_definition.ir_node.name
            }
            Self::Struct(struct_definition) => &struct_definition.ir_node.name,
            Self::StructMember(struct_member_definition) => &struct_member_definition.ir_node.name,
            Self::TypeParameter(parameter_definition) => {
                // Definitions are created only for named type parameters
                parameter_definition.ir_node.name.as_ref().unwrap()
            }
            Self::UserDefinedValueType(udvt_definition) => &udvt_definition.ir_node.name,
            Self::Variable(variable_definition) => &variable_definition.ir_node.name,
            Self::YulFunction(function_definition) => &function_definition.ir_node.name,
            Self::YulParameter(parameter_definition) => &parameter_definition.ir_node,
            Self::YulVariable(variable_definition) => &variable_definition.ir_node,
        }
    }

    /// Whether this is a Yul definition (function/parameter/variable declared
    /// inside an `assembly` block) as opposed to a Solidity definition.
    pub(crate) fn is_yul(&self) -> bool {
        matches!(
            self,
            Self::YulFunction(_) | Self::YulParameter(_) | Self::YulVariable(_)
        )
    }

    /// Whether this is a Yul function definition. Unlike other Yul definitions,
    /// a Yul function may shadow any enclosing Solidity declaration.
    pub(crate) fn is_yul_function(&self) -> bool {
        matches!(self, Self::YulFunction(_))
    }

    /// Whether calling the name of this definition converts its argument to
    /// the type it declares, eg. `MyEnum(1)` or `C(addr)`. A struct name is
    /// called to construct one instead, and an error or event to instantiate
    /// it.
    pub(crate) fn is_type_conversion_target(&self) -> bool {
        matches!(
            self,
            Self::Contract(_)
                | Self::Interface(_)
                | Self::Library(_)
                | Self::Enum(_)
                | Self::UserDefinedValueType(_)
        )
    }

    /// Whether this is a function declared with a body.
    pub(crate) fn is_implemented_function(&self) -> bool {
        matches!(
            self,
            Self::Function(function_definition) if function_definition.ir_node.body.is_some()
        )
    }

    /// Whether this is a kind of contract member that can be named in an
    /// expression, like `C.f.selector` or `C.S(...)`: any but a modifier.
    pub(crate) fn is_contract_member_usable_in_expression(&self) -> bool {
        matches!(
            self,
            Self::Constant(_)
                | Self::Enum(_)
                | Self::Error(_)
                | Self::Event(_)
                | Self::Function(_)
                | Self::StateVariable(_)
                | Self::Struct(_)
                | Self::UserDefinedValueType(_)
        )
    }

    /// Whether this is a function, state variable or constant declared
    /// `private`.
    pub(crate) fn is_private(&self) -> bool {
        match self {
            Self::Function(function_definition) => matches!(
                function_definition.ir_node.attributes.visibility,
                ir::FunctionVisibility::Private
            ),
            Self::StateVariable(variable_definition) => matches!(
                variable_definition.ir_node.attributes.visibility,
                ir::StateVariableVisibility::Private
            ),
            Self::Constant(constant_definition) => matches!(
                constant_definition.ir_node.visibility,
                Some(ir::StateVariableVisibility::Private)
            ),
            _ => false,
        }
    }

    pub(crate) fn is_private_or_internally_visible(&self) -> bool {
        if let Self::Function(function_definition) = self {
            !matches!(
                function_definition.ir_node.attributes.visibility,
                ir::FunctionVisibility::External
            )
        } else {
            true
        }
    }

    pub(crate) fn is_internally_visible(&self) -> bool {
        match self {
            Self::Function(function_definition) => {
                matches!(
                    function_definition.ir_node.attributes.visibility,
                    ir::FunctionVisibility::Internal | ir::FunctionVisibility::Public
                )
            }
            Self::StateVariable(variable_definition) => !matches!(
                variable_definition.ir_node.attributes.visibility,
                ir::StateVariableVisibility::Private
            ),
            // A `private` constant isn't visible to derived contracts; one
            // without an explicit visibility (or a file-level constant, which
            // can't specify one) defaults to internally visible.
            Self::Constant(constant_definition) => !matches!(
                constant_definition.ir_node.visibility,
                Some(ir::StateVariableVisibility::Private)
            ),
            _ => true,
        }
    }

    pub(crate) fn is_externally_visible(&self) -> bool {
        match self {
            Self::Function(function_definition) => {
                function_definition.ir_node.is_externally_visible()
            }
            // From outside the contract a state variable can only be reached
            // through its getter, so a public one is not visible if its getter
            // couldn't be computed.
            Self::StateVariable(variable_definition) => {
                matches!(
                    variable_definition.ir_node.attributes.visibility,
                    ir::StateVariableVisibility::Public
                ) && variable_definition.getter.is_some()
            }
            _ => true,
        }
    }

    /// The value expression of a constant, in either constant shape: a
    /// `ConstantDefinition`, or a `public` `constant` state variable. Returns
    /// `None` for non-constants, and for a constant declared without a value.
    pub(crate) fn as_constant_value(&self) -> Option<&ir::Expression> {
        match self {
            Self::Constant(constant_definition) => constant_definition.ir_node.value.as_ref(),
            Self::StateVariable(variable_definition)
                if matches!(
                    variable_definition.ir_node.attributes.mutability,
                    ir::StateVariableMutability::Constant
                ) =>
            {
                variable_definition.ir_node.value.as_ref()
            }
            _ => None,
        }
    }

    /// Whether `self` is allowed to share a name with `other` in the same
    /// scope. Only same-kind overloadable definitions may coexist: functions
    /// overload other functions, and events overload other events.
    pub(crate) fn overloads_with(&self, other: &Definition) -> bool {
        matches!(
            (self, other),
            (Self::Function(_), Self::Function(_)) | (Self::Event(_), Self::Event(_))
        )
    }

    pub(crate) fn new_constant(
        ir_node: &ir::ConstantDefinition,
        enclosing_scope_id: ScopeId,
    ) -> Self {
        // for constants we store the scope_id where it's defined to use for
        // evaluation of compile-time constants (eg. fixed arrays size)
        Self::Constant(ConstantDefinition {
            ir_node: Arc::clone(ir_node),
            enclosing_scope_id,
        })
    }

    pub(crate) fn new_contract(ir_node: &ir::ContractDefinition) -> Self {
        Self::Contract(ContractDefinition {
            ir_node: Arc::clone(ir_node),
            bases: None,
            constructor_parameters_scope_id: None,
            effective_base_slot: None,
        })
    }

    pub(crate) fn new_enum(ir_node: &ir::EnumDefinition) -> Self {
        Self::Enum(EnumDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_enum_member(ir_node: &ir::Identifier) -> Self {
        Self::EnumMember(EnumMemberDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_error(ir_node: &ir::ErrorDefinition, parameters_scope_id: ScopeId) -> Self {
        Self::Error(ErrorDefinition {
            ir_node: Arc::clone(ir_node),
            parameters_scope_id,
        })
    }

    pub(crate) fn new_event(ir_node: &ir::EventDefinition, parameters_scope_id: ScopeId) -> Self {
        Self::Event(EventDefinition {
            ir_node: Arc::clone(ir_node),
            parameters_scope_id,
        })
    }

    pub(crate) fn new_function(
        ir_node: &ir::FunctionDefinition,
        parameters_scope_id: ScopeId,
    ) -> Self {
        assert!(
            ir_node.name.is_some(),
            "Cannot create a definition for an unnamed function"
        );
        assert!(
            matches!(ir_node.kind, ir::FunctionKind::Regular),
            "Cannot create definition for special function"
        );
        Self::Function(FunctionDefinition {
            ir_node: Arc::clone(ir_node),
            parameters_scope_id,
        })
    }

    pub(crate) fn new_import(ir_node: &ir::PathImport, resolved_file_id: Option<FileId>) -> Self {
        assert!(
            ir_node.alias.is_some(),
            "Definition can only be created for aliased imports"
        );

        Self::Import(ImportDefinition {
            ir_node: Arc::clone(ir_node),
            resolved_file_id,
        })
    }

    pub(crate) fn new_imported_symbol(
        ir_node: &ir::ImportDeconstructionSymbol,
        symbol: String,
        resolved_file_id: Option<FileId>,
    ) -> Self {
        Self::ImportedSymbol(ImportedSymbolDefinition {
            ir_node: Arc::clone(ir_node),
            symbol,
            resolved_file_id,
            resolved_definitions: ResolvedDefinitions::new(),
        })
    }

    pub(crate) fn new_interface(ir_node: &ir::InterfaceDefinition) -> Self {
        Self::Interface(InterfaceDefinition {
            ir_node: Arc::clone(ir_node),
            bases: None,
        })
    }

    pub(crate) fn new_library(ir_node: &ir::LibraryDefinition) -> Self {
        Self::Library(LibraryDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_modifier(
        ir_node: &ir::ModifierDefinition,
        parameters_scope_id: ScopeId,
    ) -> Self {
        Self::Modifier(ModifierDefinition {
            ir_node: Arc::clone(ir_node),
            parameters_scope_id,
        })
    }

    pub(crate) fn new_parameter(ir_node: &ir::Parameter) -> Self {
        assert!(
            ir_node.name.is_some(),
            "Parameter definition must have a name"
        );
        Self::Parameter(ParameterDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_state_variable(
        ir_node: &ir::StateVariableDefinition,
        enclosing_scope_id: ScopeId,
    ) -> Self {
        Self::StateVariable(StateVariableDefinition {
            ir_node: Arc::clone(ir_node),
            getter: None,
            enclosing_scope_id,
        })
    }

    pub(crate) fn new_struct(ir_node: &ir::StructDefinition) -> Self {
        Self::Struct(StructDefinition {
            ir_node: Arc::clone(ir_node),
            recursive: None,
            is_fixed_size: false,
            by_value_dependencies: Box::default(),
            contains_mapping: false,
        })
    }

    pub(crate) fn new_struct_member(ir_node: &ir::StructMember) -> Self {
        Self::StructMember(StructMemberDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_type_parameter(ir_node: &ir::Parameter) -> Self {
        assert!(
            ir_node.name.is_some(),
            "Cannot create definition for nameless parameter"
        );
        Self::TypeParameter(TypeParameterDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_user_defined_value_type(
        ir_node: &ir::UserDefinedValueTypeDefinition,
    ) -> Self {
        Self::UserDefinedValueType(UserDefinedValueTypeDefinition {
            ir_node: Arc::clone(ir_node),
            target_type_id: None,
        })
    }

    pub(crate) fn new_variable(ir_node: &ir::VariableDeclaration) -> Self {
        Self::Variable(VariableDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_yul_function(ir_node: &ir::YulFunctionDefinition) -> Self {
        Self::YulFunction(YulFunctionDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_yul_parameter(ir_node: &ir::Identifier) -> Self {
        Self::YulParameter(YulParameterDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }

    pub(crate) fn new_yul_variable(ir_node: &ir::Identifier) -> Self {
        Self::YulVariable(YulVariableDefinition {
            ir_node: Arc::clone(ir_node),
        })
    }
}

impl TryFrom<&Definition> for Type {
    type Error = ();

    // `Self::Error` is now ambiguous, so the `Result` is denoted with the actual type `()`
    fn try_from(definition: &Definition) -> Result<Self, ()> {
        let definition_id = definition.node_id();
        match definition {
            Definition::Contract(_) => Ok(Type::Contract(ContractType { definition_id })),
            Definition::Enum(_) => Ok(Type::Enum(EnumType { definition_id })),
            Definition::Interface(_) => Ok(Type::Interface(InterfaceType { definition_id })),
            Definition::Library(_) => Ok(Type::Library(LibraryType { definition_id })),
            Definition::Struct(_) => Ok(Type::Struct(StructType {
                definition_id,
                location: DataLocation::Memory,
            })),
            Definition::UserDefinedValueType(_) => {
                Ok(Type::UserDefinedValue(UserDefinedValueType {
                    definition_id,
                }))
            }
            _ => Err(()),
        }
    }
}
