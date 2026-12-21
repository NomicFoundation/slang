//! The override check. Validates each member of a contract, interface or
//! library against the inherited members it overrides, and against the
//! contracts its `override` specifier lists.

use std::ops::Range;

use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    DuplicateOverrideListEntry, InvalidOverrideListContracts, MissingOverriddenContracts,
    MissingOverrideSpecifier, ModifierOverridesFunction, ModifierRedefined,
    OverrideChangesModifierSignature, OverrideChangesStateMutability, OverrideOverridesNothing,
    OverrideParameterLocationDiffers, OverrideReturnLocationDiffers, OverrideReturnTypesDiffer,
    OverrideVisibilityDiffers, OverridingNonVirtualMember, OverridingPublicStateVariable,
    PublicStateVariableOverridesNonExternal, StateMutability, UnimplementedOverrideOfImplemented,
};
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;
use smallvec::{SmallVec, smallvec};

use super::HierarchyChecker;
use crate::binder::{Binder, Definition};
use crate::passes::common::Overridable;

/// The same-named overridable members inherited from the bases folded so far,
/// each with the base declaring it. One declaration per name is the common
/// case, and a diamond or an interface with its implementation gives two, so
/// both stay inline.
pub(super) type OverridablesWithOwner<'a> = SmallVec<[(NodeId, Overridable<'a>); 2]>;

impl<'a> HierarchyChecker<'a> {
    /// Records this base's overridable members for the override check.
    pub(super) fn record_overridables(&mut self, base_id: NodeId) {
        for member in Overridable::members_of(self.binder, base_id) {
            self.overridables_by_name
                .entry(member.name())
                .or_default()
                .push((base_id, member));
        }
    }

    /// Checks the members of this type against the inherited members they
    /// override, and against the contracts their `override` specifiers list.
    pub(super) fn check_overrides(&mut self) {
        // A library has no bases, but its members can still have a specifier.
        let bases = direct_bases(self.binder, self.definition_id).unwrap_or_default();
        for overriding in Overridable::members_of(self.binder, self.definition_id) {
            if overriding.is_modifier() {
                self.check_modifier_name(&overriding);
                // From 0.9.0 a modifier cannot be overridden at all.
                if self.binder.language_version() >= LanguageVersion::V0_9_0 {
                    continue;
                }
            }
            let overridden = match self.overridables_by_name.get(&overriding.name()) {
                Some(candidates) => self.find_inherited_definitions(&overriding, candidates, bases),
                None => OverridablesWithOwner::new(),
            };
            for (_, member) in &overridden {
                self.check_override(&overriding, member);
            }
            self.check_override_list(&overriding, &overridden);
        }
    }

    /// Finds the definitions of `member` that a type inherits through its
    /// direct bases `bases`, each with the base declaring it. The type's own
    /// definition of `member` overrides them.
    pub(super) fn find_inherited_definitions(
        &self,
        member: &Overridable<'a>,
        candidates: &OverridablesWithOwner<'a>,
        bases: &[NodeId],
    ) -> OverridablesWithOwner<'a> {
        let mut inherited = OverridablesWithOwner::new();
        for base_id in bases {
            // Only a candidate declared by the base, or by a type the base
            // inherits from, can come through it. A base with none is skipped
            // without a walk. A single direct base has all of them.
            if bases.len() > 1 {
                let linearised_bases = self.binder.get_linearised_bases(*base_id);
                if !candidates
                    .iter()
                    .any(|(owner, _)| linearised_bases.contains(owner))
                {
                    continue;
                }
            }
            // A definition reached through two direct bases is listed once.
            for (owner, definition) in
                self.find_definitions_through_base(member, candidates, *base_id)
            {
                if !inherited
                    .iter()
                    .any(|(_, known)| known.node_id() == definition.node_id())
                {
                    inherited.push((owner, definition));
                }
            }
        }
        inherited
    }

    /// Finds the definitions of `member` that come through the direct base `start_base_id`,
    /// each with the base declaring it.
    /// It walks up from `start_base_id` and visits bases in the order they are listed.
    /// A path stops at the first type that declares one, which hides the ones
    /// further up.
    fn find_definitions_through_base(
        &self,
        member: &Overridable<'a>,
        candidates: &OverridablesWithOwner<'a>,
        start_base_id: NodeId,
    ) -> OverridablesWithOwner<'a> {
        // Before 0.8.12 only the first nearest definition comes through each
        // direct base. For modifiers this is the rule in every version.
        let first_only =
            member.is_modifier() || self.binder.language_version() < LanguageVersion::V0_8_12;
        let mut definitions = SmallVec::new();
        // A depth first walk. The next base to visit is the last one in `pending`.
        let mut pending: SmallVec<[NodeId; 8]> = smallvec![start_base_id];
        let mut visited: SmallVec<[NodeId; 8]> = SmallVec::new();
        while let Some(base_id) = pending.pop() {
            // A base reached a second time has given its definitions already.
            if visited.contains(&base_id) {
                continue;
            }
            visited.push(base_id);
            // The inherited definition a base declares that the member overrides.
            let declared = candidates.iter().find(|(owner, candidate)| {
                *owner == base_id && member.overrides(self.binder, self.types, candidate)
            });
            if let Some(declared) = declared {
                definitions.push(*declared);
                if first_only {
                    break;
                }
            } else {
                // Pushed in reverse so that the first base is visited first.
                let bases = direct_bases(self.binder, base_id).unwrap_or_default();
                pending.extend(bases.iter().rev().copied());
            }
        }
        definitions
    }

    /// Checks that `modifier` does not take the name of an inherited member it
    /// cannot override.
    fn check_modifier_name(&mut self, modifier: &Overridable<'a>) {
        let Some(candidates) = self.overridables_by_name.get(&modifier.name()) else {
            return;
        };
        let overrides_function = candidates.iter().any(|(_, member)| !member.is_modifier());
        let redefines_modifier = self.binder.language_version() >= LanguageVersion::V0_9_0
            && candidates.iter().any(|(_, member)| member.is_modifier());
        // A modifier cannot override a function or a public state variable.
        if overrides_function {
            self.report(modifier, ModifierOverridesFunction);
        }
        // From 0.9.0 a modifier cannot override another modifier either.
        if redefines_modifier {
            self.report(
                modifier,
                ModifierRedefined {
                    name: member_name(modifier).to_owned(),
                },
            );
        }
    }

    /// Reports the rules `overriding` breaks by overriding `overridden`.
    #[allow(clippy::too_many_lines)]
    fn check_override(&mut self, overriding: &Overridable<'a>, overridden: &Overridable<'a>) {
        if let (
            Overridable::Modifier(overriding_modifier),
            Overridable::Modifier(overridden_modifier),
        ) = (overriding, overridden)
            && let (Some(overriding_types), Some(overridden_types)) = (
                Overridable::modifier_parameter_types(self.binder, overriding_modifier),
                Overridable::modifier_parameter_types(self.binder, overridden_modifier),
            )
            && overriding_types != overridden_types
        {
            self.report(overriding, OverrideChangesModifierSignature);
        }

        // From 0.8.8 the specifier is optional when overriding an interface
        // function.
        if !overriding.has_override_specifier()
            && (self.binder.language_version() < LanguageVersion::V0_8_8
                || !overridden.is_interface_function())
        {
            self.report(
                overriding,
                MissingOverrideSpecifier {
                    kind: overriding.kind(),
                },
            );
        }

        match overridden {
            Overridable::StateVariable(_) => {
                self.report(overridden, OverridingPublicStateVariable);
            }
            Overridable::Function { .. } | Overridable::Modifier(_) => {
                if !overridden.is_virtual() {
                    self.report(
                        overridden,
                        OverridingNonVirtualMember {
                            kind: overridden.kind(),
                        },
                    );
                }
            }
        }

        if let Overridable::StateVariable(_) = overriding {
            if overridden.visibility() != ir::FunctionVisibility::External {
                self.report(overriding, PublicStateVariableOverridesNonExternal);
            }
        } else if overriding.is_function()
            && overriding.visibility() != overridden.visibility()
            // Widening an external function to public is the one allowed change.
            && !(overridden.visibility() == ir::FunctionVisibility::External
                && overriding.visibility() == ir::FunctionVisibility::Public)
        {
            self.report(overriding, OverrideVisibilityDiffers);
        }

        // Before 0.8.5 this only applies when the overridden member is a function.
        if !overriding.is_implemented()
            && overridden.is_implemented()
            && (overridden.is_function()
                || self.binder.language_version() >= LanguageVersion::V0_8_5)
        {
            self.report(
                overriding,
                UnimplementedOverrideOfImplemented {
                    kind: overriding.kind(),
                },
            );
        }

        // The remaining rules compare two functions, or a getter with a
        // function.
        if !overridden.is_function() {
            return;
        }

        // A fallback has no fixed signature, so its parameters and return
        // values are not compared.
        if overriding.function_kind() != ir::FunctionKind::Fallback
            && let (Some(overriding_type), Some(overridden_type)) = (
                overriding.function_type(self.binder, self.types),
                overridden.function_type(self.binder, self.types),
            )
        {
            let return_types_differ = !self.types.type_overrides_in_external_function(
                overriding_type.return_type,
                overridden_type.return_type,
            );
            if return_types_differ {
                self.report(
                    overriding,
                    OverrideReturnTypesDiffer {
                        kind: overriding.kind(),
                    },
                );
            }

            // Two functions match even if a parameter or return value is
            // calldata in one and memory in the other. From 0.8.14 that is only
            // allowed when the overridden function is external.
            if self.binder.language_version() >= LanguageVersion::V0_8_14
                && overriding.is_function()
                && !return_types_differ
                && overridden.visibility() != ir::FunctionVisibility::External
            {
                if overriding_type.parameter_types != overridden_type.parameter_types {
                    self.report(overriding, OverrideParameterLocationDiffers);
                }
                if overriding_type.return_type != overridden_type.return_type {
                    self.report(overriding, OverrideReturnLocationDiffers);
                }
            }
        }

        let overriding_mutability = overriding.mutability();
        let overridden_mutability = overridden.mutability();
        if overriding_mutability != overridden_mutability
            && (mutability_rank(overriding_mutability) > mutability_rank(overridden_mutability)
                || overridden_mutability == ir::FunctionMutability::Payable)
        {
            self.report(
                overriding,
                OverrideChangesStateMutability {
                    kind: overriding.kind(),
                    from: state_mutability(overridden_mutability),
                    to: state_mutability(overriding_mutability),
                },
            );
        }
    }

    /// Checks the contracts the `override` specifier of `overriding` lists
    /// against the bases declaring the members it overrides.
    fn check_override_list(
        &mut self,
        overriding: &Overridable<'a>,
        overridden: &OverridablesWithOwner<'a>,
    ) {
        let specifier = overriding.override_specifier();
        // Without a list, a member that overrides at most one member has
        // nothing to check.
        if specifier.is_none() && overridden.len() <= 1 {
            return;
        }
        let mut listed: SmallVec<[NodeId; 2]> = SmallVec::new();
        for path in specifier.into_iter().flat_map(|paths| paths.iter()) {
            // An entry that names no contract or interface is reported where
            // it is resolved.
            let Some(contract_id) = self.listed_contract(path) else {
                continue;
            };
            if listed.contains(&contract_id) {
                let range = path[0].range.start..path[path.len() - 1].range.end;
                self.report_at(
                    overriding,
                    range,
                    DuplicateOverrideListEntry {
                        contract: path
                            .iter()
                            .map(|identifier| identifier.unparse())
                            .collect::<Vec<_>>()
                            .join("."),
                        member: member_name(overriding).to_owned(),
                    },
                );
            } else {
                listed.push(contract_id);
            }
        }

        if specifier.is_some() && overridden.is_empty() {
            self.report(
                overriding,
                OverrideOverridesNothing {
                    kind: overriding.kind(),
                },
            );
        }

        // Members of a single base can be overridden without listing it. Each
        // base declares at most one overridden member.
        if overridden.len() > 1 {
            let missing = self.contract_names(
                overridden
                    .iter()
                    .map(|(owner, _)| *owner)
                    .filter(|owner| !listed.contains(owner)),
            );
            if !missing.is_empty() {
                self.report(
                    overriding,
                    MissingOverriddenContracts {
                        kind: overriding.kind(),
                        contracts: missing,
                    },
                );
            }
        }

        let invalid = self.contract_names(
            listed
                .iter()
                .copied()
                .filter(|contract_id| !overridden.iter().any(|(owner, _)| owner == contract_id)),
        );
        if !invalid.is_empty() {
            self.report(
                overriding,
                InvalidOverrideListContracts { contracts: invalid },
            );
        }
    }

    /// The contract or interface an override list entry names. `None` for an
    /// entry that names anything else. `p3` rejects such an entry and leaves
    /// it unresolved.
    fn listed_contract(&self, path: &ir::IdentifierPath) -> Option<NodeId> {
        let reference = self
            .binder
            .find_reference_by_identifier_node_id(path.last()?.id())?;
        self.binder
            .follow_symbol_aliases(reference.resolution.clone())
            .as_definition_id()
    }

    /// The names of the contracts `contract_ids`, sorted.
    fn contract_names(&self, contract_ids: impl Iterator<Item = NodeId>) -> Vec<String> {
        let mut names: Vec<String> = contract_ids
            .map(|contract_id| {
                self.binder
                    .find_definition_by_id(contract_id)
                    .expect("a contract is a registered definition")
                    .identifier()
                    .unparse()
                    .to_owned()
            })
            .collect();
        names.sort_unstable();
        names
    }

    fn report(&mut self, member: &Overridable<'_>, kind: impl Into<DiagnosticKind>) {
        self.report_at(member, member.range(), kind);
    }

    fn report_at(
        &mut self,
        member: &Overridable<'_>,
        range: Range<usize>,
        kind: impl Into<DiagnosticKind>,
    ) {
        let file_id = self
            .file_node_mapper
            .file_id_from_node_id(member.node_id())
            .to_owned();
        self.diagnostics.push(file_id, range, kind);
    }
}

/// The name of `member`, or the keyword of a fallback or receive.
pub(super) fn member_name<'a>(member: &Overridable<'a>) -> &'a str {
    if let Some(name) = member.name() {
        return name;
    }
    match member.function_kind() {
        ir::FunctionKind::Fallback => "fallback",
        ir::FunctionKind::Receive => "receive",
        ir::FunctionKind::Regular | ir::FunctionKind::Constructor => {
            unreachable!("only a fallback or receive has no name")
        }
    }
}

/// The direct bases of a contract or interface, or `None` for any other type.
pub(super) fn direct_bases(binder: &Binder, definition_id: NodeId) -> Option<&[NodeId]> {
    match binder.find_definition_by_id(definition_id) {
        Some(Definition::Contract(contract)) => contract.bases.as_deref(),
        Some(Definition::Interface(interface)) => interface.bases.as_deref(),
        _ => None,
    }
}

/// Orders mutabilities from strictest to loosest.
fn mutability_rank(mutability: ir::FunctionMutability) -> u8 {
    match mutability {
        ir::FunctionMutability::Pure => 0,
        ir::FunctionMutability::View => 1,
        ir::FunctionMutability::NonPayable => 2,
        ir::FunctionMutability::Payable => 3,
    }
}

fn state_mutability(mutability: ir::FunctionMutability) -> StateMutability {
    match mutability {
        ir::FunctionMutability::Pure => StateMutability::Pure,
        ir::FunctionMutability::View => StateMutability::View,
        ir::FunctionMutability::NonPayable => StateMutability::NonPayable,
        ir::FunctionMutability::Payable => StateMutability::Payable,
    }
}
