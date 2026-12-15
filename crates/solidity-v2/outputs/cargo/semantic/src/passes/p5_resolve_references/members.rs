use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;

use super::Pass;
use crate::binder::{ContractsToSearch, Definition, DefinitionIds, Resolution, ScopeId, Typing};
use crate::built_ins::InternalBuiltIn;
use crate::passes::common::{
    filter_overridden_definitions, filter_overridden_definitions_by_selector,
    find_definition_namespace_scope_id,
};
use crate::types::{
    CallMode, ContractType, FunctionType, InterfaceType, StructType, Type, TypeId, UserMetaType,
};

/// What the operand of a member access denotes. The context decides which
/// members the access can name, and how a member named through it is typed.
///
/// What `resolve_member` looks up in each context:
///
/// | Context         | Own members searched | Reached                    | Attached | Built-in | Overrides   |
/// | --------------- | -------------------- | -------------------------- | -------- | -------- | ----------- |
/// | `None`          | none                 |                            | no       | no       | by selector |
/// | `BuiltIn`       | none                 |                            | no       | yes      | by selector |
/// | `Super`         | the contract's bases | implemented functions      | no       | no       | as declared |
/// | `ContractValue` | the linearisation    | externally visible members | yes      | no       | by selector |
/// | `LibraryThis`   | the library          | none                       | no       | no       | by selector |
/// | `ContractName`  | the contract itself  | non-private, fewer foreign | no       | no       | by selector |
/// | `LibraryName`   | the library          | non-private                | no       | no       | by selector |
/// | `Namespace`     | the enum or file     | all                        | no       | no       | by selector |
/// | `TypeName`      | none                 |                            | no       | yes      | by selector |
/// | `Value`         | the struct, if any   | all                        | yes      | yes      | by selector |
///
/// - Own members searched: where the access looks for members declared in
///   the source.
/// - Reached: which of the members found the access can name. A member it
///   finds but does not reach is reported, see
///   `reaches_definition_in_context`.
/// - Attached: whether the access also finds the functions that `using`
///   directives attach to the operand's type. Nothing is attached to the
///   name of a type, since it is not a value of that type.
/// - Built-in: whether the access falls back to a built-in member when it
///   finds no other.
/// - Overrides: how the access tells that a more derived function overrides
///   a candidate, which is then dropped. "As declared" requires equal
///   parameter types, so two functions that differ only in a data location
///   are both kept, as overloads. "By selector" requires equal selectors, so
///   `calldata` and `memory` count as the same and only the more derived
///   function is kept.
#[derive(Clone, Copy)]
pub(super) enum MemberContext {
    /// The operand has no members to look up. Either it did not resolve, or it
    /// is a `new` expression, which has no members from 0.8.0.
    None,
    /// The operand is a built-in, like `abi` or `msg`, and the access names one
    /// of its built-in members.
    BuiltIn(InternalBuiltIn),
    /// The operand is `super`, written in the contract `contract_id`. The
    /// access names an implemented function of one of that contract's bases.
    Super { contract_id: NodeId },
    /// The operand is a value of a contract or interface type, which includes
    /// `this` in a contract. The access names an externally visible member, or
    /// a function attached to the type. Members are typed as seen from outside
    /// the contract: functions as external, and state variables as their
    /// getters.
    ContractValue { type_id: TypeId, is_this: bool },
    /// The operand is `this` in a library. The access names none of the
    /// library's members, not even a public function, and no function attached
    /// to the library's type. The library is searched all the same, so that a
    /// rejected reference still names its member for tooling.
    LibraryThis { type_id: TypeId },
    /// The operand is the name of a contract or interface, used as a value.
    /// The access names a member that the contract declares itself. When the
    /// contract is outside the hierarchy of the code naming it, `is_foreign`
    /// is set and fewer of its members are reached.
    ContractName {
        type_id: TypeId,
        definition_id: NodeId,
        is_foreign: bool,
    },
    /// The operand is the name of a library, used as a value. The access names
    /// a member of the library, the same ones from any code. Its `public` and
    /// `external` functions are typed as called by a delegate call.
    LibraryName {
        type_id: TypeId,
        definition_id: NodeId,
    },
    /// The operand is the name of an enum or of an imported file, used as a
    /// value. The access names a member declared in `scope_id`.
    Namespace { type_id: TypeId, scope_id: ScopeId },
    /// The operand is the name of any other type, or of a function
    /// declaration, used as a value. The access names one of its built-in
    /// members, like `wrap` or `selector`.
    TypeName { type_id: TypeId },
    /// The operand is a value of any other type. The access names a field of a
    /// struct or a function attached to the type, and falls back to a built-in
    /// member, like `length`, when there is none.
    Value { type_id: TypeId },
}

impl MemberContext {
    /// The type of the operand, if it has one.
    fn operand_type_id(self) -> Option<TypeId> {
        match self {
            Self::ContractValue { type_id, .. }
            | Self::ContractName { type_id, .. }
            | Self::LibraryName { type_id, .. }
            | Self::Namespace { type_id, .. }
            | Self::TypeName { type_id }
            | Self::LibraryThis { type_id }
            | Self::Value { type_id } => Some(type_id),
            Self::None | Self::BuiltIn(_) | Self::Super { .. } => None,
        }
    }
}

impl Pass<'_> {
    /// The context a member access whose operand types as `operand_typing`
    /// resolves its member in. An overload set operand is reported and sunk
    /// before getting here.
    pub(super) fn member_context(&self, operand_typing: &Typing) -> MemberContext {
        match operand_typing {
            Typing::Unresolved | Typing::Undetermined(_) | Typing::NewExpression(_) => {
                MemberContext::None
            }
            Typing::BuiltIn(built_in) => MemberContext::BuiltIn(*built_in),
            Typing::Super(contract_id) => MemberContext::Super {
                contract_id: *contract_id,
            },
            Typing::This(type_id) => match self.types.get_type_by_id(*type_id) {
                Type::Contract(_) | Type::Interface(_) => MemberContext::ContractValue {
                    type_id: *type_id,
                    is_this: true,
                },
                _ => MemberContext::LibraryThis { type_id: *type_id },
            },
            Typing::Resolved(type_id) => match self.types.get_type_by_id(*type_id) {
                Type::Contract(_) | Type::Interface(_) => MemberContext::ContractValue {
                    type_id: *type_id,
                    is_this: false,
                },
                Type::UserMetaType(UserMetaType { definition_id }) => {
                    self.member_context_of_named_definition(*type_id, *definition_id)
                }
                _ => MemberContext::Value { type_id: *type_id },
            },
        }
    }

    /// The context of the name of `definition_id` used as a value, whose
    /// type is `type_id`.
    fn member_context_of_named_definition(
        &self,
        type_id: TypeId,
        definition_id: NodeId,
    ) -> MemberContext {
        match self.binder.find_definition_by_id(definition_id) {
            Some(Definition::Contract(_) | Definition::Interface(_)) => {
                MemberContext::ContractName {
                    type_id,
                    definition_id,
                    is_foreign: self.is_foreign_contract(definition_id),
                }
            }
            Some(Definition::Library(_)) => MemberContext::LibraryName {
                type_id,
                definition_id,
            },
            _ => match find_definition_namespace_scope_id(self.binder, definition_id) {
                Some(scope_id) => MemberContext::Namespace { type_id, scope_id },
                None => MemberContext::TypeName { type_id },
            },
        }
    }

    /// Whether `operand_typing` reaches members as a contract value, ie. is
    /// `this` in a contract or a value of a contract or interface type.
    pub(super) fn is_contract_value(&self, operand_typing: &Typing) -> bool {
        matches!(
            self.member_context(operand_typing),
            MemberContext::ContractValue { .. }
        )
    }

    /// Resolves `symbol` as a member reached in `context`, dropping functions
    /// that a more derived candidate overrides, as the Overrides column of
    /// `MemberContext` describes.
    pub(super) fn resolve_member(&mut self, context: MemberContext, symbol: &str) -> Resolution {
        let resolution = self.lookup_member(context, symbol);
        if matches!(context, MemberContext::Super { .. }) {
            filter_overridden_definitions(self.binder, self.types, resolution)
        } else {
            filter_overridden_definitions_by_selector(self.binder, self.types, resolution)
        }
    }

    /// The members named `symbol` that a member access in `context` finds but
    /// does not reach. Only looked up once it reaches none, which is reported.
    /// Only a context that searches a contract can hide a member: the others
    /// reach every member they find, so when they reach none, they found none.
    pub(super) fn contract_members_unreachable_in_context(
        &self,
        context: MemberContext,
        symbol: &str,
    ) -> Resolution {
        if self.contracts_to_search_for_context(context).is_none() {
            return Resolution::Unresolved;
        }
        Resolution::from(self.find_contract_members(context, symbol, false))
    }

    fn lookup_member(&mut self, context: MemberContext, symbol: &str) -> Resolution {
        match context {
            MemberContext::None => Resolution::Unresolved,
            MemberContext::BuiltIn(built_in) => self
                .built_ins_resolver()
                .lookup_member_of(&built_in, symbol)
                .into(),
            // This resolves `super` against the linearisation of the contract
            // it is written in; which function runs depends on the contract
            // being compiled, see `SemanticContext::resolve_super`.
            MemberContext::Super { .. }
            | MemberContext::LibraryThis { .. }
            | MemberContext::ContractName { .. }
            | MemberContext::LibraryName { .. } => {
                Resolution::from(self.find_contract_members(context, symbol, true))
            }
            // A contract type has no built-in members.
            MemberContext::ContractValue { type_id, .. } => {
                let mut definition_ids = self.find_contract_members(context, symbol, true);
                self.add_attached_functions_for_type(type_id, symbol, &mut definition_ids);
                Resolution::from(definition_ids)
            }
            MemberContext::Namespace { scope_id, .. } => Resolution::from(
                self.binder
                    .resolve_in_scope_as_namespace(scope_id, symbol)
                    .get_definition_ids(),
            ),
            MemberContext::TypeName { type_id } => {
                let current_contract_id = self.current_contract_node_id();
                self.built_ins_resolver()
                    .lookup_member_of_type_id(type_id, symbol, current_contract_id)
                    .into()
            }
            MemberContext::Value { type_id } => {
                let mut definition_ids = if let Type::Struct(StructType { definition_id, .. }) =
                    self.types.get_type_by_id(type_id)
                {
                    let scope_id = self.binder.scope_id_for_node_id(*definition_id).unwrap();
                    self.binder
                        .resolve_in_scope_as_namespace(scope_id, symbol)
                        .get_definition_ids()
                } else {
                    DefinitionIds::new()
                };
                self.add_attached_functions_for_type(type_id, symbol, &mut definition_ids);
                let current_contract_id = self.current_contract_node_id();
                Resolution::from(definition_ids).or_else(|| {
                    self.built_ins_resolver()
                        .lookup_member_of_type_id(type_id, symbol, current_contract_id)
                        .into()
                })
            }
        }
    }

    /// The members named `symbol` of the contract a member access in
    /// `context` searches: those it reaches if `reached`, or else those it
    /// finds but does not reach.
    fn find_contract_members(
        &self,
        context: MemberContext,
        symbol: &str,
        reached: bool,
    ) -> DefinitionIds {
        let (scope_id, search) = self
            .contracts_to_search_for_context(context)
            .expect("only a context that searches a contract finds its members");
        let keep = |definition: &Definition| {
            self.reaches_definition_in_context(context, definition) == reached
        };
        self.binder
            .find_contract_members(scope_id, symbol, search, keep)
            .expect("a member search searches a contract's scope")
    }

    /// The scope of the contract a member access in `context` searches for
    /// its own members, and which contracts of its linearisation to search,
    /// if it searches one.
    fn contracts_to_search_for_context(
        &self,
        context: MemberContext,
    ) -> Option<(ScopeId, ContractsToSearch)> {
        match context {
            MemberContext::Super { contract_id } => {
                let scope_id = self
                    .binder
                    .scope_id_for_node_id(contract_id)
                    .expect("a contract has a scope");
                Some((scope_id, ContractsToSearch::After(contract_id)))
            }
            MemberContext::ContractValue { is_this: true, .. }
            | MemberContext::LibraryThis { .. } => {
                let scope_id = self
                    .current_contract_scope_id()
                    .expect("`this` is typed only inside a contract");
                let node_id = self.binder.get_scope_by_id(scope_id).node_id();
                Some((scope_id, ContractsToSearch::StartingAt(node_id)))
            }
            MemberContext::ContractValue { type_id, .. } => {
                let (Type::Contract(ContractType { definition_id })
                | Type::Interface(InterfaceType { definition_id })) =
                    self.types.get_type_by_id(type_id)
                else {
                    unreachable!("a contract value has a contract or interface type");
                };
                let scope_id = self.binder.scope_id_for_node_id(*definition_id).unwrap();
                Some((scope_id, ContractsToSearch::All))
            }
            MemberContext::ContractName { definition_id, .. }
            | MemberContext::LibraryName { definition_id, .. } => {
                let scope_id = self
                    .binder
                    .scope_id_for_node_id(definition_id)
                    .expect("a contract has a scope");
                Some((scope_id, ContractsToSearch::OnlyItself))
            }
            MemberContext::None
            | MemberContext::BuiltIn(_)
            | MemberContext::Namespace { .. }
            | MemberContext::TypeName { .. }
            | MemberContext::Value { .. } => None,
        }
    }

    /// Whether a member access in `context` reaches `definition`, a member of
    /// the contract it searches. A member it finds but does not reach is
    /// reported, and still named for tooling.
    fn reaches_definition_in_context(
        &self,
        context: MemberContext,
        definition: &Definition,
    ) -> bool {
        match context {
            // `this` and a contract value reach what is externally visible.
            MemberContext::ContractValue { .. } => definition.is_externally_visible(),
            MemberContext::LibraryThis { .. } => false,
            // `super` reaches the implemented functions of the bases, and
            // nothing else: not unimplemented functions, state variables,
            // constants, or type definitions.
            MemberContext::Super { .. } => {
                definition.is_implemented_function() && definition.is_internally_visible()
            }
            // A contract's name reaches no private member, not even within
            // the contract, and from outside its hierarchy fewer still.
            MemberContext::ContractName { is_foreign, .. } => {
                !definition.is_private()
                    && definition.is_contract_member_usable_in_expression()
                    && (!is_foreign || self.is_reachable_from_outside_hierarchy(definition))
            }
            // A library's name reaches no private member, not even within the
            // library.
            MemberContext::LibraryName { .. } => {
                !definition.is_private() && definition.is_contract_member_usable_in_expression()
            }
            MemberContext::None
            | MemberContext::BuiltIn(_)
            | MemberContext::Namespace { .. }
            | MemberContext::TypeName { .. }
            | MemberContext::Value { .. } => true,
        }
    }

    /// Types a member reached in `context`, which resolves to `resolution`.
    pub(super) fn typing_of_member(
        &mut self,
        context: MemberContext,
        resolution: &Resolution,
    ) -> Typing {
        let typing = if matches!(context, MemberContext::ContractValue { .. }) {
            self.typing_of_resolution_as_contract_value_member(resolution)
        } else {
            self.typing_of_resolution(resolution)
        };
        // See `adjust_member_type_for_context`.
        match typing {
            Typing::Resolved(type_id) => {
                Typing::Resolved(self.adjust_member_type_for_context(type_id, context))
            }
            Typing::This(type_id) => {
                Typing::This(self.adjust_member_type_for_context(type_id, context))
            }
            Typing::Undetermined(type_ids) => Typing::Undetermined(
                type_ids
                    .into_iter()
                    .map(|type_id| self.adjust_member_type_for_context(type_id, context))
                    .collect(),
            ),
            Typing::Unresolved
            | Typing::BuiltIn(_)
            | Typing::NewExpression(_)
            | Typing::Super(_) => typing,
        }
    }

    fn typing_of_resolution_as_contract_value_member(&mut self, resolution: &Resolution) -> Typing {
        match resolution {
            Resolution::Definition(definition_id) => self.typing_of_contract_member(*definition_id),
            // Overloads, eg. a getter and a function attached to the contract
            // type: each one is reached the same way as on its own.
            Resolution::Ambiguous(definition_ids) => {
                let type_ids: Vec<_> = definition_ids
                    .iter()
                    .filter_map(|definition_id| {
                        self.typing_of_contract_member(*definition_id).as_type_id()
                    })
                    .collect();
                Typing::from(type_ids)
            }
            Resolution::Unresolved | Resolution::BuiltIn(_) => {
                self.typing_of_resolution(resolution)
            }
        }
    }

    /// The typing of the member `definition_id` reached through `this` or a
    /// contract reference, which accesses it externally.
    fn typing_of_contract_member(&mut self, definition_id: NodeId) -> Typing {
        // A state variable is accessed through its getter's type.
        if let Definition::StateVariable(state_var_definition) =
            self.binder.find_definition_by_id(definition_id).unwrap()
        {
            // A state variable without a getter is not externally visible, so
            // member lookup never resolves to it through a contract value.
            let Some(getter_type_id) = state_var_definition.getter_type_id() else {
                unreachable!("a state variable without a getter is not externally visible")
            };
            return Typing::Resolved(getter_type_id);
        }

        let typing = self.binder.node_typing(definition_id).clone();

        // If the resolved type is a function and the operand is either
        // `this` or something of an address type, the function is being
        // used as an external function: change the expression typing to
        // indicate the external access.
        if let Some(type_id) = typing.as_type_id()
            && let Type::Function(function_type) = self.types.get_type_by_id(type_id)
            && self.is_externally_visible_function(function_type)
        {
            return Typing::Resolved(self.types.externalize_function_type(type_id));
        }

        typing
    }

    /// Whether a function value refers to an externally visible function: it
    /// is called externally, or it names a function declared `public` or
    /// `external` (or a public state variable's getter).
    fn is_externally_visible_function(&self, function_type: &FunctionType) -> bool {
        function_type.call_mode.is_external()
            || function_type
                .definition_id
                .and_then(|definition_id| self.binder.find_definition_by_id(definition_id))
                .is_some_and(|definition| {
                    matches!(
                        definition,
                        Definition::Function(_) | Definition::StateVariable(_)
                    ) && definition.is_externally_visible()
                })
    }

    /// Adjusts the type of a member reached in `context`:
    /// - reference types with an "inherited" data location take the operand's
    ///   location;
    /// - functions attached via `using for` bind the receiver as their first
    ///   argument, producing a partially applied function;
    /// - `public` and `external` library functions, reached through the library
    ///   or bound, are called by a delegate call;
    /// - function declarations that are not callable through the operand's
    ///   contract/interface type name become the user meta type of their
    ///   definition.
    fn adjust_member_type_for_context(
        &mut self,
        type_id: TypeId,
        context: MemberContext,
    ) -> TypeId {
        let Some(receiver_type_id) = context.operand_type_id() else {
            return type_id;
        };
        let type_ = self.types.get_type_by_id(type_id);

        if type_.is_inherited_location() {
            if let Some(operand_location) =
                self.types.get_type_by_id(receiver_type_id).data_location()
            {
                let type_ = type_.clone();
                return self
                    .types
                    .register_type_with_data_location(type_, operand_location);
            }
        } else if let Type::Function(function_type) = type_ {
            let is_delegate_called = function_type.definition_id.is_some_and(|definition_id| {
                self.is_delegate_called_library_function(definition_id)
            });

            // Only a function declaration can be attached to the receiver: a
            // function-typed value, eg. a struct field, keeps its call mode.
            if function_type.definition_id.is_some()
                && function_type.implicit_receiver_type.is_none()
                && function_type.parameter_types.first().is_some_and(|first| {
                    self.types.implicitly_convertible_to_for_call(
                        receiver_type_id,
                        *first,
                        is_delegate_called,
                    )
                })
            {
                let call_mode = if is_delegate_called {
                    CallMode::Delegate { bound: true }
                } else {
                    CallMode::Internal { bound: true }
                };
                return self
                    .types
                    .function_type_with_call_mode(function_type.clone(), call_mode);
            }

            match context {
                MemberContext::LibraryName { .. } if is_delegate_called => {
                    return self.types.function_type_with_call_mode(
                        function_type.clone(),
                        CallMode::Delegate { bound: false },
                    );
                }
                MemberContext::ContractName { is_foreign, .. } => {
                    if let Some(declaration_type_id) = self.as_foreign_function_declaration_type(
                        is_foreign,
                        function_type.definition_id,
                    ) {
                        return declaration_type_id;
                    }
                }
                _ => {}
            }
        }
        type_id
    }

    /// Returns the user meta type of a function's definition when reaching the
    /// function through a contract/interface *type name* (eg. `C.g`) makes it
    /// a non-callable declaration with no mobile type: external functions
    /// always, and public functions of a *foreign* contract. Internal/private
    /// functions reached the same way stay normal callables (qualified base
    /// calls).
    fn as_foreign_function_declaration_type(
        &mut self,
        is_foreign: bool,
        function_definition_id: Option<NodeId>,
    ) -> Option<TypeId> {
        let definition_id = function_definition_id?;
        let Some(Definition::Function(function_definition)) =
            self.binder.find_definition_by_id(definition_id)
        else {
            return None;
        };
        let is_foreign_and_visible = match function_definition.ir_node.attributes.visibility {
            ir::FunctionVisibility::External => true,
            ir::FunctionVisibility::Public => is_foreign,
            ir::FunctionVisibility::Internal | ir::FunctionVisibility::Private => false,
        };
        if !is_foreign_and_visible {
            return None;
        }

        Some(
            self.types
                .register_type(Type::UserMetaType(UserMetaType { definition_id })),
        )
    }
}
