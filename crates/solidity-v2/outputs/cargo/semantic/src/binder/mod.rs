use std::collections::VecDeque;

use slang_solidity_v2_common::collections::{DefaultWithCapacity, Map, Set};
use slang_solidity_v2_common::files::FileId;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;
use smallvec::{SmallVec, smallvec};

use super::built_ins::InternalBuiltIn;
use super::types::TypeId;

mod assembly;
mod capacities;
mod definitions;
mod references;
mod scopes;

pub(crate) use assembly::AssemblyBlock;
pub(crate) use capacities::BinderCapacities;
pub(crate) use definitions::{
    ContractDefinition, InterfaceDefinition, ResolvedDefinitions, StructDefinition,
};
pub use definitions::{Definition, RecursionKind, StateVariableGetter};
pub use references::{Reference, Resolution};
use scopes::ContractScope;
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

/// This controls visibility filtering and how to use the linearisation when
/// performing a contract scope resolution.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ResolveOptions {
    /// Use all the linearised bases in order for an internal lookup.
    Internal,
    /// Use all the linearised bases for an external lookup.
    External,
    /// Use all bases and only excludes private members in bases types (used for
    /// identifier paths, eg. type names).
    Qualified,
    /// Only the contract's own members, reached through its name used as a
    /// value (eg. `emit C.E()` or `C.f.selector`): neither a private member
    /// nor a modifier, not even from within the contract itself.
    Declared,
    /// Starts at `node_id` and proceeds in order for an external lookup.
    This(NodeId),
    /// Starts at the contract _following_ `node_id` (ie. its parent) for an
    /// internal lookup.
    Super(NodeId),
}

impl ResolveOptions {
    /// Whether a lookup under these options can see `definition`, declared in
    /// the contract being searched (`in_own_contract`) or in one of its bases.
    fn can_see(self, definition: &Definition, in_own_contract: bool) -> bool {
        match self {
            Self::Internal => {
                if in_own_contract {
                    definition.is_private_or_internally_visible()
                } else {
                    definition.is_internally_visible()
                }
            }
            Self::Qualified => {
                in_own_contract
                    || definition.is_internally_visible()
                    || definition.is_externally_visible()
            }
            Self::Declared => {
                !definition.is_private() && !matches!(definition, Definition::Modifier(_))
            }
            Self::This(_) | Self::External => definition.is_externally_visible(),
            // `super` reaches the implemented functions of the bases, and
            // nothing else: not unimplemented functions, state variables,
            // constants, or type definitions.
            Self::Super(_) => {
                definition.is_implemented_function() && definition.is_internally_visible()
            }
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

    pub fn get_linearised_bases(&self, node_id: NodeId) -> Option<&Vec<NodeId>> {
        self.linearisations.get(&node_id)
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
        if !matches!(resolution, Resolution::Unresolved) {
            self.insert_rejected_resolution(node_id, resolution);
        }
    }

    /// Records what the unresolved reference at `node_id` names, when its
    /// position hides every declaration found, which is reported on its own.
    pub(crate) fn insert_rejected_resolution(&mut self, node_id: NodeId, resolution: Resolution) {
        assert!(
            matches!(self.references[&node_id].resolution, Resolution::Unresolved),
            "attempt to reject resolved reference on node {node_id:?}"
        );
        if self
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
    #[inline]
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

    /// Precompute each [`FileScope::default_import_closure`]: the set of file
    /// scopes a file-scope symbol lookup must search (the file itself plus
    /// every file transitively reachable through its default imports).
    /// This lets [`Self::resolve_in_file_scope`] do a flat scan instead
    /// of a fresh breadth-first walk on every lookup.
    pub(crate) fn precompute_default_import_closures(&mut self) {
        let file_scope_ids: Vec<ScopeId> = self
            .scopes
            .iter()
            .filter_map(|scope| match scope {
                Scope::File(file_scope) if !file_scope.default_imports.is_empty() => {
                    self.scope_id_for_file_id(&file_scope.file_id)
                }
                _ => None,
            })
            .collect();

        for file_scope_id in file_scope_ids {
            let closure = self.compute_file_import_closure(file_scope_id);
            let Scope::File(file_scope) = self.get_scope_mut(file_scope_id) else {
                unreachable!("scope id should be a file scope");
            };
            file_scope.default_import_closure = closure;
        }
    }

    /// Walks the default-import graph breadth-first from `file_scope_id` (a file
    /// scope), returning the reachable file scope ids in first-visit order and
    /// starting with `file_scope_id` itself.
    fn compute_file_import_closure(&self, file_scope_id: ScopeId) -> Vec<ScopeId> {
        let mut closure = Vec::new();
        let mut visited = Set::default();
        let mut queue = VecDeque::from_iter([file_scope_id]);

        while let Some(file_scope_id) = queue.pop_front() {
            if !visited.insert(file_scope_id) {
                continue;
            }

            let Scope::File(file_scope) = self.get_scope_by_id(file_scope_id) else {
                unreachable!("default import closure should only reach file scopes");
            };
            closure.push(file_scope_id);

            for import in &file_scope.default_imports {
                if let Some(imported_scope_id) = self.scope_id_for_file_id(&import.file_id) {
                    queue.push_back(imported_scope_id);
                }
            }
        }

        closure
    }

    // Resolving a symbol in a file scope is special because of default imports.
    // We want to find *all* definitions with the given symbol reachable from
    // the file.
    fn resolve_in_file_scope(&self, file_scope: &FileScope, symbol: &str) -> Resolution {
        // Fast path: with no default imports the file's own scope is the whole
        // search set, so resolve with a single map lookup and no traversal:
        if file_scope.default_imports.is_empty() {
            return Resolution::from(file_scope.lookup_symbol(symbol));
        }

        // Otherwise scan the precomputed transitive default-import closure
        // (which starts with this file's own scope), collecting every match.
        assert!(
            !file_scope.default_import_closure.is_empty(),
            "FileScope::default_import_closure should be precomputed"
        );

        let mut found_definitions = DefinitionIds::new();
        for scope_id in &file_scope.default_import_closure {
            let Scope::File(imported_scope) = self.get_scope_by_id(*scope_id) else {
                unreachable!("default import closure should only contain file scopes");
            };
            found_definitions.extend_from_slice(imported_scope.lookup_symbol(symbol));
        }
        Resolution::from(found_definitions)
    }

    fn resolve_in_contract_scope_internal(
        &self,
        contract_scope: &ContractScope,
        symbol: &str,
        options: ResolveOptions,
    ) -> Resolution {
        // Libraries are not linearised, and neither is a contract whose bases
        // failed to linearise: only the scope's own members can be searched.
        let Some(linearisations) = self.linearisations.get(&contract_scope.node_id) else {
            return self.resolve_in_own_contract_scope(contract_scope, symbol, options);
        };
        // Search for the symbol in the linearised bases *in-order*.
        let linearisations = match options {
            ResolveOptions::Internal | ResolveOptions::External | ResolveOptions::Qualified => {
                linearisations.as_slice()
            }
            ResolveOptions::Declared => {
                return self.resolve_in_own_contract_scope(contract_scope, symbol, options);
            }
            ResolveOptions::This(node_id) => {
                if let Some(index) = linearisations.iter().position(|id| *id == node_id) {
                    &linearisations[index..]
                } else {
                    return Resolution::Unresolved;
                }
            }
            ResolveOptions::Super(node_id) => {
                if let Some(index) = linearisations.iter().position(|id| *id == node_id) {
                    &linearisations[index + 1..]
                } else {
                    return Resolution::Unresolved;
                }
            }
        };
        let mut results = DefinitionIds::new();
        // How many of `results` the most derived base that declares the
        // symbol at all contributed; they are a prefix, in that order.
        let mut most_derived_count = 0;
        for (index, node_id) in linearisations.iter().enumerate() {
            let Some(base_scope_id) = self.scope_id_for_node_id(*node_id) else {
                continue;
            };
            let Scope::Contract(base_contract_scope) = self.get_scope_by_id(base_scope_id) else {
                unreachable!("expected the scope of a base contract to be a ContractScope");
            };
            let Some(definitions) = base_contract_scope.definitions.get(symbol) else {
                continue;
            };
            for definition_id in definitions {
                if options.can_see(&self.definitions[definition_id], index == 0) {
                    results.push(*definition_id);
                }
            }
            if most_derived_count == 0 {
                most_derived_count = results.len();
            }
        }

        // A bare name whose most derived candidate is a state variable
        // denotes it, hiding same-named functions inherited from a base.
        // Those stay reachable qualified or externally, which resolve
        // under the other options. Only the bases are dropped, so a name
        // redeclared within one contract stays ambiguous.
        if results.len() > most_derived_count
            && matches!(options, ResolveOptions::Internal)
            && let Some(definition_id) = results.first()
            && matches!(
                self.definitions.get(definition_id),
                Some(Definition::StateVariable(_) | Definition::Constant(_))
            )
        {
            results.truncate(most_derived_count);
        }

        Resolution::from(results)
    }

    /// Resolves `symbol` among the members `contract_scope` declares itself,
    /// without its bases, filtered by what `options` can see.
    fn resolve_in_own_contract_scope(
        &self,
        contract_scope: &ContractScope,
        symbol: &str,
        options: ResolveOptions,
    ) -> Resolution {
        let Some(definitions) = contract_scope.definitions.get(symbol) else {
            return Resolution::Unresolved;
        };
        // A qualified lookup sees all of a scope's own members.
        let can_see =
            |definition_id: &NodeId| options.can_see(&self.definitions[definition_id], true);
        // NOTE(perf): the double check if we need to filter is cheaper than
        // always copying and collecting the results.
        if matches!(options, ResolveOptions::Qualified) || definitions.iter().all(can_see) {
            Resolution::from(definitions.as_slice())
        } else {
            let results: DefinitionIds = definitions.iter().copied().filter(can_see).collect();
            Resolution::from(results)
        }
    }

    // This function attempts to lexically resolve `symbol` starting from the
    // given scope. Certain scopes can delegate to their "parent" scopes if
    // the symbol is not found there.
    pub(crate) fn resolve_in_scope(&self, scope_id: ScopeId, symbol: &str) -> Resolution {
        let scope = self.get_scope_by_id(scope_id);
        match scope {
            Scope::Block(block_scope) => block_scope.lookup_definition(symbol).map_or_else(
                || self.resolve_in_scope(block_scope.parent_scope_id, symbol),
                Resolution::Definition,
            ),
            Scope::Chained(chained_scope) => chained_scope.lookup_definition(symbol).map_or_else(
                || self.resolve_in_scope(chained_scope.parent_scope_id, symbol),
                Resolution::Definition,
            ),
            Scope::Contract(contract_scope) => {
                self.resolve_in_contract_scope_internal(
                    contract_scope,
                    symbol,
                    ResolveOptions::Internal,
                )
                .or_else(|| {
                    // Otherwise, delegate to the containing file scope.
                    self.resolve_in_scope(contract_scope.file_scope_id, symbol)
                })
            }
            Scope::Enum(enum_scope) => enum_scope.definitions.get(symbol).into(),
            Scope::File(file_scope) => self.resolve_in_file_scope(file_scope, symbol),
            Scope::Function(function_scope) => function_scope
                .definitions
                .get(symbol)
                .copied()
                .map_or_else(
                    || self.resolve_in_scope(function_scope.parameters_scope_id, symbol),
                    Resolution::Definition,
                )
                .or_else(|| self.resolve_in_scope(function_scope.parent_scope_id, symbol)),
            Scope::Parameters(parameters_scope) => {
                parameters_scope.lookup_definition(symbol).into()
            }
            Scope::Signature(signature_scope) => self
                .resolve_in_scope(signature_scope.parameters_scope_id, symbol)
                .or_else(|| self.resolve_in_scope(signature_scope.parent_scope_id, symbol)),
            Scope::Struct(struct_scope) => struct_scope.definitions.get(symbol).into(),
            Scope::Using(using_scope) => using_scope
                .symbols
                .get(symbol)
                .map_or(Resolution::Unresolved, |definitions| {
                    Resolution::from(definitions.as_slice())
                }),
            Scope::YulBlock(yul_block_scope) => yul_block_scope
                .definitions
                .get(symbol)
                .copied()
                .map_or_else(
                    || self.resolve_in_scope(yul_block_scope.parent_scope_id, symbol),
                    Resolution::Definition,
                ),
            Scope::YulFunction(yul_function_scope) => {
                // TODO(validation) SDR[17]: when delegating to the parent scope, we
                // cannot resolve to a Yul variable defined in a parent block
                yul_function_scope
                    .definitions
                    .get(symbol)
                    .copied()
                    .map_or_else(
                        || self.resolve_in_scope(yul_function_scope.parent_scope_id, symbol),
                        Resolution::Definition,
                    )
            }
        }
    }

    /// Precompute `resolved_definitions` for every `ImportedSymbolDefinition`: the
    /// declaration(s) the symbol ultimately names, with any intermediate aliases
    /// followed.
    ///
    /// `imported_symbol_ids` are the `Definition::ImportedSymbol` node ids,
    /// gathered by the caller as it declared them.
    ///
    /// Must run once every file scope is populated and the default-import
    /// closures are in place, since following an alias resolves symbols in
    /// other files' scopes.
    pub(crate) fn precompute_imported_symbol_definitions(
        &mut self,
        imported_symbol_ids: &[NodeId],
    ) {
        for &imported_symbol_id in imported_symbol_ids {
            let definitions = self.find_imported_symbol_definitions(imported_symbol_id);
            let Definition::ImportedSymbol(imported_symbol) =
                self.get_definition_mut(imported_symbol_id)
            else {
                unreachable!("Definition {imported_symbol_id:?} is not an imported symbol");
            };
            imported_symbol.resolved_definitions = definitions;
        }
    }

    /// Resolves the import chain starting at `imported_symbol_id` down to the
    /// declaration(s) it names, by resolving each symbol in the scope of the
    /// file it was imported from. A symbol that resolves to nothing, or whose
    /// chain closes a cycle, yields no targets.
    fn find_imported_symbol_definitions(&self, imported_symbol_id: NodeId) -> ResolvedDefinitions {
        let mut working_set: DefinitionIds = smallvec![imported_symbol_id];
        let mut found_ids = ResolvedDefinitions::new();
        // Using a `SmallVec` here rather than a `Set` as the number of walked
        // IDs is expected to be small and a linear scan is cheaper than hashing
        let mut seen_ids = DefinitionIds::new();

        while let Some(definition_id) = working_set.pop() {
            if seen_ids.contains(&definition_id) {
                // we already processed this definition
                continue;
            }
            seen_ids.push(definition_id);
            let Some(definition) = self.find_definition_by_id(definition_id) else {
                unreachable!("Definition {definition_id:?} does not exist");
            };
            if let Definition::ImportedSymbol(imported_symbol) = definition {
                // follow the imported symbol and expand the working set
                let Some(scope_id) = imported_symbol
                    .resolved_file_id
                    .as_ref()
                    .and_then(|file_id| self.scope_id_for_file_id(file_id))
                else {
                    continue;
                };
                match self.resolve_in_scope(scope_id, &imported_symbol.symbol) {
                    Resolution::Definition(id) => working_set.push(id),
                    Resolution::Ambiguous(ids) => working_set.extend(ids),
                    Resolution::Unresolved | Resolution::BuiltIn(_) => {}
                }
            } else {
                found_ids.push(definition_id);
            }
        }

        // reverse the result to maintain the original ordering, since we
        // resolved from last to first in the loop above
        found_ids.reverse();
        found_ids
    }

    /// The declarations `definition_id` ultimately names when it is an imported
    /// symbol, or `None` when it is any other kind of definition (or no
    /// definition at all). An imported symbol that resolves to nothing yields
    /// an empty slice, which is distinct from `None`.
    pub(crate) fn imported_symbol_definitions(
        &self,
        definition_id: NodeId,
    ) -> Option<&ResolvedDefinitions> {
        match self.find_definition_by_id(definition_id) {
            Some(Definition::ImportedSymbol(imported_symbol)) => {
                Some(&imported_symbol.resolved_definitions)
            }
            _ => None,
        }
    }

    /// The one declaration `resolution` names once symbol aliases are
    /// followed, or `None` when it names none or several.
    pub(crate) fn find_resolved_definition(&self, resolution: &Resolution) -> Option<&Definition> {
        match resolution {
            Resolution::Definition(id) => match self.find_definition_by_id(*id)? {
                Definition::ImportedSymbol(imported_symbol) => {
                    match imported_symbol.resolved_definitions.as_slice() {
                        [target_id] => self.find_definition_by_id(*target_id),
                        _ => None,
                    }
                }
                definition => Some(definition),
            },
            Resolution::Ambiguous(_) => self
                .follow_symbol_aliases(resolution.clone())
                .as_definition_id()
                .and_then(|id| self.find_definition_by_id(id)),
            Resolution::Unresolved | Resolution::BuiltIn(_) => None,
        }
    }

    // If the resolution points to definitions that are symbols aliases (eg.
    // import deconstruction symbols) this function will replace them with the
    // declarations they name and return an appropriate resulting resolution.
    // Ambiguities and missing definitions can occur along the followed aliases,
    // so there is no guarantee that a `Resolved` resolution will yield another
    // `Resolved` resolution.
    pub(crate) fn follow_symbol_aliases(&self, resolution: Resolution) -> Resolution {
        match resolution {
            Resolution::Definition(id) => match self.imported_symbol_definitions(id) {
                // Rebuilding from the precomputed targets is a slice read: the
                // chain was already walked in
                // `precompute_imported_symbol_definitions`.
                Some(targets) => Resolution::from(targets.as_slice()),
                None => resolution,
            },
            Resolution::Ambiguous(ref ids) => {
                if !ids
                    .iter()
                    .any(|&id| self.imported_symbol_definitions(id).is_some())
                {
                    // No imported symbol to substitute, so the declarations
                    // already are the answer. Skip rebuilding the set, which
                    // is not free even when it changes nothing: it scans for
                    // duplicates and allocates a fresh payload.
                    return resolution;
                }

                // Each alias contributes its targets in its own place, so the
                // surviving declarations keep the order they resolved in.
                // Duplicates are dropped, since the same declaration can be
                // reached both directly and through an alias.
                let mut found_ids = DefinitionIds::with_capacity(ids.len());
                let mut push_unique = |id: NodeId| {
                    if !found_ids.contains(&id) {
                        found_ids.push(id);
                    }
                };

                for &id in ids {
                    match self.imported_symbol_definitions(id) {
                        Some(targets) => {
                            for target_id in targets {
                                push_unique(*target_id);
                            }
                        }
                        None => push_unique(id),
                    }
                }
                Resolution::from(found_ids)
            }
            Resolution::Unresolved | Resolution::BuiltIn(_) => resolution,
        }
    }

    // Resolution in this function is strictly limited to the given scope, and
    // will only work in scope types that can work as a namespace only (eg.
    // block scopes and other lexical scopes don't)
    pub(crate) fn resolve_in_scope_as_namespace(
        &self,
        scope_id: ScopeId,
        symbol: &str,
    ) -> Resolution {
        let scope = self.get_scope_by_id(scope_id);
        match scope {
            Scope::Contract(contract_scope) => self.resolve_in_contract_scope_internal(
                contract_scope,
                symbol,
                ResolveOptions::Qualified,
            ),
            Scope::Enum(enum_scope) => enum_scope.definitions.get(symbol).into(),
            Scope::File(file_scope) => {
                // We can get here by a file named file import
                self.resolve_in_file_scope(file_scope, symbol)
            }
            Scope::Struct(struct_scope) => struct_scope.definitions.get(symbol).into(),
            Scope::Using(using_scope) => using_scope
                .symbols
                .get(symbol)
                .map_or(Resolution::Unresolved, |definitions| {
                    Resolution::from(definitions.as_slice())
                }),
            Scope::Parameters(parameters_scope) => {
                parameters_scope.lookup_definition(symbol).into()
            }

            Scope::Block(_)
            | Scope::Chained(_)
            | Scope::Function(_)
            | Scope::Signature(_)
            | Scope::YulBlock(_)
            | Scope::YulFunction(_) => Resolution::Unresolved,
        }
    }

    /// Resolves `symbol` strictly in the scope denoted by `scope_id`, without
    /// delegating to parent scopes or inherited contracts/interfaces. This is
    /// used when resolving members in an identifier path in a value context
    /// (eg. `emit C.E()`, or `C.f.selector`) as opposed to a typing context
    /// (eg. `C.S var`) where the member is searched in all inherited bases.
    /// See `ResolveOptions::Declared` for what a contract exposes this way.
    pub(crate) fn resolve_in_scope_as_expression_member(
        &self,
        scope_id: ScopeId,
        symbol: &str,
    ) -> Resolution {
        match self.get_scope_by_id(scope_id) {
            Scope::Contract(contract_scope) => {
                self.resolve_in_own_contract_scope(contract_scope, symbol, ResolveOptions::Declared)
            }
            _ => self.resolve_in_scope_as_namespace(scope_id, symbol),
        }
    }

    pub(crate) fn resolve_in_contract_scope(
        &self,
        scope_id: ScopeId,
        symbol: &str,
        options: ResolveOptions,
    ) -> Resolution {
        let scope = self.get_scope_by_id(scope_id);
        if let Scope::Contract(contract_scope) = scope {
            self.resolve_in_contract_scope_internal(contract_scope, symbol, options)
        } else {
            Resolution::Unresolved
        }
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
