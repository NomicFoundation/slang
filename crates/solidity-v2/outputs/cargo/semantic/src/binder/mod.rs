use slang_solidity_v2_common::collections::{DefaultWithCapacity, Map};
use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;
use smallvec::SmallVec;

use super::built_ins::InternalBuiltIn;
use super::types::{TypeId, TypeRegistry};

mod assembly;
mod capacities;
mod definitions;
mod references;
mod resolution;
mod scopes;

pub(crate) use assembly::AssemblyBlock;
pub(crate) use capacities::BinderCapacities;
pub(crate) use definitions::{
    ContractDefinition, InterfaceDefinition, ResolvedDefinitions, StructDefinition,
};
pub use definitions::{Definition, RecursionKind, StateVariableGetter};
pub use references::{Reference, Resolution};
pub(crate) use resolution::ContractsToSearch;
pub use scopes::ParameterSlot;
pub(crate) use scopes::{
    DefaultImport, FileScope, OperatorMapping, ParametersScope, Scope, ScopeDefinitionIds,
    UsingDirective, UsingOperator,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ScopeId(usize);

//////////////////////////////////////////////////////////////////////////////
// Binder

// TODO: do we want to move tuples (which are not a real Solidity type) as a
// typing variant? That has the additional benefit of not requiring us to
// register every tuple combination.

/// `Typing` represents typing information related to an AST node. If the node
/// happens to be a reference identifier, there is a direct relationship between
/// its `Resolution` and the `Typing`. Otherwise the typing is computed from the
/// node kind and its contents.

#[derive(Clone, Debug)]
pub enum Typing {
    /// The type of the node cannot be resolved at this time (this normally
    /// propagates upwards).
    Unresolved,
    /// Resolved with a corresponding `TypeId` valid in the `TypeRegistry`.
    Resolved(TypeId),
    /// There are multiple possible types that result from the typing of an
    /// `Ambiguous` resolution. Function call overload resolution will select
    /// the appropriate type by matching the types of the arguments and work
    /// backwards to the reference (if any) and fixup the selected definition.
    Undetermined(Vec<TypeId>),
    /// Used to type the `BuiltIn` resolution when the result is not yet an
    /// actual type representable in the EVM. Eg. the built-in function `addmod`
    /// resolves to `Resolution::BuiltIn(Addmod)` and will type to
    /// `Typing::BuiltIn(Addmod)` which in turn will type to the `uint256` type
    /// when evaluated in the context of a function call.
    BuiltIn(InternalBuiltIn),
    /// A special typing that's used as the result of applying the `new`
    /// operator, and will type to a contract reference when evaluated as a
    /// function call.
    NewExpression(TypeId),
    /// Typing of the `this` keyword. Resolving a member of `this` requires
    /// special lookup rules.
    This(TypeId),
    /// Typing of the `super` keyword, carrying the contract it is written in:
    /// the enclosing contract a `super` member resolution starts after in the linearisation
    /// of the contract being compiled. Resolving members requires special
    /// lookup rules.
    Super(NodeId),
}

impl Typing {
    /// Handed back by the typing lookups for a node that has none registered,
    /// so they can borrow instead of building an owned `Typing` per miss. Also
    /// serves a pass that sinks a typing to `Unresolved` while returning a
    /// borrow.
    pub(crate) const UNRESOLVED: Self = Self::Unresolved;

    /// Returns the resolved `TypeId`, if any.
    pub fn as_type_id(&self) -> Option<TypeId> {
        match self {
            Self::Resolved(type_id) => Some(*type_id),
            Self::This(type_id) => Some(*type_id),
            _ => None,
        }
    }
}

impl From<Vec<TypeId>> for Typing {
    fn from(value: Vec<TypeId>) -> Self {
        match value.len() {
            0 => Self::Unresolved,
            1 => Self::Resolved(value[0]),
            _ => Self::Undetermined(value),
        }
    }
}

/// A group of definitions, identified by their `NodeId`s. Held inline up to a
/// handful of entries, which covers the sets that occur in practice: the
/// definitions an ambiguous reference may name, and the working sets built
/// while resolving one. Used in place of `Vec<NodeId>` and `Set<NodeId>` for
/// performance reasons; uniqueness, where it matters, is maintained by the code
/// filling it rather than by the type.
pub(crate) type DefinitionIds = SmallVec<[NodeId; 4]>;

/// The `Binder` contains binding information for all definitions and references
/// in the `CompilationUnit`, typing information for relevant AST nodes, as well
/// as other semantic information (such as scopes and linearisations).
pub struct Binder {
    /// The language version the compilation unit is analysed for.
    language_version: LanguageVersion,
    /// Index of `Scope` objects. The `ScopeId` is an opaque index into this vector
    scopes: Vec<Scope>,
    /// Scopes (set of definitions contained and relationship to other scopes), indexed by `NodeId`
    scopes_by_node_id: Map<NodeId, ScopeId>,
    /// Index of root `FileScope`s for all files in the `CompilationUnit`
    scopes_by_file_id: Map<FileId, ScopeId>,
    /// `UsingDirective` objects registered globally (contract level directives
    /// are stored in the corresponding `ContractScope`)
    global_using_directives: Vec<UsingDirective>,
    /// `Definition` objects (identifier + definiens node), indexed by definiens `NodeId`
    definitions: Map<NodeId, Definition>,
    /// Definitions indexed by the `NodeId` of the identifier that names them
    definitions_by_identifier: Map<NodeId, NodeId>,
    /// `Reference` objects (identifier + `Resolution`), indexed by identifier `NodeId`
    references: Map<NodeId, Reference>,
    /// What a reference names when its position cannot use it, indexed by
    /// identifier `NodeId`. Its `Reference` is left unresolved so the analysis
    /// does not build on it, but tooling can still navigate to what it names.
    rejected_references: Map<NodeId, Resolution>,
    /// User-defined operator functions, indexed by the `NodeId` of the
    /// operator expression that invokes them
    operator_functions: Map<NodeId, NodeId>,
    /// `Typing` information for each relevant `NodeId` of the AST
    node_typing: Map<NodeId, Typing>,
    /// Common type both operands of a comparison reconcile to before the
    /// comparison runs, indexed by the comparison expression's `NodeId`. Only
    /// comparison expressions are stored as other binary operators have
    /// the type matching the result type, and hence stored in the typing of
    /// the expression (ie. `node_typing` above).
    common_operand_typing: Map<NodeId, Typing>,
    /// Linearisations, as a vector of definitions, indexed by the
    /// contract/interface definition's `NodeId`
    linearisations: Map<NodeId, Vec<NodeId>>,
    /// Reverse mapping from definition `NodeId` to the set of references that
    /// bind to it, including rejected ones (see `rejected_references`), so
    /// tooling can navigate from a declaration to every use naming it
    definitions_to_references: Map<NodeId, Vec<NodeId>>,
    /// `assembly` statements collected in `p1_collect_definitions`, indexed by
    /// the `AssemblyStatement`'s `NodeId`, and processed in `p6_resolve_yul`
    /// (which also fills in their `solidity_references`)
    assembly_blocks: Map<NodeId, AssemblyBlock>,
    /// Maps a definition's `NodeId` to the `NodeId` of the definition it was
    /// declared in. Valid if the immediate enclosing node is a definition.
    enclosing_definitions: Map<NodeId, NodeId>,
}

impl Binder {
    /// Creates a binder for `language_version` with its dominant
    /// `NodeId`-keyed maps pre-sized per `capacities`. All other fields start
    /// empty; they are either much smaller or not keyed per-node.
    pub(crate) fn with_capacity(
        language_version: LanguageVersion,
        capacities: BinderCapacities,
    ) -> Self {
        Self {
            language_version,
            scopes: Vec::with_capacity(capacities.scopes),
            scopes_by_node_id: Map::default_with_capacity(capacities.scopes_by_node_id),
            node_typing: Map::default_with_capacity(capacities.node_typing),
            common_operand_typing: Map::default_with_capacity(capacities.common_operand_typing),
            references: Map::default_with_capacity(capacities.references),
            definitions: Map::default_with_capacity(capacities.definitions),
            definitions_by_identifier: Map::default_with_capacity(capacities.definitions),
            linearisations: Map::default_with_capacity(capacities.linearisations),
            assembly_blocks: Map::default_with_capacity(capacities.assembly_blocks),
            scopes_by_file_id: Map::default(),
            rejected_references: Map::default(),
            global_using_directives: Vec::new(),
            operator_functions: Map::default(),
            definitions_to_references: Map::default(),
            enclosing_definitions: Map::default(),
        }
    }

    /// The language version the compilation unit is analysed for.
    pub(crate) fn language_version(&self) -> LanguageVersion {
        self.language_version
    }

    pub(crate) fn get_scope_by_id(&self, scope_id: ScopeId) -> &Scope {
        self.scopes.get(scope_id.0).unwrap()
    }

    pub(crate) fn get_scope_mut(&mut self, scope_id: ScopeId) -> &mut Scope {
        self.scopes.get_mut(scope_id.0).unwrap()
    }

    pub(crate) fn scope_id_for_node_id(&self, node_id: NodeId) -> Option<ScopeId> {
        self.scopes_by_node_id.get(&node_id).copied()
    }

    pub(crate) fn scope_id_for_file_id(&self, file_id: &FileId) -> Option<ScopeId> {
        self.scopes_by_file_id.get(file_id).copied()
    }

    /// The `NodeId` of the immediately enclosing definition `node_id` is declared in.
    pub fn enclosing_definition_node_id(&self, node_id: NodeId) -> Option<NodeId> {
        self.enclosing_definitions.get(&node_id).copied()
    }

    pub(crate) fn insert_scope(&mut self, scope: Scope) -> ScopeId {
        let scope_id = ScopeId(self.scopes.len());

        if let Scope::File(file_scope) = &scope {
            let file_id = &file_scope.file_id;
            if self
                .scopes_by_file_id
                .insert(file_id.clone(), scope_id)
                .is_some()
            {
                unreachable!("attempt to insert duplicate file scope for {file_id}");
            }
        }

        // parameters scope don't have an associated node ID, so skip the
        // insertion in the lookup map
        if !matches!(scope, Scope::Parameters(_)) {
            let node_id = scope.node_id();
            if self.scopes_by_node_id.insert(node_id, scope_id).is_some() {
                unreachable!("attempt to insert duplicate file scope for node {node_id:?}");
            }
        }

        self.scopes.push(scope);
        scope_id
    }

    pub(crate) fn insert_definition_no_scope(&mut self, definition: Definition) {
        let node_id = definition.node_id();
        if self.definitions.contains_key(&node_id) {
            unreachable!("attempt to insert duplicate definition on node {node_id:?}");
        }
        self.definitions_by_identifier
            .insert(definition.identifier().id(), node_id);
        self.definitions.insert(node_id, definition);
    }

    pub(crate) fn insert_definition_in_scope(&mut self, definition: Definition, scope_id: ScopeId) {
        let node_id = definition.node_id();
        let symbol = definition.identifier().unparse().to_string();
        let scope = self.get_scope_mut(scope_id);
        scope.insert_definition(symbol, node_id);
        // Record the scope's owner as this definition's enclosing definition, if any.
        let enclosing_node_id = scope.node_id();
        if self.definitions.contains_key(&enclosing_node_id) {
            self.enclosing_definitions
                .insert(node_id, enclosing_node_id);
        }
        self.insert_definition_no_scope(definition);
    }

    pub fn find_definition_by_id(&self, node_id: NodeId) -> Option<&Definition> {
        self.definitions.get(&node_id)
    }

    pub fn find_definition_by_identifier_node_id(&self, node_id: NodeId) -> Option<&Definition> {
        self.definitions_by_identifier
            .get(&node_id)
            .and_then(|definition_id| self.definitions.get(definition_id))
    }

    /// The type wrapped by the user-defined value type `definition_id`, if it
    /// resolved.
    pub(crate) fn user_defined_value_target_type_id(
        &self,
        definition_id: NodeId,
    ) -> Option<TypeId> {
        let Definition::UserDefinedValueType(user_defined_value) =
            self.find_definition_by_id(definition_id)?
        else {
            return None;
        };
        user_defined_value.target_type_id
    }

    /// The value of `definition_id` if it is an initialized constant.
    pub(crate) fn constant_value(&self, definition_id: NodeId) -> Option<&ir::Expression> {
        self.find_definition_by_id(definition_id)?
            .as_constant_value()
    }

    /// The initialized constant the reference at `node_id` points at, if any.
    pub(crate) fn find_constant_definition_by_identifier_node_id(
        &self,
        node_id: NodeId,
    ) -> Option<NodeId> {
        self.find_reference_by_identifier_node_id(node_id)
            .map(|reference| self.follow_symbol_aliases(reference.resolution.clone()))
            .and_then(|resolution| resolution.as_definition_id())
            .filter(|definition_id| self.constant_value(*definition_id).is_some())
    }

    pub(crate) fn get_definition_mut(&mut self, node_id: NodeId) -> &mut Definition {
        self.definitions.get_mut(&node_id).unwrap()
    }

    pub(crate) fn insert_linearised_bases(
        &mut self,
        node_id: NodeId,
        linearised_bases: Vec<NodeId>,
    ) {
        if self
            .linearisations
            .insert(node_id, linearised_bases)
            .is_some()
        {
            unreachable!("Trying to linearised twice {node_id:?}");
        }
    }

    /// The linearisation of a contract, interface or library: the type itself,
    /// then its bases, most derived first. Empty for a type whose bases can't be linearised.
    ///
    /// Panics if `node_id` isn't a contract, interface or library.
    pub fn get_linearised_bases(&self, node_id: NodeId) -> &[NodeId] {
        self.linearisations
            .get(&node_id)
            .expect("p2 linearises every contract, interface and library")
    }

    #[cfg(test)]
    pub(crate) fn linearisations(&self) -> &Map<NodeId, Vec<NodeId>> {
        &self.linearisations
    }

    pub fn definitions(&self) -> &Map<NodeId, Definition> {
        &self.definitions
    }

    pub(crate) fn insert_reference(&mut self, reference: Reference) {
        let node_id = reference.node_id();
        if self.references.insert(node_id, reference).is_some() {
            unreachable!("attempt to insert duplicate reference on node {node_id:?}");
        }
    }

    /// Narrows the reference at `node_id` down to the single declaration or
    /// built-in its use selects, eg. the overload its arguments match. A
    /// reference whose position cannot use what it names goes through
    /// `Self::reject_reference` instead. As a rejected reference is always
    /// unresolved, this never touches one.
    pub(crate) fn fixup_reference(&mut self, node_id: NodeId, resolution: Resolution) {
        assert!(
            matches!(
                resolution,
                Resolution::Definition(_) | Resolution::BuiltIn(_)
            ),
            "attempt to fix up reference on node {node_id:?} to {resolution:?}"
        );
        let reference = self.references.get_mut(&node_id).unwrap();
        assert!(
            !matches!(reference.resolution, Resolution::Unresolved),
            "attempt to fix up unresolved reference on node {node_id:?}"
        );
        reference.resolution = resolution;
    }

    /// Leaves the reference at `node_id` unresolved, as its position cannot use
    /// what it names, which is reported. What it names, if anything, stays
    /// available to tooling, see `Self::find_resolution_including_rejected`.
    pub(crate) fn reject_reference(&mut self, node_id: NodeId) {
        let reference = self.references.get_mut(&node_id).unwrap();
        let resolution = std::mem::replace(&mut reference.resolution, Resolution::Unresolved);
        if !matches!(resolution, Resolution::Unresolved)
            && self
                .rejected_references
                .insert(node_id, resolution)
                .is_some()
        {
            unreachable!("attempt to reject reference on node {node_id:?} twice");
        }
    }

    pub fn find_reference_by_identifier_node_id(&self, node_id: NodeId) -> Option<&Reference> {
        self.references.get(&node_id)
    }

    /// Whether the position of the reference at `node_id` rejects what it
    /// names, which is reported.
    pub fn is_rejected_reference(&self, node_id: NodeId) -> bool {
        self.rejected_references.contains_key(&node_id)
    }

    /// What the reference at `node_id` names, even when its position rejects
    /// it. The analysis reads `Reference::resolution` instead.
    pub(crate) fn find_resolution_including_rejected(
        &self,
        node_id: NodeId,
    ) -> Option<&Resolution> {
        let resolution = &self.references.get(&node_id)?.resolution;
        Some(self.resolution_or_rejected(resolution, node_id))
    }

    /// `resolution`, or what the reference at `node_id` names if its position
    /// rejected it. Only an unresolved reference can have been rejected.
    fn resolution_or_rejected<'a>(
        &'a self,
        resolution: &'a Resolution,
        node_id: NodeId,
    ) -> &'a Resolution {
        match resolution {
            Resolution::Unresolved => self.rejected_references.get(&node_id).unwrap_or(resolution),
            _ => resolution,
        }
    }

    pub fn references(&self) -> &Map<NodeId, Reference> {
        &self.references
    }

    pub(crate) fn set_operator_function(&mut self, node_id: NodeId, definition_id: NodeId) {
        self.operator_functions.insert(node_id, definition_id);
    }

    /// The user-defined operator function the operator expression with
    /// `node_id` invokes, if it resolved to one.
    pub fn resolved_operator_function(&self, node_id: NodeId) -> Option<NodeId> {
        self.operator_functions.get(&node_id).copied()
    }

    /// Builds the reverse mapping from definitions to the references that name
    /// them, rejected ones included.
    pub(crate) fn update_definitions_to_references_index(&mut self) {
        let mut definitions: Map<NodeId, Vec<NodeId>> =
            Map::default_with_capacity(self.definitions.len());
        for (reference_id, reference) in &self.references {
            match self.resolution_or_rejected(&reference.resolution, *reference_id) {
                Resolution::Definition(node_id) => {
                    if let Some(references) = definitions.get_mut(node_id) {
                        references.push(*reference_id);
                    } else {
                        definitions.insert(*node_id, vec![*reference_id]);
                    }
                }
                Resolution::Ambiguous(_) | Resolution::BuiltIn(_) | Resolution::Unresolved => {}
            }
        }
        self.definitions_to_references = definitions;
    }

    /// The references that name the definition `node_id`, including those
    /// whose position rejects it, which are left unresolved for the analysis.
    pub fn get_references_by_definition_id(&self, node_id: NodeId) -> Vec<NodeId> {
        self.definitions_to_references
            .get(&node_id)
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn insert_assembly_block(&mut self, block: AssemblyBlock) {
        let node_id = block.ir_node.id();
        if self.assembly_blocks.insert(node_id, block).is_some() {
            unreachable!("attempt to insert duplicate assembly block on node {node_id:?}");
        }
    }

    #[cfg(test)]
    pub(crate) fn assembly_blocks(&self) -> &Map<NodeId, AssemblyBlock> {
        &self.assembly_blocks
    }

    /// Moves the collected `assembly` blocks out of the binder (leaving it
    /// empty). This lets `p6_resolve_yul` iterate and mutate the blocks in
    /// place while still holding a mutable borrow of the rest of the binder.
    /// The blocks must be returned with `restore_assembly_blocks` once
    /// processed.
    pub(crate) fn take_assembly_blocks(&mut self) -> Map<NodeId, AssemblyBlock> {
        std::mem::take(&mut self.assembly_blocks)
    }

    pub(crate) fn restore_assembly_blocks(&mut self, assembly_blocks: Map<NodeId, AssemblyBlock>) {
        self.assembly_blocks = assembly_blocks;
    }

    /// The Solidity definitions referenced from within the `assembly` block
    /// keyed by `node_id` (the `AssemblyStatement`'s `NodeId`). Empty if there
    /// is no such block.
    pub fn assembly_block_referenced_definitions(&self, node_id: NodeId) -> &[NodeId] {
        self.assembly_blocks
            .get(&node_id)
            .map(|block| block.solidity_references.as_slice())
            .unwrap_or_default()
    }

    pub(crate) fn insert_using_directive_in_scope(
        &mut self,
        directive: UsingDirective,
        scope_id: ScopeId,
    ) {
        let scope = self.get_scope_mut(scope_id);
        match scope {
            Scope::Contract(contract_scope) => contract_scope.using_directives.push(directive),
            Scope::File(file_scope) => file_scope.using_directives.push(directive),
            _ => unreachable!("cannot insert a using directive in scope {scope_id:?}"),
        }
    }

    pub(crate) fn insert_global_using_directive(&mut self, directive: UsingDirective) {
        self.global_using_directives.push(directive);
    }

    pub(crate) fn get_global_using_directives(&self) -> impl Iterator<Item = &UsingDirective> {
        self.global_using_directives.iter()
    }

    pub(crate) fn get_using_directives_in_scope(
        &self,
        scope_id: ScopeId,
    ) -> impl Iterator<Item = &UsingDirective> {
        self.get_scope_by_id(scope_id).get_using_directives()
    }

    /// The typing registered for `node_id`, borrowed: a `Typing` is 32 bytes
    /// and owns a `Vec` when it holds an overload set, and this is looked up on
    /// nearly every expression. Callers that need to keep one clone it.
    pub fn node_typing(&self, node_id: NodeId) -> &Typing {
        self.node_typing
            .get(&node_id)
            .unwrap_or(&Typing::UNRESOLVED)
    }

    /// The type the function declared at `definition_id` is called through by
    /// selector: external, with `calldata` locations changed to `memory`.
    /// `None` when nothing selects on it: it is not a function, or it is
    /// internal or private, or a constructor, fallback or receive.
    pub fn externalized_type_of_function(
        &self,
        types: &TypeRegistry,
        definition_id: NodeId,
    ) -> Option<TypeId> {
        let Some(Definition::Function(function_definition)) =
            self.find_definition_by_id(definition_id)
        else {
            return None;
        };
        if !function_definition.ir_node.is_externally_visible() {
            return None;
        }
        // p3 externalizes each externally visible `Regular` function, and
        // only those, so a constructor, fallback or receive finds nothing.
        types.externalized_function_type_id(self.node_typing(definition_id).as_type_id()?)
    }

    /// The common operand typing recorded for the comparison at `node_id`,
    /// borrowed for the same reason as [`Self::node_typing`].
    pub fn common_operand_typing(&self, node_id: NodeId) -> &Typing {
        self.common_operand_typing
            .get(&node_id)
            .unwrap_or(&Typing::UNRESOLVED)
    }

    pub(crate) fn set_node_type(&mut self, node_id: NodeId, type_id: Option<TypeId>) {
        let typing = if let Some(type_id) = type_id {
            Typing::Resolved(type_id)
        } else {
            Typing::Unresolved
        };
        self.set_node_typing(node_id, typing);
    }

    pub(crate) fn set_node_typing(&mut self, node_id: NodeId, typing: Typing) {
        let previous_typing = self.node_typing.insert(node_id, typing);
        if previous_typing.is_some() {
            unreachable!("typing information for node {node_id:?} already set");
        }
    }

    /// Overwrites a node's typing that was already set, used when a later step
    /// refines it (eg. narrowing an `Undetermined` call operand to the selected
    /// overload). Unlike [`Self::set_node_typing`], an existing typing is
    /// expected.
    pub(crate) fn update_node_typing(&mut self, node_id: NodeId, typing: Typing) {
        let previous_typing = self.node_typing.insert(node_id, typing);
        debug_assert!(
            previous_typing.is_some(),
            "update_node_typing called on node {node_id:?} with no existing typing"
        );
    }

    pub(crate) fn set_common_operand_type(&mut self, node_id: NodeId, type_id: Option<TypeId>) {
        let typing = if let Some(type_id) = type_id {
            Typing::Resolved(type_id)
        } else {
            Typing::Unresolved
        };
        let previous_typing = self.common_operand_typing.insert(node_id, typing);
        if previous_typing.is_some() {
            unreachable!("common operand typing for node {node_id:?} already set");
        }
    }

    // File scope resolution context

    /// Every file scope, in the order the files were visited.
    pub(crate) fn file_scopes(&self) -> impl Iterator<Item = &FileScope> {
        self.scopes.iter().filter_map(|scope| match scope {
            Scope::File(file_scope) => Some(file_scope),
            _ => None,
        })
    }

    pub(crate) fn get_file_scope(&self, file_id: &FileId) -> &FileScope {
        self.scopes_by_file_id
            .get(file_id)
            .and_then(|scope_id| self.scopes.get(scope_id.0))
            .and_then(|scope| match scope {
                Scope::File(file_scope) => Some(file_scope),
                _ => None,
            })
            .unwrap()
    }

    pub(crate) fn get_parameters_scope_for_definition(
        &self,
        definition_id: NodeId,
    ) -> Option<ScopeId> {
        match self.find_definition_by_id(definition_id)? {
            Definition::Contract(contract_definition) => {
                contract_definition.constructor_parameters_scope_id
            }
            Definition::Error(error_definition) => Some(error_definition.parameters_scope_id),
            Definition::Event(event_definition) => Some(event_definition.parameters_scope_id),
            Definition::Function(function_definition) => {
                Some(function_definition.parameters_scope_id)
            }
            Definition::Modifier(modifier_definition) => {
                Some(modifier_definition.parameters_scope_id)
            }
            Definition::StateVariable(state_variable_definition) => state_variable_definition
                .getter
                .as_ref()
                .map(|getter| getter.parameters_scope_id),
            Definition::Struct(_) => self.scope_id_for_node_id(definition_id),
            _ => None,
        }
    }

    /// Records the types already computed for `parameters` in the parameters
    /// scope of `definition_id`, for overload disambiguation and argument
    /// checks.
    pub(crate) fn set_parameter_types_of_definition(
        &mut self,
        definition_id: NodeId,
        parameters: &ir::Parameters,
    ) {
        let Some(parameters_scope_id) = self.get_parameters_scope_for_definition(definition_id)
        else {
            unreachable!("definition does not have an associated parameters scope");
        };
        self.set_parameter_types(parameters_scope_id, parameters);
    }

    /// Records the types already computed for `parameters` in the parameters
    /// scope `parameters_scope_id`.
    pub(crate) fn set_parameter_types(
        &mut self,
        parameters_scope_id: ScopeId,
        parameters: &ir::Parameters,
    ) {
        let parameter_types: Vec<_> = parameters
            .iter()
            .map(|parameter| self.node_typing(parameter.id()).as_type_id())
            .collect();
        let Scope::Parameters(parameters_scope) = self.get_scope_mut(parameters_scope_id) else {
            unreachable!("scope is not a ParametersScope");
        };
        parameters_scope.set_parameter_types(&parameter_types);
    }

    /// The ordered parameters of the callable `definition_id`: a function,
    /// modifier, constructor (via its contract), event, error, or a public
    /// state variable's getter. `None` for anything else, including structs, whose
    /// members are not held as parameters.
    pub fn get_parameters_for_definition(&self, definition_id: NodeId) -> Option<&[ParameterSlot]> {
        let scope_id = self.get_parameters_scope_for_definition(definition_id)?;
        match self.get_scope_by_id(scope_id) {
            Scope::Parameters(parameters_scope) => Some(&parameters_scope.parameters),
            _ => None,
        }
    }
}
