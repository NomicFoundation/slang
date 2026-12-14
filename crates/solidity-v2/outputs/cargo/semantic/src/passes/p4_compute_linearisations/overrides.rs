//! The override check. Validates each member of a contract or interface
//! against the inherited members it overrides.

use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::semantic::{
    MissingOverrideSpecifier, OverrideChangesModifierSignature, OverrideChangesStateMutability,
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
    /// override.
    pub(super) fn check_overrides(&mut self) {
        let Some(bases) = direct_bases(self.binder, self.definition_id) else {
            return;
        };
        for overriding in Overridable::members_of(self.binder, self.definition_id) {
            // From 0.9.0 a modifier cannot be overridden at all:
            if overriding.is_modifier() && self.binder.language_version() >= LanguageVersion::V0_9_0
            {
                continue;
            }
            let Some(candidates) = self.overridables_by_name.get(&overriding.name()) else {
                continue;
            };
            let mut overridden: SmallVec<[Overridable<'a>; 2]> = SmallVec::new();
            for base_id in bases {
                // A definition reached through two direct bases is checked once.
                for member in self.find_overridden_members(&overriding, candidates, *base_id) {
                    if !overridden
                        .iter()
                        .any(|known| known.node_id() == member.node_id())
                    {
                        overridden.push(member);
                    }
                }
            }
            for member in &overridden {
                self.check_override(&overriding, member);
            }
        }
    }

    /// Finds the members `overriding` overrides through the direct base `start_base_id`.
    /// It walks up from `start_base_id` and visits bases in the order they are listed.
    /// A path stops at the first type that declares such a member, which hides
    /// the ones further up.
    fn find_overridden_members(
        &self,
        overriding: &Overridable<'a>,
        candidates: &OverridablesWithOwner<'a>,
        start_base_id: NodeId,
    ) -> SmallVec<[Overridable<'a>; 2]> {
        // Before 0.8.12 a member only overrides the first nearest definition
        // in each direct base. Modifiers keep that rule until 0.9.0, where
        // they can no longer be overridden.
        let first_only =
            overriding.is_modifier() || self.binder.language_version() < LanguageVersion::V0_8_12;
        let mut overridden = SmallVec::new();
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
                *owner == base_id && overriding.overrides(self.binder, self.types, candidate)
            });
            if let Some((_, candidate)) = declared {
                overridden.push(*candidate);
                if first_only {
                    break;
                }
            } else {
                // Pushed in reverse so that the first base is visited first.
                let bases = direct_bases(self.binder, base_id).unwrap_or_default();
                pending.extend(bases.iter().rev().copied());
            }
        }
        overridden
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

    fn report(&mut self, member: &Overridable<'_>, kind: impl Into<DiagnosticKind>) {
        let file_id = self
            .file_node_mapper
            .file_id_from_node_id(member.node_id())
            .to_owned();
        self.diagnostics.push(file_id, member.range(), kind);
    }
}

/// The direct bases of a contract or interface, or `None` for any other type.
fn direct_bases(binder: &Binder, definition_id: NodeId) -> Option<&[NodeId]> {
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
