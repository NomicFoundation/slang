use num_traits::Signed;
use ruint::aliases::U256;
use slang_solidity_v2_common::diagnostics::kinds::DiagnosticKind;
use slang_solidity_v2_common::diagnostics::kinds::type_system::{
    ArrayLengthFractional, ArrayLengthNegative, ArrayLengthNotConstant, ArrayLengthTooLarge,
    ArrayLengthZero, StorageLayoutBaseNonInteger, StorageLayoutBaseNotConstant,
    StorageLayoutBaseOutOfRange,
};
use slang_solidity_v2_common::versions::LanguageVersion;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::{NodeIdentity, TextRange};

use super::Pass;
use crate::binder::{Definition, Scope, ScopeId};
use crate::passes::common::constant_evaluator::{
    ConstantResolver, EvaluationError, evaluate_compile_time_constant,
};
use crate::passes::common::{
    IdentifierPathContext, IdentifierPathResolution, node_location, resolve_identifier_path,
};
use crate::types::{
    ArrayType, DataLocation, FixedSizeArrayType, FunctionType, MappingType, TupleType, Type, TypeId,
};

impl Pass<'_> {
    /// Resolves an `IdentifierPath` written in `context`, starting at the
    /// current lexical scope.
    pub(super) fn resolve_identifier_path(
        &mut self,
        identifier_path: &ir::IdentifierPath,
        context: IdentifierPathContext,
    ) -> IdentifierPathResolution {
        let scope_id = self.type_name_scope_id();
        resolve_identifier_path(self.binder, identifier_path, scope_id, context)
    }

    /// The scope type names resolve in. Same as the current lexical scope,
    /// except in an event or error signature from 0.8.5, whose parameters are
    /// visible to array lengths but not to type names (eg. `error E(S S)` is
    /// valid).
    fn type_name_scope_id(&self) -> ScopeId {
        let scope_id = self.current_scope_id();
        if self.binder.language_version() >= LanguageVersion::V0_8_5
            && let Scope::Signature(signature_scope) = self.binder.get_scope_by_id(scope_id)
            && matches!(
                self.binder.find_definition_by_id(signature_scope.node_id),
                Some(Definition::Event(_) | Definition::Error(_))
            )
        {
            signature_scope.parent_scope_id
        } else {
            scope_id
        }
    }

    /// Resolves an `IdentifierPath` written in `context`, and reports its
    /// first identifier that does not name a declaration the path can use.
    pub(super) fn resolve_and_check_identifier_path(
        &mut self,
        identifier_path: &ir::IdentifierPath,
        context: IdentifierPathContext,
    ) {
        let path_resolution = self.resolve_identifier_path(identifier_path, context);
        if let Some((identifier, kind)) = path_resolution.diagnostic(identifier_path) {
            self.push_diagnostic(identifier, kind);
        }
    }

    pub(super) fn resolve_parameter_types(
        &mut self,
        parameters: &ir::Parameters,
    ) -> Option<Vec<TypeId>> {
        let mut parameter_types = Vec::new();
        for parameter in parameters.iter() {
            let parameter_type_id = self.binder.node_typing(parameter.id()).as_type_id()?;
            parameter_types.push(parameter_type_id);
        }
        Some(parameter_types)
    }

    /// Resolves a fixed-size array length expression, and emits diagnostics
    /// if errors are found. On error, returns `U256::ZERO` so type
    /// construction can proceed.
    fn resolve_array_length(&mut self, size_expression: &ir::Expression) -> U256 {
        let (file_id, range) = node_location(size_expression, self.file_node_mapper);
        let value = match evaluate_compile_time_constant(
            size_expression,
            self.current_scope_id(),
            self.types,
            &ConstantResolver {
                binder: self.binder,
                use_site: Some((&file_id, range.start)),
            },
        ) {
            Ok(value) => value,
            Err(EvaluationError::Diagnostic { kind, expression }) => {
                // Report at the failing operation, falling back to the length
                // expression when the evaluator didn't attach one.
                self.push_diagnostic(expression.as_ref().unwrap_or(size_expression), kind);
                return U256::ZERO;
            }
            // Already reported by reference resolution.
            Err(EvaluationError::ReportedElsewhere) => return U256::ZERO,
            Err(EvaluationError::CouldNotEvaluate) => {
                self.push_diagnostic(size_expression, ArrayLengthNotConstant);
                return U256::ZERO;
            }
        };

        // Classify the value: zero, then fractional, then negative and then too large.
        if value.is_zero() {
            self.push_diagnostic(size_expression, ArrayLengthZero);
            return U256::ZERO;
        }
        let Some(integer) = value.as_integer() else {
            self.push_diagnostic(size_expression, ArrayLengthFractional);
            return U256::ZERO;
        };
        if integer.is_negative() {
            self.push_diagnostic(size_expression, ArrayLengthNegative);
            return U256::ZERO;
        }
        let Ok(size) = U256::try_from(integer) else {
            self.push_diagnostic(size_expression, ArrayLengthTooLarge);
            return U256::ZERO;
        };
        size
    }

    /// Resolves and validates a contract's `layout at <expr>` storage base
    /// slot via the constant evaluator, emitting diagnostics on failure.
    pub(super) fn resolve_storage_base_slot(
        &mut self,
        base_slot_expression: &ir::Expression,
    ) -> Option<U256> {
        // An address literal has type `address`, which is not an integer type.
        if is_address_literal_expression(base_slot_expression) {
            self.push_diagnostic(base_slot_expression, StorageLayoutBaseNonInteger);
            return None;
        }

        let value = match evaluate_compile_time_constant(
            base_slot_expression,
            self.current_scope_id(),
            self.types,
            &ConstantResolver {
                binder: self.binder,
                // Base slots may reference constants declared anywhere.
                use_site: None,
            },
        ) {
            Ok(value) => value,
            Err(EvaluationError::Diagnostic { kind, expression }) => {
                // Report at the failing operation, falling back to the base
                // slot expression when the evaluator didn't attach one.
                self.push_diagnostic(expression.as_ref().unwrap_or(base_slot_expression), kind);
                return None;
            }
            Err(EvaluationError::CouldNotEvaluate) => {
                self.push_diagnostic(base_slot_expression, StorageLayoutBaseNotConstant);
                return None;
            }
            // Already reported by reference resolution.
            Err(EvaluationError::ReportedElsewhere) => {
                return None;
            }
        };

        // Classify the value: non-integer, then out of range (negative or too large).
        let Some(integer) = value.into_integer() else {
            self.push_diagnostic(base_slot_expression, StorageLayoutBaseNonInteger);
            return None;
        };
        let Ok(base_slot) = U256::try_from(&integer) else {
            self.push_diagnostic(
                base_slot_expression,
                StorageLayoutBaseOutOfRange {
                    value: integer.to_string(),
                },
            );
            return None;
        };

        Some(base_slot)
    }

    /// Emits `kind` located at `node`.
    pub(super) fn push_diagnostic(
        &mut self,
        node: &(impl NodeIdentity + TextRange),
        kind: impl Into<DiagnosticKind>,
    ) {
        let (file_id, range) = node_location(node, self.file_node_mapper);
        self.diagnostics.push(file_id, range, kind);
    }

    pub(super) fn resolve_type_name(
        &mut self,
        type_name: &ir::TypeName,
        data_location: Option<DataLocation>,
    ) -> Option<TypeId> {
        match type_name {
            ir::TypeName::ArrayTypeName(array_type_name) => {
                data_location.and_then(|data_location| {
                    self.resolve_type_name(&array_type_name.operand, Some(data_location))
                        .map(|element_type| {
                            if let Some(size_expression) = &array_type_name.index {
                                let size = self.resolve_array_length(size_expression);
                                self.types
                                    .register_type(Type::FixedSizeArray(FixedSizeArrayType {
                                        element_type,
                                        size,
                                        location: data_location,
                                    }))
                            } else {
                                self.types.register_type(Type::Array(ArrayType {
                                    element_type,
                                    location: data_location,
                                }))
                            }
                        })
                })
            }
            ir::TypeName::FunctionType(function_type) => {
                // NOTE: Keep in sync with `type_of_function_definition`
                let parameter_types = self.resolve_parameter_types(&function_type.parameters)?;
                let return_type = if let Some(returns) = &function_type.returns {
                    let return_types = self.resolve_parameter_types(returns)?;
                    if return_types.len() == 1 {
                        return_types.first().copied().unwrap()
                    } else {
                        self.types.register_type(Type::Tuple(TupleType {
                            types: return_types,
                        }))
                    }
                } else {
                    self.types.void()
                };
                Some(self.types.register_type(Type::Function(FunctionType {
                    definition_id: None,
                    implicit_receiver_type: None,
                    parameter_types,
                    return_type,
                    mutability: (&function_type.attributes.mutability).into(),
                    call_mode: (&function_type.attributes.visibility).into(),
                })))
            }
            ir::TypeName::MappingType(mapping_type) => {
                let key_type_id = self.resolve_type_name(
                    &mapping_type.key_type.type_name,
                    Some(DataLocation::Memory),
                )?;
                let value_type_id = self.resolve_type_name(
                    &mapping_type.value_type.type_name,
                    Some(DataLocation::Storage),
                )?;
                Some(self.types.register_type(Type::Mapping(MappingType {
                    key_type_id,
                    value_type_id,
                })))
            }
            ir::TypeName::ElementaryType(elementary_type) => {
                self.type_of_elementary_type(elementary_type, data_location)
            }
            ir::TypeName::IdentifierPath(identifier_path) => {
                self.type_of_identifier_path(identifier_path, data_location)
            }
        }
    }

    /// The scope of the library named in a `using L for ...` directive, or
    /// `None` when it names none, which its resolution has reported.
    pub(super) fn find_library_scope_id(
        &self,
        identifier_path: &ir::IdentifierPath,
    ) -> Option<ScopeId> {
        let library = identifier_path.last()?;
        let reference = self
            .binder
            .find_reference_by_identifier_node_id(library.id())?;
        // The library may be imported, so aliases are followed.
        let definition_id = self
            .binder
            .follow_symbol_aliases(reference.resolution.clone())
            .as_definition_id()?;
        self.binder.scope_id_for_node_id(definition_id)
    }
}

/// Whether `expression` is an address literal, possibly in parentheses.
fn is_address_literal_expression(expression: &ir::Expression) -> bool {
    match expression {
        ir::Expression::HexNumberExpression(hex_number_expression) => {
            hex_number_expression.is_address()
        }
        ir::Expression::TupleExpression(tuple_expression) => match &tuple_expression.items[..] {
            [item] => item
                .expression
                .as_ref()
                .is_some_and(is_address_literal_expression),
            _ => false,
        },
        _ => false,
    }
}
