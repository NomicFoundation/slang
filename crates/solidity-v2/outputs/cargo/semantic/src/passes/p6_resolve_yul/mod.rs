use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::resolution::{
    BuiltInRedeclaration, ExternalDeclarationShadowing, IdentifierRedeclaration,
};
use slang_solidity_v2_common::diagnostics::kinds::semantic::YulReservedIdentifier;
use slang_solidity_v2_common::evm_targets::EvmTarget;
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::{NodeIdentity, TextRange};

use crate::binder::{AssemblyBlock, Binder, Definition, Scope, ScopeId};
use crate::context::FileNodeMapper;
use crate::passes::common::node_location;
use crate::types::TypeRegistry;

mod conflicts;
mod literal_checks;
mod reference_checks;
mod resolution;
mod structure_checks;
mod values;
mod visitor;

use conflicts::YulConflict;
use resolution::YulIdentifierUse;
use structure_checks::YulForLoopClause;

/// This pass processes all Yul/`assembly` code. In a single traversal it both
/// collects Yul definitions and scopes (creating `YulBlockScope`/
/// `YulFunctionScope`, hoisting Yul function names) and resolves Yul identifier
/// references. Both can happen together because Yul functions are hoisted, and
/// Yul resolution needs neither type nor linearisation information for its own
/// definitions.
///
/// It runs after `p3_type_definitions`/`p4_compute_linearisations` because
/// `filter_overridden_definitions` consults function typing when a Yul
/// identifier resolves to an ambiguous set of Solidity functions.
///
/// Assembly blocks are isolated: Yul scopes only chain *up* into the enclosing
/// Solidity scopes (so Yul can reference Solidity declarations), but no Solidity
/// scope ever points into a Yul scope, and nothing outside an assembly block
/// references a Yul definition.
pub fn run(
    binder: &mut Binder,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    types: &TypeRegistry,
    file_node_mapper: &FileNodeMapper,
    diagnostics: &mut DiagnosticCollection,
) {
    // The `assembly` blocks were collected in `p1_collect_definitions` (each
    // with its enclosing Solidity scope), so we only process those branches
    // instead of walking every file's full IR tree.
    //
    // Take ownership of the blocks out of the binder so we can mutate each one
    // in place (recording its referenced definitions) while still holding a
    // mutable borrow of the rest of the binder. They're returned afterwards.
    let mut assembly_blocks = binder.take_assembly_blocks();
    // Shared by every block, which leaves it empty, to allocate it once.
    let mut expression_values = Vec::new();
    for block in assembly_blocks.values_mut() {
        Pass::visit_assembly_statement(
            binder,
            language_version,
            evm_target,
            types,
            file_node_mapper,
            diagnostics,
            &mut expression_values,
            block,
        );
    }
    binder.restore_assembly_blocks(assembly_blocks);
}

struct Pass<'a> {
    file_node_mapper: &'a FileNodeMapper,
    language_version: LanguageVersion,
    evm_target: EvmTarget,
    // We don't need to chain Yul scopes, so `ScopeId` is enough to track the scope stack
    scope_stack: Vec<ScopeId>,
    binder: &'a mut Binder,
    types: &'a TypeRegistry,
    diagnostics: &'a mut DiagnosticCollection,
    /// Distinct Solidity definitions referenced anywhere in the assembly block
    /// being processed, recorded in place as its Yul paths are resolved.
    solidity_references: &'a mut Vec<NodeId>,
    /// Which for-loop clause the traversal is currently inside, used to
    /// validate the placement of `break`/`continue` keywords.
    for_loop_clause: YulForLoopClause,
    /// The `for_loop_clause` active around each Yul function definition the
    /// traversal is currently nested inside: saved when entering a function
    /// (which resets the clause) and restored when leaving it. One entry per
    /// enclosing function, so its depth also tells whether we're inside any
    /// function, used to validate the placement of `leave` keywords.
    function_clause_stack: Vec<YulForLoopClause>,
    /// Unresolved Yul identifiers, reported after the traversal.
    unresolved_identifiers: Vec<(ir::Identifier, ScopeId, YulIdentifierUse)>,
    /// The number of values each expression visited gives, `None` for one
    /// that is no value, until the call or statement using it is checked.
    expression_values: &'a mut Vec<Option<usize>>,
}

impl<'a> Pass<'a> {
    /// Processes a single `assembly` block, recording the distinct Solidity
    /// definitions it references directly into the block.
    #[allow(clippy::too_many_arguments)]
    fn visit_assembly_statement(
        binder: &'a mut Binder,
        language_version: LanguageVersion,
        evm_target: EvmTarget,
        types: &'a TypeRegistry,
        file_node_mapper: &'a FileNodeMapper,
        diagnostics: &'a mut DiagnosticCollection,
        expression_values: &'a mut Vec<Option<usize>>,
        block: &'a mut AssemblyBlock,
    ) {
        // Split the borrow of the block: we traverse the (immutable) Yul body
        // while recording referenced definitions into its `solidity_references`.
        let AssemblyBlock {
            ir_node,
            enclosing_scope_id,
            solidity_references,
        } = block;
        let mut pass = Self {
            file_node_mapper,
            language_version,
            evm_target,
            // Seed the stack with the enclosing Solidity scope (created in p1)
            // so the block's Yul scope parents correctly and Yul identifiers
            // chain up into the enclosing Solidity definitions.
            scope_stack: vec![*enclosing_scope_id],
            binder,
            types,
            diagnostics,
            solidity_references,
            for_loop_clause: YulForLoopClause::None,
            function_clause_stack: Vec::new(),
            unresolved_identifiers: Vec::new(),
            expression_values,
        };
        ir::visitor::accept_yul_block(&ir_node.body, &mut pass);
        // Only the seeded enclosing scope should remain.
        assert_eq!(pass.scope_stack.len(), 1);
        assert!(pass.expression_values.is_empty());
        pass.report_unresolved_yul_identifiers();
    }

    // Creates a brand-new scope (used for the Yul scopes this pass owns) and
    // pushes it onto the stack.
    fn enter_scope(&mut self, scope: Scope) -> ScopeId {
        let scope_id = self.binder.insert_scope(scope);
        self.scope_stack.push(scope_id);
        scope_id
    }

    // Re-enters a scope already created in p1 (the Yul for-loop initialization
    // block when revisited).
    fn enter_scope_for_node_id(&mut self, node_id: NodeId) {
        let scope_id = self.binder.scope_id_for_node_id(node_id).unwrap();
        self.scope_stack.push(scope_id);
    }

    fn leave_scope_for_node_id(&mut self, node_id: NodeId) {
        let Some(scope_id) = self.scope_stack.pop() else {
            unreachable!("attempt to pop an empty scope stack");
        };
        assert_eq!(scope_id, self.binder.scope_id_for_node_id(node_id).unwrap());
    }

    fn current_scope_id(&self) -> ScopeId {
        let Some(scope_id) = self.scope_stack.last() else {
            unreachable!("empty scope stack");
        };
        *scope_id
    }

    // This is always the bottom of the stack (ie. the initial scope) by
    // construction, since it's the enclosing scope of the assembly block being
    // processed
    fn current_solidity_scope_id(&self) -> ScopeId {
        self.scope_stack
            .first()
            .copied()
            .expect("empty scope stack")
    }

    fn insert_definition_in_current_scope(&mut self, definition: Definition) {
        self.insert_definition_in_scope(definition, self.current_scope_id());
    }

    // Registers `definition` under the given scope, reporting a diagnostic if
    // its identifier is not a valid Yul declaration. `find_conflicting_yul_definition`
    // determines the kind of conflict (see its docs); here we just map it to the
    // matching diagnostic. Three errors are possible:
    //
    // - the name reuses a reserved Yul built-in (e.g. `let add := 1`),
    // - it redeclares another definition in the same assembly block, or
    // - a Yul variable shadows a declaration visible from outside the block —
    //   a Solidity declaration or a built-in (e.g. `let msg := 1`).
    //
    // Either way the definition is still registered, so references to it can
    // still be resolved (except Yul built-ins which are always resolved to
    // built-ins anyways).
    fn insert_definition_in_scope(&mut self, definition: Definition, scope_id: ScopeId) {
        let symbol = definition.identifier().unparse();

        let conflict_kind: Option<DiagnosticKind> = match conflicts::find_conflicting_yul_definition(
            self.binder,
            self.language_version,
            self.evm_target,
            scope_id,
            symbol,
            &definition,
        ) {
            Some(YulConflict::BuiltInRedeclaration) => Some(
                BuiltInRedeclaration {
                    name: symbol.to_owned(),
                }
                .into(),
            ),
            Some(YulConflict::ReservedIdentifier) => Some(
                YulReservedIdentifier {
                    name: symbol.to_owned(),
                }
                .into(),
            ),
            Some(YulConflict::Redeclaration) => Some(IdentifierRedeclaration.into()),
            Some(YulConflict::ExternalDeclarationShadowing) => {
                Some(ExternalDeclarationShadowing.into())
            }
            None => None,
        };

        if let Some(conflict_kind) = conflict_kind {
            self.push_diagnostic(definition.identifier(), conflict_kind);
        }

        self.binder.insert_definition_in_scope(definition, scope_id);
    }

    /// Emits `kind` located at `node`.
    fn push_diagnostic(
        &mut self,
        node: &(impl NodeIdentity + TextRange),
        kind: impl Into<DiagnosticKind>,
    ) {
        let (file_id, range) = node_location(node, self.file_node_mapper);
        self.diagnostics.push(file_id, range, kind);
    }
}
