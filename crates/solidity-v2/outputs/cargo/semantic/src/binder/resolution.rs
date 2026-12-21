use std::collections::VecDeque;

use slang_solidity_v2_common::collections::Set;
use slang_solidity_v2_common::nodes::NodeId;
use smallvec::smallvec;

use super::scopes::ContractScope;
use super::{
    Binder, Definition, DefinitionIds, FileScope, Resolution, ResolvedDefinitions, Scope, ScopeId,
};

/// How a name written in source looks up a member of a contract. The form
/// decides both which contracts are searched and which members are seen.
#[derive(Clone, Copy)]
enum ContractMemberLookup {
    /// A bare name inside the contract, or inside a contract derived from it.
    /// Searches the whole linearisation, and sees private members of the
    /// contract itself and internally visible members of its bases.
    Bare,
    /// A qualified name outside an expression, like the type in `C.S x` or
    /// the modifier `C.m` in a function header. Searches the whole
    /// linearisation, and sees every member except a private one of a base.
    Qualified,
    /// A qualified name in an expression, like `C.f.selector`, or the event
    /// of an `emit C.E()` and the error of a `revert C.Err()`. Searches only
    /// the contract itself, and sees a member that is not private and is
    /// usable in an expression: see
    /// `Definition::is_contract_member_usable_in_expression`.
    QualifiedExpression,
}

/// Which contracts of its linearisation a lookup in a contract scope walks,
/// most derived first. Which of the members found it keeps is up to the
/// lookup.
#[derive(Clone, Copy)]
pub(crate) enum ContractsToSearch {
    /// The contract and all its bases: a name inside it, or a member of a
    /// value of its type.
    All,
    /// The contract `node_id` and the bases after it, for `this` in it.
    StartingAt(NodeId),
    /// The bases after the contract `node_id`, for `super` in it.
    After(NodeId),
    /// Only the contract itself, for its name used as a value.
    OnlyItself,
}

impl ContractMemberLookup {
    /// Whether this lookup can see `definition`, declared in the contract
    /// being searched (`in_own_contract`) or in one of its bases.
    fn can_see(self, definition: &Definition, in_own_contract: bool) -> bool {
        match self {
            Self::Bare => {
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
            Self::QualifiedExpression => {
                !definition.is_private() && definition.is_contract_member_usable_in_expression()
            }
        }
    }
}

impl Binder {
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
        lookup: ContractMemberLookup,
    ) -> Resolution {
        let search = match lookup {
            ContractMemberLookup::Bare | ContractMemberLookup::Qualified => ContractsToSearch::All,
            ContractMemberLookup::QualifiedExpression => ContractsToSearch::OnlyItself,
        };
        let Some(contracts) = self.contracts_to_search(contract_scope, search) else {
            return self.resolve_in_own_contract_scope(contract_scope, symbol, lookup);
        };
        let (mut results, most_derived_count) =
            self.collect_contract_members(contracts, symbol, |definition, in_own_contract| {
                lookup.can_see(definition, in_own_contract)
            });

        // A bare name whose most derived candidate is a state variable
        // denotes it, hiding same-named functions inherited from a base.
        // Those stay reachable qualified or externally, which resolve
        // under the other lookups. Only the bases are dropped, so a name
        // redeclared within one contract stays ambiguous.
        if results.len() > most_derived_count
            && matches!(lookup, ContractMemberLookup::Bare)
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

    /// The contracts of the linearisation of `contract_scope` that `search`
    /// walks, most derived first. `None` when only the contract itself is
    /// searched, for `ContractsToSearch::OnlyItself`.
    fn contracts_to_search(
        &self,
        contract_scope: &ContractScope,
        search: ContractsToSearch,
    ) -> Option<&[NodeId]> {
        if matches!(search, ContractsToSearch::OnlyItself) {
            return None;
        }
        let linearisation = self.get_linearised_bases(contract_scope.node_id);
        let position = |node_id: NodeId| linearisation.iter().position(|id| *id == node_id);
        Some(match search {
            ContractsToSearch::All => linearisation,
            ContractsToSearch::StartingAt(node_id) => {
                position(node_id).map_or(&[], |index| &linearisation[index..])
            }
            ContractsToSearch::After(node_id) => {
                position(node_id).map_or(&[], |index| &linearisation[index + 1..])
            }
            ContractsToSearch::OnlyItself => unreachable!("only the contract itself is searched"),
        })
    }

    /// The members named `symbol` of `contracts`, most derived first, that
    /// `keep` accepts. `keep` is told whether a member is declared in the
    /// first contract walked. Also returns how many of them the first contract
    /// that declares `symbol` at all contributed; they are a prefix.
    fn collect_contract_members(
        &self,
        contracts: &[NodeId],
        symbol: &str,
        keep: impl Fn(&Definition, bool) -> bool,
    ) -> (DefinitionIds, usize) {
        let mut results = DefinitionIds::new();
        let mut most_derived_count = 0;
        for (index, node_id) in contracts.iter().enumerate() {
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
                if keep(&self.definitions[definition_id], index == 0) {
                    results.push(*definition_id);
                }
            }
            if most_derived_count == 0 {
                most_derived_count = results.len();
            }
        }
        (results, most_derived_count)
    }

    /// Resolves `symbol` among the members `contract_scope` declares itself,
    /// without its bases, filtered by what `lookup` can see.
    fn resolve_in_own_contract_scope(
        &self,
        contract_scope: &ContractScope,
        symbol: &str,
        lookup: ContractMemberLookup,
    ) -> Resolution {
        let Some(definitions) = contract_scope.definitions.get(symbol) else {
            return Resolution::Unresolved;
        };
        // A qualified lookup sees all of a scope's own members.
        let can_see =
            |definition_id: &NodeId| lookup.can_see(&self.definitions[definition_id], true);
        // NOTE(perf): the double check if we need to filter is cheaper than
        // always copying and collecting the results.
        if matches!(lookup, ContractMemberLookup::Qualified) || definitions.iter().all(can_see) {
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
                    ContractMemberLookup::Bare,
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
                // A Yul function only sees the functions of the blocks around
                // it, not their variables.
                yul_function_scope
                    .definitions
                    .get(symbol)
                    .copied()
                    .map_or_else(
                        || match self.resolve_in_scope(yul_function_scope.parent_scope_id, symbol) {
                            Resolution::Definition(definition_id)
                                if matches!(
                                    self.find_definition_by_id(definition_id),
                                    Some(Definition::YulVariable(_) | Definition::YulParameter(_))
                                ) =>
                            {
                                Resolution::Unresolved
                            }
                            resolution => resolution,
                        },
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
                ContractMemberLookup::Qualified,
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
    /// See `ContractMemberLookup::QualifiedExpression` for what a contract
    /// exposes this way.
    pub(crate) fn resolve_in_scope_as_expression_member(
        &self,
        scope_id: ScopeId,
        symbol: &str,
    ) -> Resolution {
        match self.get_scope_by_id(scope_id) {
            Scope::Contract(contract_scope) => self.resolve_in_own_contract_scope(
                contract_scope,
                symbol,
                ContractMemberLookup::QualifiedExpression,
            ),
            _ => self.resolve_in_scope_as_namespace(scope_id, symbol),
        }
    }

    /// The members named `symbol` that a member access searching the contract
    /// scope `scope_id` as `search` finds and `keep`s. `None` when the scope is
    /// not a contract's.
    pub(crate) fn find_contract_members(
        &self,
        scope_id: ScopeId,
        symbol: &str,
        search: ContractsToSearch,
        keep: impl Fn(&Definition) -> bool,
    ) -> Option<DefinitionIds> {
        let Scope::Contract(contract_scope) = self.get_scope_by_id(scope_id) else {
            return None;
        };
        let Some(contracts) = self.contracts_to_search(contract_scope, search) else {
            let mut definition_ids = DefinitionIds::new();
            if let Some(definitions) = contract_scope.definitions.get(symbol) {
                for definition_id in definitions {
                    if keep(&self.definitions[definition_id]) {
                        definition_ids.push(*definition_id);
                    }
                }
            }
            return Some(definition_ids);
        };
        let (definition_ids, _) =
            self.collect_contract_members(contracts, symbol, |definition, _| keep(definition));
        Some(definition_ids)
    }
}
