use slang_solidity_v2_common::built_ins::BuiltIn;
use slang_solidity_v2_semantic::binder;

use super::super::nodes::IdentifierStruct;
use crate::ast::references::references_binding_to_definition;
use crate::ast::{Definition, Reference};

impl<'a> IdentifierStruct<'a> {
    pub fn name(&self) -> &'a str {
        self.ir_node().unparse()
    }

    pub fn is_reference(&self) -> bool {
        self.semantic()
            .binder()
            .find_reference_by_identifier_node_id(self.ir_node().id())
            .is_some()
    }

    /// Returns `true` if the identifier is a reference whose position rejects
    /// what it names, which is reported. A reference rejected for naming a
    /// single declaration still resolves to it, so tooling can navigate it.
    pub fn is_rejected_reference(&self) -> bool {
        self.semantic()
            .binder()
            .is_rejected_reference(self.ir_node().id())
    }

    /// Attempts to resolve the identifier to a definition, following symbol
    /// aliases (import deconstructions). Returns `None` if the identifier is
    /// not acting as a reference, or the reference cannot be resolved. A
    /// reference whose position rejects what it names, which is reported,
    /// still resolves to it.
    pub fn resolve_to_definition(&self) -> Option<Definition<'a>> {
        let definition = self
            .semantic()
            .resolve_reference_identifier_to_definition(self.ir_node().id())?;
        Some(Definition::create(definition, self.semantic()))
    }

    /// Attempts to resolve the identifier to an immediate definition, without
    /// following symbol aliases, possibly returning import deconstruction
    /// symbols. If the identifier refers to a direct definition, this is
    /// equivalent to `resolve_to_definition()`. Returns `None` if the
    /// identifier is not acting as a reference, or the reference cannot be
    /// resolved. A reference whose position rejects what it names, which is
    /// reported, still resolves to it.
    pub fn resolve_to_immediate_definition(&self) -> Option<Definition<'a>> {
        let definition_id = self
            .semantic()
            .resolve_reference_identifier_to_immediate_definition_id(self.ir_node().id())?;
        Definition::try_create(definition_id, self.semantic())
    }

    /// If this identifier resolves to a built-in (e.g. `msg`, `block`,
    /// `tx`), returns the corresponding [`BuiltIn`] variant.
    pub fn resolve_to_built_in(&self) -> Option<BuiltIn> {
        let reference = self
            .semantic()
            .binder()
            .find_reference_by_identifier_node_id(self.ir_node().id())?;
        match &reference.resolution {
            binder::Resolution::BuiltIn(built_in) => Some(built_in.to_public()),
            _ => None,
        }
    }

    /// Returns `true` if the identifier itself is a definition (eg. an enum member)
    pub fn is_definition(&self) -> bool {
        self.as_definition().is_some()
    }

    /// Returns the `Definition` for this identifier, if the identifier is a
    /// definitions by itself (eg. an enum member), or `None` otherwise.
    pub fn as_definition(&self) -> Option<Definition<'a>> {
        Definition::try_create(self.ir_node().id(), self.semantic())
    }

    /// Returns the enclosing definition for an identifier that is itself a
    /// definition (eg. an enum member), or `None` if it is not a definition or
    /// doesn't have an immediately enclosing definition.
    pub fn enclosing_definition(&self) -> Option<Definition<'a>> {
        let enclosing = self
            .semantic()
            .binder()
            .enclosing_definition_node_id(self.ir_node().id())?;
        Definition::try_create(enclosing, self.semantic())
    }

    /// Returns `true` if the identifier is a definition itself, or is the name
    /// identifier of a definition
    pub fn is_name_of_definition(&self) -> bool {
        self.semantic()
            .binder()
            .find_definition_by_identifier_node_id(self.ir_node().id())
            .is_some()
    }

    /// Returns the `Definition` this identifier names, if any. If the
    /// identifier is a reference only, returns `None`.
    pub fn named_definition(&self) -> Option<Definition<'a>> {
        self.semantic()
            .binder()
            .find_definition_by_identifier_node_id(self.ir_node().id())
            .map(|definition| Definition::create(definition, self.semantic()))
    }

    // only makes sense if `is_definition()` is true
    pub fn references(&self) -> Vec<Reference<'a>> {
        references_binding_to_definition(self.ir_node().id(), self.semantic())
    }
}
