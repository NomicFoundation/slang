use std::ops::Range;
use std::sync::Arc;

use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::resolution::{
    AmbiguousReference, ContractNotBase, DeclarationKind, IdentifierNotError, IdentifierNotEvent,
    IdentifierNotFound, IdentifierNotModifier, IdentifierNotModifierOrBase, IdentifierNotNamespace,
    IdentifierNotTypeName, ModifierNotInContractHierarchy, NamespaceMemberNotFound,
    OverrideNotAContract, UsingClauseFunctionNotFreeOrLibrary, UsingClauseNotFunction,
    UsingClauseNotLibrary,
};
use slang_solidity_v2_common::diagnostics::kinds::semantic::OverridableKind;
use slang_solidity_v2_common::diagnostics::kinds::type_system::InvalidBase;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;

use crate::binder::{Binder, Definition, DefinitionIds, Reference, Resolution, ScopeId, Typing};
use crate::types::{FunctionType, Type, TypeId, TypeRegistry};

/// What an `IdentifierPath` is written to name. Lookup never filters by kind:
/// the nearest declaration wins, whatever its kind. The context picks how the
/// identifiers after the first are looked up, then decides whether the
/// declaration the path ends at is acceptable.
#[derive(Clone, Copy)]
pub(crate) enum IdentifierPathContext {
    /// A type name: a contract, interface, struct, enum or user-defined value
    /// type.
    Type,
    /// The type of a `type(...)` expression, which may also name a library.
    TypeExpression,
    /// A base in an inheritance list.
    Base,
    /// An entry of an `override` list.
    Override,
    /// A modifier invocation in the header of a function of `contract_id`,
    /// if any: a modifier of its hierarchy or, on its constructor, a base
    /// whose constructor is invoked.
    ModifierInvocation {
        contract_id: Option<NodeId>,
        is_constructor: bool,
    },
    /// The library of a `using L for` directive.
    UsingLibrary,
    /// A function of a `using {f} for` directive.
    UsingFunction,
    /// The event of an `emit`.
    Event,
    /// The error of a `revert`.
    Error,
}

impl IdentifierPathContext {
    /// How an identifier after the first is looked up in the namespace the
    /// previous one names. An event or error is named as a member of a type
    /// name used as a value, like `C.E` in an expression.
    fn member_resolver(self) -> fn(&Binder, ScopeId, &str) -> Resolution {
        match self {
            Self::Event | Self::Error => Binder::resolve_in_scope_as_expression_member,
            Self::Type
            | Self::TypeExpression
            | Self::Base
            | Self::Override
            | Self::ModifierInvocation { .. }
            | Self::UsingLibrary
            | Self::UsingFunction => Binder::resolve_in_scope_as_namespace,
        }
    }

    /// Whether the path may end at an overload set, which is narrowed to one
    /// declaration after resolution: any overloads of an event, by the
    /// arguments of the `emit`, and the overrides of a virtual modifier, by
    /// the contract it runs in. Every declaration of the set is still checked
    /// for its kind.
    fn accepts_overload_set(self, set_kind: OverloadSetKind) -> bool {
        match self {
            Self::Event => true,
            Self::ModifierInvocation { .. } => matches!(set_kind, OverloadSetKind::Modifier),
            Self::Type
            | Self::TypeExpression
            | Self::Base
            | Self::Override
            | Self::UsingLibrary
            | Self::UsingFunction
            | Self::Error => false,
        }
    }

    /// Checks a single declaration the path ends at.
    fn check_definition(
        self,
        binder: &Binder,
        definition_id: NodeId,
    ) -> Result<(), DiagnosticKind> {
        let definition = binder
            .find_definition_by_id(definition_id)
            .expect("a resolution names a registered definition");
        let found = diagnostic_declaration_kind(definition);
        match self {
            Self::Type => match definition {
                Definition::Contract(_)
                | Definition::Interface(_)
                | Definition::Struct(_)
                | Definition::Enum(_)
                | Definition::UserDefinedValueType(_) => Ok(()),
                _ => Err(IdentifierNotTypeName { found }.into()),
            },
            Self::TypeExpression => match definition {
                Definition::Library(_) => Ok(()),
                _ => Self::Type.check_definition(binder, definition_id),
            },
            Self::Base => match definition {
                Definition::Contract(_) | Definition::Interface(_) => Ok(()),
                _ => Err(InvalidBase.into()),
            },
            Self::Override => match definition {
                Definition::Contract(_) | Definition::Interface(_) => Ok(()),
                _ => Err(OverrideNotAContract.into()),
            },
            Self::UsingLibrary => match definition {
                Definition::Library(_) => Ok(()),
                _ => Err(UsingClauseNotLibrary { found }.into()),
            },
            Self::UsingFunction => match definition {
                Definition::Function(_) if is_free_or_library_function(binder, definition_id) => {
                    Ok(())
                }
                Definition::Function(_) => Err(UsingClauseFunctionNotFreeOrLibrary.into()),
                _ => Err(UsingClauseNotFunction { found }.into()),
            },
            Self::ModifierInvocation {
                contract_id,
                is_constructor,
            } => match definition {
                // A free function cannot have modifiers at all, which is
                // reported on its own.
                Definition::Modifier(_) => match contract_id {
                    Some(contract_id)
                        if !definition_is_in_hierarchy_of_contract(
                            binder,
                            definition_id,
                            contract_id,
                        ) =>
                    {
                        Err(ModifierNotInContractHierarchy.into())
                    }
                    _ => Ok(()),
                },
                Definition::Contract(_) | Definition::Interface(_) if is_constructor => {
                    match contract_id {
                        Some(contract_id)
                            if !definition_is_base_of_contract(
                                binder,
                                definition_id,
                                contract_id,
                            ) =>
                        {
                            let contract = binder
                                .find_definition_by_id(contract_id)
                                .expect("a constructor's contract is a registered definition");
                            Err(ContractNotBase {
                                name: definition.identifier().unparse().to_owned(),
                                contract_name: contract.identifier().unparse().to_owned(),
                            }
                            .into())
                        }
                        _ => Ok(()),
                    }
                }
                _ if is_constructor => Err(IdentifierNotModifierOrBase { found }.into()),
                _ => Err(IdentifierNotModifier { found }.into()),
            },
            Self::Event => match definition {
                Definition::Event(_) => Ok(()),
                _ => Err(IdentifierNotEvent { found }.into()),
            },
            Self::Error => match definition {
                Definition::Error(_) => Ok(()),
                _ => Err(IdentifierNotError { found }.into()),
            },
        }
    }
}

/// The kind of `definition`, which an identifier path names.
fn diagnostic_declaration_kind(definition: &Definition) -> DeclarationKind {
    match definition {
        Definition::Contract(_) => DeclarationKind::Contract,
        Definition::Interface(_) => DeclarationKind::Interface,
        Definition::Library(_) => DeclarationKind::Library,
        Definition::Struct(_) => DeclarationKind::Struct,
        Definition::Enum(_) => DeclarationKind::Enum,
        Definition::EnumMember(_) => DeclarationKind::EnumMember,
        Definition::UserDefinedValueType(_) => DeclarationKind::UserDefinedValueType,
        Definition::Function(_) => DeclarationKind::Function,
        Definition::Modifier(_) => DeclarationKind::Modifier,
        Definition::Event(_) => DeclarationKind::Event,
        Definition::Error(_) => DeclarationKind::Error,
        Definition::StateVariable(_) => DeclarationKind::StateVariable,
        Definition::Constant(_) => DeclarationKind::Constant,
        Definition::Variable(_) => DeclarationKind::LocalVariable,
        Definition::Parameter(_) => DeclarationKind::Parameter,
        Definition::Import(_) => DeclarationKind::ImportAlias,
        Definition::ImportedSymbol(_) => {
            unreachable!("an identifier path follows symbol aliases")
        }
        // A struct is not a namespace a path can continue through (see
        // `find_definition_namespace_scope_id`), and no pass enters a struct's
        // scope as a lexical scope, so neither a qualified nor a first
        // identifier finds its members. Likewise, the parameters of a function
        // type and Yul declarations live in scopes that paths never search.
        Definition::StructMember(_)
        | Definition::TypeParameter(_)
        | Definition::YulFunction(_)
        | Definition::YulParameter(_)
        | Definition::YulVariable(_) => {
            unreachable!(
                "an identifier path cannot name a struct member, a function type's parameter or a Yul declaration"
            )
        }
    }
}

/// Whether the function `definition_id` is free, ie. has no enclosing
/// definition, or is declared in a library.
fn is_free_or_library_function(binder: &Binder, definition_id: NodeId) -> bool {
    binder
        .enclosing_definition_node_id(definition_id)
        .is_none_or(|enclosing_id| {
            matches!(
                binder.find_definition_by_id(enclosing_id),
                Some(Definition::Library(_))
            )
        })
}

/// Whether `base_id` is one of the bases of `contract_id`. A contract whose
/// bases failed to linearise is reported on its own, so anything may be one of
/// its bases.
fn definition_is_base_of_contract(binder: &Binder, base_id: NodeId, contract_id: NodeId) -> bool {
    let bases = binder.get_linearised_bases(contract_id);
    bases.is_empty() || bases.iter().skip(1).any(|base| *base == base_id)
}

/// Whether the member `member_id` is declared in `contract_id` or in one of its
/// bases. A library has no bases. A contract whose bases failed to linearise
/// is reported on its own, so any member may be in its hierarchy.
fn definition_is_in_hierarchy_of_contract(
    binder: &Binder,
    member_id: NodeId,
    contract_id: NodeId,
) -> bool {
    let Some(owner_id) = binder.enclosing_definition_node_id(member_id) else {
        return false;
    };
    let bases = binder.get_linearised_bases(contract_id);
    owner_id == contract_id || bases.is_empty() || bases.contains(&owner_id)
}

/// Why an `IdentifierPath` resolution stops at one of its identifiers.
enum IdentifierPathStop {
    /// It is reported on its own: a redeclaration where it is declared, and
    /// an import of a file that could not be resolved where it is imported.
    ReportedElsewhere,
    /// It is reported here: it does not name a single declaration, names one
    /// without the members the path goes on to, or, as the last identifier,
    /// names a declaration of a kind the context cannot take.
    Report(DiagnosticKind),
}

/// The first identifier of an `IdentifierPath` that does not name a
/// declaration the path can use, with the diagnostic to report for it.
struct IdentifierPathFailure {
    index: usize,
    kind: DiagnosticKind,
}

/// The outcome of resolving an `IdentifierPath`.
pub(crate) struct IdentifierPathResolution {
    /// The resolution of the last identifier, with symbol aliases followed:
    /// a single declaration, or an overload set the context accepts, to be
    /// narrowed after resolution. Unresolved when the path fails.
    pub(crate) resolution: Resolution,
    failure: Option<IdentifierPathFailure>,
}

impl IdentifierPathResolution {
    /// The identifier that failed to resolve, with the diagnostic to report
    /// for it.
    pub(crate) fn diagnostic<'a>(
        &self,
        identifier_path: &'a ir::IdentifierPath,
    ) -> Option<(&'a ir::Identifier, DiagnosticKind)> {
        self.failure
            .as_ref()
            .map(|failure| (&identifier_path[failure.index], failure.kind.clone()))
    }
}

/// The diagnostic for the identifier at `index` of `identifier_path` not being
/// provided by the identifiers before it.
pub(crate) fn namespace_member_not_found(
    identifier_path: &ir::IdentifierPath,
    index: usize,
) -> NamespaceMemberNotFound {
    NamespaceMemberNotFound {
        name: identifier_path[index].unparse().to_owned(),
        namespace: identifier_path[..index]
            .iter()
            .map(|qualifier| qualifier.unparse())
            .collect::<Vec<_>>()
            .join("."),
    }
}

/// Resolves an `IdentifierPath` written in `context`, starting from the given
/// scope, and creates `Reference`s for all its elements. The first identifier
/// is looked up lexically, and each later one as a member of the namespace
/// (contract, interface, library or import) the previous one names, in the
/// way the context resolves members. Lookup never filters by kind: the
/// context only judges what the last identifier names.
///
/// The path stops at the first identifier that does not name a declaration it
/// can use, which is reported unless it is reported on its own.
pub(crate) fn resolve_identifier_path(
    binder: &mut Binder,
    identifier_path: &ir::IdentifierPath,
    starting_scope_id: ScopeId,
    context: IdentifierPathContext,
) -> IdentifierPathResolution {
    match resolve_identifier_path_internal(binder, identifier_path, starting_scope_id, context) {
        Ok(resolution) => IdentifierPathResolution {
            resolution,
            failure: None,
        },
        Err((index, stop)) => {
            // The path names nothing from the identifier it stops at onwards.
            // TODO: keep what that identifier names for tooling, while still
            // treating it as unresolved for the analysis.
            binder.fixup_reference(identifier_path[index].id(), Resolution::Unresolved);
            for identifier in &identifier_path[index + 1..] {
                binder.insert_reference(Reference::new(
                    Arc::clone(identifier),
                    Resolution::Unresolved,
                ));
            }
            let failure = match stop {
                IdentifierPathStop::ReportedElsewhere => None,
                IdentifierPathStop::Report(kind) => Some(IdentifierPathFailure { index, kind }),
            };
            IdentifierPathResolution {
                resolution: Resolution::Unresolved,
                failure,
            }
        }
    }
}

/// Resolves the identifiers of the path in order, returning what the last one
/// names, or else the index of the identifier the path stops at, and why.
fn resolve_identifier_path_internal(
    binder: &mut Binder,
    identifier_path: &ir::IdentifierPath,
    starting_scope_id: ScopeId,
    context: IdentifierPathContext,
) -> Result<Resolution, (usize, IdentifierPathStop)> {
    let resolve_member = context.member_resolver();
    let last_index = identifier_path.len() - 1;

    let mut scope_id = starting_scope_id;
    for index in 0..last_index {
        let stop_at = |stop: IdentifierPathStop| (index, stop);
        let resolution = resolve_identifier_path_component(
            binder,
            identifier_path,
            index,
            scope_id,
            resolve_member,
        )
        .map_err(stop_at)?;
        scope_id = find_resolved_qualifier_scope_id(binder, &identifier_path[index], &resolution)
            .map_err(stop_at)?;
    }

    let stop_at = |stop: IdentifierPathStop| (last_index, stop);
    let resolution = resolve_identifier_path_component(
        binder,
        identifier_path,
        last_index,
        scope_id,
        resolve_member,
    )
    .map_err(stop_at)?;
    check_identifier_path_last_component(
        binder,
        context,
        &identifier_path[last_index],
        &resolution,
    )
    .map_err(stop_at)?;
    Ok(resolution)
}

/// Looks up the identifier at `index` in `scope_id`: lexically for the first
/// one, and with `resolve_member` for a later one. Records the reference to
/// what it finds, and returns that with symbol aliases followed.
fn resolve_identifier_path_component(
    binder: &mut Binder,
    identifier_path: &ir::IdentifierPath,
    index: usize,
    scope_id: ScopeId,
    resolve_member: fn(&Binder, ScopeId, &str) -> Resolution,
) -> Result<Resolution, IdentifierPathStop> {
    let identifier = &identifier_path[index];
    let symbol = identifier.unparse();
    let found = if index == 0 {
        binder.resolve_in_scope(scope_id, symbol)
    } else {
        resolve_member(binder, scope_id, symbol)
    };
    binder.insert_reference(Reference::new(Arc::clone(identifier), found.clone()));

    // An alias leading nowhere is reported where it is imported, so
    // unresolution is judged before following aliases.
    match found {
        Resolution::Unresolved if index == 0 => {
            Err(IdentifierPathStop::Report(IdentifierNotFound.into()))
        }
        Resolution::Unresolved => Err(IdentifierPathStop::Report(
            namespace_member_not_found(identifier_path, index).into(),
        )),
        found => Ok(binder.follow_symbol_aliases(found)),
    }
}

/// The scope a qualifier names, to look the next identifier up in, or else
/// why the path stops at it.
fn find_resolved_qualifier_scope_id(
    binder: &Binder,
    qualifier: &ir::Identifier,
    resolution: &Resolution,
) -> Result<ScopeId, IdentifierPathStop> {
    match resolution {
        Resolution::Definition(definition_id) => {
            find_definition_namespace_scope_id(binder, *definition_id).ok_or_else(|| {
                if is_unresolved_import(binder, *definition_id) {
                    IdentifierPathStop::ReportedElsewhere
                } else {
                    IdentifierPathStop::Report(
                        IdentifierNotNamespace {
                            name: qualifier.unparse().to_owned(),
                        }
                        .into(),
                    )
                }
            })
        }
        Resolution::Ambiguous(definition_ids) => {
            Err(if overload_set_kind(binder, definition_ids).is_some() {
                IdentifierPathStop::Report(ambiguous_reference(qualifier))
            } else {
                // Declarations of different kinds sharing a name are a redeclaration,
                // which is reported where they are declared.
                IdentifierPathStop::ReportedElsewhere
            })
        }
        // An alias leading nowhere is reported where it is imported. A
        // built-in has no members a path can name, and is not reachable from
        // where paths resolve.
        Resolution::Unresolved | Resolution::BuiltIn(_) => {
            Err(IdentifierPathStop::ReportedElsewhere)
        }
    }
}

/// Checks that the context can take what the last identifier names, or else
/// returns why the path stops at it.
fn check_identifier_path_last_component(
    binder: &Binder,
    context: IdentifierPathContext,
    identifier: &ir::Identifier,
    resolution: &Resolution,
) -> Result<(), IdentifierPathStop> {
    let kind_check = match resolution {
        Resolution::Definition(definition_id) => {
            if is_unresolved_import(binder, *definition_id) {
                return Err(IdentifierPathStop::ReportedElsewhere);
            }
            context.check_definition(binder, *definition_id)
        }
        Resolution::Ambiguous(definition_ids) => {
            let Some(set_kind) = overload_set_kind(binder, definition_ids) else {
                // Declarations of different kinds sharing a name are a redeclaration,
                // which is reported where they are declared.
                return Err(IdentifierPathStop::ReportedElsewhere);
            };
            if !context.accepts_overload_set(set_kind) {
                return Err(IdentifierPathStop::Report(ambiguous_reference(identifier)));
            }
            definition_ids
                .iter()
                .try_for_each(|definition_id| context.check_definition(binder, *definition_id))
        }
        // An alias leading nowhere is reported where it is imported. A
        // built-in is not reachable from where paths resolve.
        Resolution::BuiltIn(_) | Resolution::Unresolved => Ok(()),
    };
    kind_check.map_err(IdentifierPathStop::Report)
}

fn ambiguous_reference(identifier: &ir::Identifier) -> DiagnosticKind {
    AmbiguousReference {
        name: identifier.unparse().to_owned(),
    }
    .into()
}

/// Whether `definition_id` is an import of a file that could not be resolved,
/// which is reported where it is imported.
fn is_unresolved_import(binder: &Binder, definition_id: NodeId) -> bool {
    let Some(Definition::Import(import_definition)) = binder.find_definition_by_id(definition_id)
    else {
        return false;
    };
    import_definition
        .resolved_file_id
        .as_ref()
        .and_then(|file_id| binder.scope_id_for_file_id(file_id))
        .is_none()
}

/// The kind of declaration an overload set is made of.
#[derive(Clone, Copy, PartialEq)]
enum OverloadSetKind {
    Function,
    Event,
    /// A modifier resolves to all of its overrides.
    Modifier,
}

/// The kind of the overload set the declarations sharing a name form, or
/// `None` when they are a redeclaration instead: only functions, events and
/// modifiers share a name, and only with declarations of their own kind.
fn overload_set_kind(binder: &Binder, definition_ids: &[NodeId]) -> Option<OverloadSetKind> {
    let kind_of = |definition_id: &NodeId| match binder.find_definition_by_id(*definition_id) {
        Some(Definition::Function(_)) => Some(OverloadSetKind::Function),
        Some(Definition::Event(_)) => Some(OverloadSetKind::Event),
        Some(Definition::Modifier(_)) => Some(OverloadSetKind::Modifier),
        _ => None,
    };
    let set_kind = kind_of(&definition_ids[0])?;
    definition_ids[1..]
        .iter()
        .all(|definition_id| kind_of(definition_id) == Some(set_kind))
        .then_some(set_kind)
}

/// When a symbol resolves to an ambiguous set of Solidity functions
/// (overloads/virtuals), drop the ones overridden by a previously seen
/// definition with the same declared parameter types. Two functions that differ in a data
/// location are two overloads here. This is how a bare name or a `super`
/// member is looked up. This reads function typing information, so it requires
/// `p3_type_definitions` to have run.
pub(crate) fn filter_overridden_definitions(
    binder: &Binder,
    types: &TypeRegistry,
    resolution: Resolution,
) -> Resolution {
    filter_overridden_functions(binder, types, resolution, |candidate, earlier| {
        candidate.parameter_types == earlier.parameter_types
    })
}

/// The same for the members of a contract value, reached through `this` or an
/// expression of a contract or interface type, and for the members of a type
/// name. Those collapse by selector, so `calldata` and `memory` count as the
/// same parameter and a base is overridden even when a data location differs.
/// A type name reaches only its contract's own members, none of which share a
/// selector.
pub(crate) fn filter_overridden_definitions_by_selector(
    binder: &Binder,
    types: &TypeRegistry,
    resolution: Resolution,
) -> Resolution {
    filter_overridden_functions(binder, types, resolution, |candidate, earlier| {
        types.parameter_lists_are_indistinguishable(
            &candidate.parameter_types,
            &earlier.parameter_types,
        )
    })
}

/// Walks the candidates most-derived first and drops each function that an
/// earlier candidate overrides according to `overridden_by`. Only a member
/// declared in a contract or interface carries an implicit receiver, and a
/// `using` directive does not give one, so free and library functions never
/// override each other, even when they share a signature. Two of them attached
/// to the same type by different directives are competing candidates, not an
/// override pair.
fn filter_overridden_functions(
    binder: &Binder,
    types: &TypeRegistry,
    resolution: Resolution,
    overridden_by: impl Fn(&FunctionType, &FunctionType) -> bool,
) -> Resolution {
    // TODO: it may be possible/desirable to use information procured in
    // `p4_compute_linearisations` here.
    let Resolution::Ambiguous(definition_ids) = resolution else {
        return resolution;
    };
    let mut seen_function_types: Vec<&FunctionType> = Vec::new();
    let mut filtered_definitions = DefinitionIds::new();
    for definition_id in definition_ids {
        match binder.find_definition_by_id(definition_id).unwrap() {
            Definition::Function(_) => {
                if let &Typing::Resolved(type_id) = binder.node_typing(definition_id) {
                    let Type::Function(function_type) = types.get_type_by_id(type_id) else {
                        unreachable!("type of function definition is not a function");
                    };
                    if function_type.implicit_receiver_type.is_some()
                        && seen_function_types.iter().any(|seen_function_type| {
                            seen_function_type.implicit_receiver_type.is_some()
                                && overridden_by(function_type, seen_function_type)
                        })
                    {
                        // the function is overridden by some other previously seen definition
                        continue;
                    }
                    seen_function_types.push(function_type);
                }
            }
            Definition::StateVariable(state_variable) => {
                // Remember the getter type if present to override functions in
                // bases.
                if let Some(getter_type_id) = state_variable.getter_type_id() {
                    let Type::Function(getter_type) = types.get_type_by_id(getter_type_id) else {
                        unreachable!("getter function type is not a function")
                    };
                    seen_function_types.push(getter_type);
                }
            }
            _ => {}
        }
        filtered_definitions.push(definition_id);
    }
    Resolution::from(filtered_definitions)
}

/// A member that can take part in overriding. A function, modifier or public
/// state variable, viewed through the properties the override rules compare.
#[derive(Clone, Copy)]
pub(crate) enum Overridable<'a> {
    /// A regular function, a fallback or a receive.
    Function {
        definition: &'a ir::FunctionDefinition,
        /// Whether the member is declared in an interface. A function declared
        /// in an interface is implicitly `virtual`.
        in_interface: bool,
    },
    Modifier(&'a ir::ModifierDefinition),
    /// A `public` state variable.
    StateVariable(&'a ir::StateVariableDefinition),
}

impl<'a> Overridable<'a> {
    /// The overridable members of the contract, interface or library `type_id`.
    pub(crate) fn members_of(
        binder: &'a Binder,
        type_id: NodeId,
    ) -> impl Iterator<Item = Self> + 'a {
        let (members, in_interface) = match binder.find_definition_by_id(type_id) {
            Some(Definition::Contract(contract)) => (&contract.ir_node.members[..], false),
            Some(Definition::Interface(interface)) => (&interface.ir_node.members[..], true),
            Some(Definition::Library(library)) => (&library.ir_node.members[..], false),
            _ => unreachable!("type should be a contract, interface or library"),
        };
        members
            .iter()
            .filter_map(move |member| Self::of(member, in_interface))
    }

    /// The overridable view of `member`, or `None` for members that don't take
    /// part in overriding.
    pub(crate) fn of(member: &'a ir::ContractMember, in_interface: bool) -> Option<Self> {
        match member {
            ir::ContractMember::FunctionDefinition(definition) => {
                Self::of_function(definition, in_interface)
            }
            ir::ContractMember::ModifierDefinition(definition) => Some(Self::Modifier(definition)),
            ir::ContractMember::StateVariableDefinition(state_variable)
                if matches!(
                    state_variable.attributes.visibility,
                    ir::StateVariableVisibility::Public
                ) =>
            {
                Some(Self::StateVariable(state_variable))
            }
            _ => None,
        }
    }

    /// The overridable view of the member `definition_id`, or `None` for members
    /// that don't take part in overriding.
    pub(crate) fn of_definition(
        binder: &'a Binder,
        definition_id: NodeId,
        in_interface: bool,
    ) -> Option<Self> {
        match binder.find_definition_by_id(definition_id)? {
            Definition::Function(function) => Self::of_function(&function.ir_node, in_interface),
            Definition::Modifier(modifier) => Some(Self::Modifier(&modifier.ir_node)),
            Definition::StateVariable(state_variable)
                if matches!(
                    state_variable.ir_node.attributes.visibility,
                    ir::StateVariableVisibility::Public
                ) =>
            {
                Some(Self::StateVariable(&state_variable.ir_node))
            }
            _ => None,
        }
    }

    /// The overridable view of a function definition, for callers that hold
    /// one directly rather than a contract member. `None` for a constructor,
    /// which takes no part in overriding.
    pub(crate) fn of_function(
        definition: &'a ir::FunctionDefinition,
        in_interface: bool,
    ) -> Option<Self> {
        match definition.kind {
            ir::FunctionKind::Regular | ir::FunctionKind::Fallback | ir::FunctionKind::Receive => {
                Some(Self::Function {
                    definition,
                    in_interface,
                })
            }
            ir::FunctionKind::Constructor => None,
        }
    }

    /// Whether this member and `other` occupy the same override slot. They
    /// match on name and kind (modifier, or function kind), and regular
    /// functions and getters also need indistinguishable parameter lists. The
    /// relation is symmetric, so which of the two overrides the other does not
    /// matter here.
    pub(crate) fn overrides(
        &self,
        binder: &'a Binder,
        types: &'a TypeRegistry,
        other: &Self,
    ) -> bool {
        if self.is_modifier() || other.is_modifier() {
            // Modifiers cannot be overloaded, so the name is enough.
            return self.is_modifier() && other.is_modifier() && self.name() == other.name();
        }
        if self.function_kind() != other.function_kind() || self.name() != other.name() {
            return false;
        }
        match self.function_kind() {
            // A fallback or receive has no selector, so name and kind are
            // enough.
            ir::FunctionKind::Fallback | ir::FunctionKind::Receive => true,
            // A member whose parameters aren't all typed is reported on its
            // own. Treating it as matching anything here would invent an
            // override.
            ir::FunctionKind::Regular => match (
                self.function_type(binder, types),
                other.function_type(binder, types),
            ) {
                (Some(self_type), Some(other_type)) => types.parameter_lists_are_indistinguishable(
                    &self_type.parameter_types,
                    &other_type.parameter_types,
                ),
                _ => false,
            },
            ir::FunctionKind::Constructor => {
                unreachable!("constructors take no part in overriding")
            }
        }
    }

    pub(crate) fn node_id(&self) -> NodeId {
        match self {
            Self::Function { definition, .. } => definition.id(),
            Self::Modifier(definition) => definition.id(),
            Self::StateVariable(state_variable) => state_variable.id(),
        }
    }

    /// The name, or `None` for a fallback or receive.
    pub(crate) fn name(&self) -> Option<&'a str> {
        match self {
            Self::Function { definition, .. } => {
                definition.name.as_ref().map(|name| name.unparse())
            }
            Self::Modifier(definition) => Some(definition.name.unparse()),
            Self::StateVariable(state_variable) => Some(state_variable.name.unparse()),
        }
    }

    pub(crate) fn kind(&self) -> OverridableKind {
        match self {
            Self::Function { .. } => OverridableKind::Function,
            Self::Modifier(_) => OverridableKind::Modifier,
            Self::StateVariable(_) => OverridableKind::PublicStateVariable,
        }
    }

    /// The function kind. A getter is a regular function.
    pub(crate) fn function_kind(&self) -> ir::FunctionKind {
        match self {
            Self::Function { definition, .. } => definition.kind,
            Self::Modifier(_) => unreachable!("modifiers have no function kind"),
            Self::StateVariable(_) => ir::FunctionKind::Regular,
        }
    }

    pub(crate) fn is_modifier(&self) -> bool {
        matches!(self, Self::Modifier(_))
    }

    pub(crate) fn is_function(&self) -> bool {
        matches!(self, Self::Function { .. })
    }

    pub(crate) fn is_interface_function(&self) -> bool {
        matches!(
            self,
            Self::Function {
                in_interface: true,
                ..
            }
        )
    }

    pub(crate) fn has_override_specifier(&self) -> bool {
        self.override_specifier().is_some()
    }

    /// The contracts the `override` specifier lists, or `None` without one.
    pub(crate) fn override_specifier(&self) -> Option<&'a ir::OverridePaths> {
        match self {
            Self::Function { definition, .. } => definition.attributes.override_specifier.as_ref(),
            Self::Modifier(definition) => definition.attributes.override_specifier.as_ref(),
            Self::StateVariable(state_variable) => {
                state_variable.attributes.override_specifier.as_ref()
            }
        }
    }

    pub(crate) fn is_virtual(&self) -> bool {
        match self {
            Self::Function {
                definition,
                in_interface,
            } => definition.attributes.is_virtual || *in_interface,
            Self::Modifier(definition) => definition.attributes.is_virtual,
            Self::StateVariable(_) => false,
        }
    }

    pub(crate) fn visibility(&self) -> ir::FunctionVisibility {
        match self {
            Self::Function { definition, .. } => definition.attributes.visibility,
            Self::Modifier(_) => unreachable!("modifiers have no visibility"),
            Self::StateVariable(_) => ir::FunctionVisibility::External,
        }
    }

    pub(crate) fn mutability(&self) -> ir::FunctionMutability {
        match self {
            Self::Function { definition, .. } => definition.attributes.mutability,
            Self::Modifier(_) => unreachable!("modifiers have no state mutability"),
            Self::StateVariable(state_variable) => {
                if matches!(
                    state_variable.attributes.mutability,
                    ir::StateVariableMutability::Constant
                ) {
                    ir::FunctionMutability::Pure
                } else {
                    ir::FunctionMutability::View
                }
            }
        }
    }

    pub(crate) fn is_implemented(&self) -> bool {
        match self {
            Self::Function { definition, .. } => definition.body.is_some(),
            Self::Modifier(definition) => definition.body.is_some(),
            Self::StateVariable(_) => true,
        }
    }

    /// The declared function type, or the getter's type for a state variable.
    /// `None` when it couldn't be computed, which is reported elsewhere. A
    /// modifier has no type: see `modifier_parameter_types`.
    pub(crate) fn function_type(
        &self,
        binder: &'a Binder,
        types: &'a TypeRegistry,
    ) -> Option<&'a FunctionType> {
        let type_id = match self {
            Self::Function { definition, .. } => {
                binder.node_typing(definition.id()).as_type_id()?
            }
            Self::Modifier(_) => unreachable!("modifiers have no type"),
            Self::StateVariable(state_variable) => {
                match binder.find_definition_by_id(state_variable.id()) {
                    Some(Definition::StateVariable(definition)) => definition.getter_type_id()?,
                    _ => unreachable!("state variable is not registered as a definition"),
                }
            }
        };
        let Type::Function(function_type) = types.get_type_by_id(type_id) else {
            unreachable!("type of a function or getter is not a function");
        };
        Some(function_type)
    }

    /// The parameter types of a modifier. `None` when one couldn't be
    /// computed, which is reported elsewhere.
    pub(crate) fn modifier_parameter_types(
        binder: &Binder,
        definition: &ir::ModifierDefinition,
    ) -> Option<Vec<TypeId>> {
        definition
            .parameters
            .iter()
            .map(|parameter| binder.node_typing(parameter.id()).as_type_id())
            .collect()
    }

    pub(crate) fn range(&self) -> Range<usize> {
        match self {
            Self::Function { definition, .. } => definition.signature_text_range(),
            Self::Modifier(definition) => definition.signature_text_range(),
            Self::StateVariable(state_variable) => state_variable.range.clone(),
        }
    }
}

/// Given a `Definition`'s `NodeId`, find the scope where we should resolve
/// symbols if the definition acts as a namespace. This is typically used when
/// resolving `MemberAccessExpression`s with a `UserMetatype` operand. Returns
/// `None` if the definition cannot be used as a namespace.
pub(crate) fn find_definition_namespace_scope_id(
    binder: &Binder,
    node_id: NodeId,
) -> Option<ScopeId> {
    match binder.find_definition_by_id(node_id)? {
        Definition::Import(import_definition) => import_definition
            .resolved_file_id
            .as_ref()
            .and_then(|file_id| binder.scope_id_for_file_id(file_id)),
        Definition::Contract(_)
        | Definition::Enum(_)
        | Definition::Interface(_)
        | Definition::Library(_) => {
            // this is a "namespace" lookup
            binder.scope_id_for_node_id(node_id)
        }
        _ => None,
    }
}
