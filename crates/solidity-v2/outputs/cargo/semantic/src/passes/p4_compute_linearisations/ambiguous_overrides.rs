//! The ambiguous override check.
//!
//! A type can inherit two or more definitions of the same member. Then it must
//! override the member, because it is not clear which definition to use.
//!
//! There is one exception. A definition without an implementation is ignored
//! when it is part of every path. A path starts at the type and goes to a
//! definition that the type inherits. From there it goes to a definition that
//! this one overrides, and so on. It ends at a definition that overrides
//! nothing.
//!
//! ```text
//! interface I { function f() external; }
//! contract A is I { function f() external override {} }
//! contract C is I, A {}
//! ```
//!
//! `C` inherits `I.f` and `A.f`. One path goes from `C` to `I.f`. The other
//! goes from `C` to `A.f` and then to `I.f`. `I.f` is part of both paths and
//! has no implementation, so it is ignored. Only `A.f` is left, so `C` does
//! not have to override `f`.
//!
//! To find such definitions, the check builds a graph of the paths and looks
//! for its cut vertices. A cut vertex is a node that connects other parts of
//! the graph. Without it, these parts are no longer connected.

use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    AmbiguousInheritedMember, AmbiguousInheritedModifier, OverridableKind,
};
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use smallvec::{SmallVec, smallvec};

use super::HierarchyChecker;
use super::overrides::{OverridablesWithOwner, direct_bases, member_name};
use crate::binder::{Definition, Scope};
use crate::passes::common::{Overridable, node_location};

/// Pairs of nodes in an `OverrideGraph`.
type Pairs = SmallVec<[(usize, usize); 8]>;

/// The graph of all definitions of one member. It shows which definition
/// overrides which.
///
/// Each node is a number. The first nodes are the `definitions`, numbered by
/// their index. The next node is the end, where every path stops. The last
/// node is the type that inherits the definitions.
///
/// Before 0.8.8 a definition without an `override` specifier links to the end,
/// even when it overrides something. This is why `overrides` and `links` are
/// two separate lists.
struct OverrideGraph<'a> {
    /// The inherited definitions, followed by all the definitions that they
    /// override.
    definitions: OverridablesWithOwner<'a>,
    /// Each pair is a definition and another definition that it overrides.
    overrides: Pairs,
    /// Each pair is two connected nodes. A link can be used in both directions.
    links: Pairs,
    /// The node of the type that inherits the definitions.
    inheriting_type: usize,
    /// The number of nodes that are visited so far.
    visited_count: usize,
    /// The position of each node in the order of the visits. It is `None` for
    /// a node that is not visited yet.
    visit_order: SmallVec<[Option<usize>; 8]>,
    /// Whether each node is a cut vertex.
    is_cut_vertex: SmallVec<[bool; 8]>,
}

impl<'a> HierarchyChecker<'a> {
    /// Checks that this type overrides each member that it inherits two or more
    /// definitions of.
    pub(super) fn check_ambiguous_overrides(&mut self) {
        let bases = direct_bases(self.binder, self.definition_id).unwrap_or_default();
        for candidates in self.overridables_by_name.values() {
            // A member can only be ambiguous when the bases define it at
            // least twice.
            if candidates.len() < 2 {
                continue;
            }
            for (index, (_, member)) in candidates.iter().enumerate() {
                // Members with the same name can have different signatures.
                // Each signature is checked only once.
                if candidates[..index]
                    .iter()
                    .any(|(_, earlier)| earlier.overrides(self.binder, self.types, member))
                {
                    continue;
                }
                // The type's own definition overrides all the inherited ones,
                // so nothing is ambiguous.
                if self.has_own_definition_of(member) {
                    continue;
                }
                let inherited = self.find_inherited_definitions(member, candidates, bases);
                if inherited.len() < 2 {
                    continue;
                }
                let kind: DiagnosticKind = if member.is_modifier()
                    && self.binder.language_version() >= LanguageVersion::V0_9_0
                {
                    // From 0.9.0 modifiers cannot be overridden, so it is
                    // always an error to inherit two of them.
                    AmbiguousInheritedModifier {
                        name: member_name(member).to_owned(),
                    }
                    .into()
                } else if self.is_ambiguous(candidates, &inherited) {
                    AmbiguousInheritedMember {
                        kind: if member.is_modifier() {
                            OverridableKind::Modifier
                        } else {
                            OverridableKind::Function
                        },
                        name: member_name(member).to_owned(),
                    }
                    .into()
                } else {
                    continue;
                };
                let (file_id, range) = match self.binder.find_definition_by_id(self.definition_id) {
                    Some(Definition::Contract(contract)) => {
                        node_location(&contract.ir_node, self.file_node_mapper)
                    }
                    Some(Definition::Interface(interface)) => {
                        node_location(&interface.ir_node, self.file_node_mapper)
                    }
                    _ => unreachable!("only a contract or interface inherits members"),
                };
                self.diagnostics.push(file_id, range, kind);
            }
        }
    }

    /// Whether this type has its own definition of `member`.
    fn has_own_definition_of(&self, member: &Overridable<'a>) -> bool {
        let in_interface = self.contract.is_none();
        let Some(name) = member.name() else {
            // A fallback or receive has no name, so it is not in the scope.
            return Overridable::members_of(self.binder, self.definition_id)
                .any(|own| own.overrides(self.binder, self.types, member));
        };
        let scope_id = self
            .binder
            .scope_id_for_node_id(self.definition_id)
            .expect("a contract or interface has a scope");
        let Scope::Contract(scope) = self.binder.get_scope_by_id(scope_id) else {
            unreachable!("the scope of a contract or interface is a contract scope");
        };
        scope.definitions.get(name).is_some_and(|definition_ids| {
            definition_ids.iter().any(|definition_id| {
                Overridable::of_definition(self.binder, *definition_id, in_interface)
                    .is_some_and(|own| own.overrides(self.binder, self.types, member))
            })
        })
    }

    /// Whether two or more of the `inherited` definitions need an override.
    fn is_ambiguous(
        &self,
        candidates: &OverridablesWithOwner<'a>,
        inherited: &OverridablesWithOwner<'a>,
    ) -> bool {
        let mut graph = self.override_graph(candidates, inherited);
        graph.mark_cut_vertices();
        // The first definitions in the graph are the inherited ones.
        let needs_override = &graph.needs_override()[..inherited.len()];
        needs_override.iter().filter(|needs| **needs).count() > 1
    }

    /// Builds the graph for the `inherited` definitions and for all the
    /// definitions that they override.
    fn override_graph(
        &self,
        candidates: &OverridablesWithOwner<'a>,
        inherited: &OverridablesWithOwner<'a>,
    ) -> OverrideGraph<'a> {
        // Find all the definitions. The list starts with the inherited ones.
        // For each definition, the ones that it overrides are added to the end
        // of the list, so the loop reaches them later. `overrides` stores which
        // definition overrides which.
        let mut definitions = inherited.clone();
        let mut overrides = Pairs::new();
        let mut index = 0;
        while let Some((owner, member)) = definitions.get(index).copied() {
            for (overridden_owner, overridden) in
                self.find_overridden_definitions(owner, &member, candidates)
            {
                // Add the definition only if it is not in the list yet.
                let known = definitions
                    .iter()
                    .position(|(_, known)| known.node_id() == overridden.node_id());
                let overridden_index = known.unwrap_or_else(|| {
                    definitions.push((overridden_owner, overridden));
                    definitions.len() - 1
                });
                overrides.push((index, overridden_index));
            }
            index += 1;
        }

        // The end and the inheriting type are the last two nodes.
        let end = definitions.len();
        let inheriting_type = end + 1;

        // Connect the nodes. The inheriting type links to each definition that
        // it inherits. A definition links to the ones that it overrides. If it
        // overrides nothing, it links to the end. `pending` contains the
        // definitions that do not have their links yet.
        let mut pending: SmallVec<[usize; 8]> = (0..inherited.len()).collect();
        let mut links: Pairs = pending
            .iter()
            .map(|node| (inheriting_type, *node))
            .collect();
        while let Some(node) = pending.pop() {
            let (_, definition) = &definitions[node];
            // Before 0.8.8 a definition without an `override` specifier links
            // to the end, even when it overrides something.
            let links_to_overridden = if self.binder.language_version() < LanguageVersion::V0_8_8 {
                definition.has_override_specifier()
            } else {
                overridden_definitions(&overrides, node).next().is_some()
            };
            if !links_to_overridden {
                links.push((node, end));
                continue;
            }
            for overridden_index in overridden_definitions(&overrides, node) {
                // Add a definition only when it is linked to for the first time.
                if !links.iter().any(|(_, linked)| *linked == overridden_index) {
                    pending.push(overridden_index);
                }
                links.push((node, overridden_index));
            }
        }

        OverrideGraph {
            definitions,
            overrides,
            links,
            inheriting_type,
            visited_count: 0,
            visit_order: smallvec![None; inheriting_type + 1],
            is_cut_vertex: smallvec![false; inheriting_type + 1],
        }
    }

    /// Finds the definitions that `member` overrides. `owner` is the type that
    /// declares `member`. The result has no public state variables, because
    /// they cannot be overridden.
    fn find_overridden_definitions(
        &self,
        owner: NodeId,
        member: &Overridable<'a>,
        candidates: &OverridablesWithOwner<'a>,
    ) -> OverridablesWithOwner<'a> {
        let bases = direct_bases(self.binder, owner).unwrap_or_default();
        let mut overridden = self.find_inherited_definitions(member, candidates, bases);
        overridden.retain(|(_, definition)| !matches!(definition, Overridable::StateVariable(_)));
        overridden
    }
}

/// The definitions that `definition` overrides.
fn overridden_definitions(overrides: &Pairs, definition: usize) -> impl Iterator<Item = usize> {
    overrides
        .iter()
        .filter(move |(overriding, _)| *overriding == definition)
        .map(|(_, overridden)| *overridden)
}

/// A node that is visited, but not finished yet.
struct Visit {
    node: usize,
    /// The position of the node in the order of the visits.
    order: usize,
    /// The index of the next link to check.
    next_link: usize,
    /// The lowest visit order among the nodes that this node links to. It also
    /// includes the links of the nodes that are visited after this one and
    /// before the search goes back.
    earliest_reached: usize,
}

impl OverrideGraph<'_> {
    /// Visits all the nodes, starting at the inheriting type, and marks the cut
    /// vertices.
    ///
    /// When a node has no new neighbours, the search goes back to the previous
    /// node. Then it checks if the part that it just left has a link to a node
    /// that was visited before the previous one. If there is no such link, this
    /// part is connected only through the previous node. This means that the
    /// previous node is a cut vertex.
    ///
    /// The inheriting type is marked too, but this mark is not used.
    fn mark_cut_vertices(&mut self) {
        // The nodes to go back to. This is a list and not a recursive call,
        // because a very large graph could overflow the stack.
        let mut path: SmallVec<[Visit; 8]> = SmallVec::new();
        let mut current = self.visit(self.inheriting_type);
        loop {
            if let Some(neighbour) = self.find_unvisited_neighbour(&mut current) {
                // Visit the new node, and go back to `current` later.
                path.push(current);
                current = self.visit(neighbour);
            } else if let Some(mut previous) = path.pop() {
                // No link to a node before `previous`, so `previous` is a cut
                // vertex.
                if current.earliest_reached >= previous.order {
                    self.is_cut_vertex[previous.node] = true;
                }
                previous.earliest_reached = previous.earliest_reached.min(current.earliest_reached);
                current = previous;
            } else {
                break;
            }
        }
    }

    /// Checks the links of the node, and returns the first neighbour that is
    /// not visited yet. For a neighbour that is already visited, it only
    /// updates `earliest_reached`.
    fn find_unvisited_neighbour(&self, visit: &mut Visit) -> Option<usize> {
        while let Some(link) = self.links.get(visit.next_link) {
            visit.next_link += 1;
            let neighbour = match *link {
                (a, b) if a == visit.node => b,
                (a, b) if b == visit.node => a,
                _ => continue,
            };
            let Some(order) = self.visit_order[neighbour] else {
                return Some(neighbour);
            };
            visit.earliest_reached = visit.earliest_reached.min(order);
        }
        None
    }

    /// Visits `node` and gives it the next number in the order of the visits.
    fn visit(&mut self, node: usize) -> Visit {
        let order = self.visited_count;
        self.visited_count += 1;
        self.visit_order[node] = Some(order);
        Visit {
            node,
            order,
            next_link: 0,
            earliest_reached: order,
        }
    }

    /// Whether each definition needs an override.
    ///
    /// A cut vertex does not need one when it has no implementation. The
    /// definitions that a cut vertex overrides never need one.
    fn needs_override(&self) -> SmallVec<[bool; 8]> {
        let mut needs_override: SmallVec<[bool; 8]> = smallvec![true; self.definitions.len()];
        let mut pending: SmallVec<[usize; 8]> = SmallVec::new();
        for (index, (_, member)) in self.definitions.iter().enumerate() {
            if self.is_cut_vertex[index] {
                needs_override[index] = member.is_implemented();
                pending.extend(overridden_definitions(&self.overrides, index));
            }
        }
        while let Some(index) = pending.pop() {
            if needs_override[index] {
                needs_override[index] = false;
                pending.extend(overridden_definitions(&self.overrides, index));
            }
        }
        needs_override
    }
}
