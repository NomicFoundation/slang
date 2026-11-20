use ruint::aliases::U256;
use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::diagnostics::kinds::resolution::{
    AmbiguousReference, MemberNotFound, NoMatchingCallableDeclaration,
};
use slang_solidity_v2_common::diagnostics::kinds::type_system::{
    CalldataWriteKind, CannotCallViaContractTypeName, ExplicitConversionNotAllowed,
    ExpressionNotAValue, ExpressionNotAnLValue, ExpressionNotCallable, ExpressionNotIndexable,
    ExpressionNotSliceable, IncompatibleConditionalBranches, InvalidUtf8StringLiteral,
    LiteralTooLarge, MissingIndex, NamedArgumentsInConversion, NotAValueKind,
    PartiallyAppliedFunctionUsedAsValue, StringIndexAccess, WriteToCalldata, WriteToConstant,
    WrongArgumentCountInConversion,
};
use slang_solidity_v2_common::nodes::NodeId;
use slang_solidity_v2_ir::ir;
use slang_solidity_v2_ir::ir::NodeIdentity;

use super::Pass;
use super::disambiguation::OverloadMatch;
use crate::binder::{Binder, Definition, Resolution, Typing};
use crate::built_ins::{BuiltInCallError, InternalBuiltIn};
use crate::context::FileNodeMapper;
use crate::passes::common::node_location;
use crate::types::{
    AddressType, ArraySliceType, ArrayType, BytesType, CallMode, ContractType, ConversionError,
    DataLocation, ErrorType, EventType, FixedSizeArrayType, FunctionType, IntegerType, LiteralKind,
    MappingType, MetaType, NoMobileType, Number, StringType, StructType, Type, TypeId,
    UserMetaType, literals,
};

impl Pass<'_> {
    /// Registers `inner` and the [`Type::MetaType`] wrapping it, returning the
    /// meta-type as a `Typing::Resolved`.
    pub(super) fn meta_typing_of(&mut self, inner: Type) -> Typing {
        let type_id = self.types.register_type(inner);
        Typing::Resolved(
            self.types
                .register_type(Type::MetaType(MetaType { type_id })),
        )
    }

    /// The typing registered for `node`, borrowed out of `binder`. Takes the
    /// binder alone rather than the whole pass, so that a caller which also
    /// reports can hold this borrow and `diagnostics` at the same time.
    fn typing_of_expression_in<'a>(binder: &'a Binder, node: &ir::Expression) -> &'a Typing {
        // Every expression variant registers its typing in the binder during
        // the pass, so we simply look it up by `NodeId`.
        let node_id = node
            .node_id()
            .expect("expression should have a NodeId to look up its typing");
        binder.node_typing(node_id)
    }

    /// The typing registered for `node`, checking nothing: an overload set is
    /// handed on undetermined, so a callee can still select from it. This is a
    /// plain lookup for the typing each expression registers during the pass.
    #[inline]
    pub(super) fn raw_typing_of_expression(&self, node: &ir::Expression) -> &Typing {
        Self::typing_of_expression_in(self.binder, node)
    }

    /// The typing of `node` where nothing can select from an overload set, so
    /// one that reaches this point is reported as ambiguous and sunk to
    /// `Unresolved` rather than handed on undetermined. The typing may still
    /// name something other than a value, so a position that requires one
    /// should use [`Self::check_type_of_value_expression`] instead.
    #[inline]
    pub(super) fn check_typing_of_expression(&mut self, node: &ir::Expression) -> &Typing {
        // The returned typing is borrowed out of `binder` while reporting takes
        // `diagnostics`, so both are reached as separate fields to keep the
        // borrows disjoint. Going through `Self::raw_typing_of_expression`
        // would borrow the whole pass instead, and conflict.
        let typing = Self::typing_of_expression_in(self.binder, node);
        if matches!(typing, Typing::Undetermined(_)) {
            Self::report_ambiguous_reference(self.diagnostics, self.file_node_mapper, node);
            return &Typing::UNRESOLVED;
        }
        typing
    }

    /// The type of `node` in a position that requires a value. On top of
    /// [`Self::check_type_of_value_or_type_name_expression`], an expression
    /// that denotes a type or a module is not a value either, and neither is a
    /// tuple with a component that does, or with an omitted component.
    #[inline]
    pub(super) fn check_type_of_value_expression(
        &mut self,
        node: &ir::Expression,
    ) -> Option<TypeId> {
        // A tuple is typed even when its components name types, as the second
        // argument of `abi.decode` needs, so those are only rejected here. They
        // are looked for first, since a tuple with another component that
        // failed has no type at all. An omitted component is already reported
        // where it is written, so it is rejected silently.
        if let ir::Expression::TupleExpression(tuple) = node
            && (self.report_type_names_in_tuple(tuple) || tuple.has_omitted_component())
        {
            return None;
        }
        self.check_type_of_value_typing(node)
    }

    /// The type of the target of an assignment, which is a value position
    /// where a tuple may omit components, eg. `(x, ) = f()`.
    pub(super) fn check_type_of_assignment_target(
        &mut self,
        node: &ir::Expression,
    ) -> Option<TypeId> {
        if let ir::Expression::TupleExpression(tuple) = node
            && self.report_type_names_in_tuple(tuple)
        {
            return None;
        }
        self.check_type_of_value_typing(node)
    }

    /// The shared tail of [`Self::check_type_of_value_expression`] and
    /// [`Self::check_type_of_assignment_target`], once a tuple's components
    /// have been checked.
    // __SLANG_VALUE_TYPING__ keep the typings that denote a value in sync with
    // the guard in `Self::check_lvalues_under`
    #[inline]
    fn check_type_of_value_typing(&mut self, node: &ir::Expression) -> Option<TypeId> {
        let type_id = self.check_type_of_value_or_type_name_expression(node)?;
        if self.types.get_type_by_id(type_id).is_meta_type() {
            self.report_expression_not_a_value(node, NotAValueKind::TypeOrModule);
            return None;
        }
        Some(type_id)
    }

    /// Reports every component of `tuple`, however deeply nested, that names
    /// a type or a module rather than a value, and returns whether there was
    /// any. Kept out of line, as only tuples reach it.
    #[inline(never)]
    fn report_type_names_in_tuple(&mut self, tuple: &ir::TupleExpression) -> bool {
        let mut found = false;
        for expression in tuple
            .items
            .iter()
            .filter_map(|item| item.expression.as_ref())
        {
            if let ir::Expression::TupleExpression(inner) = expression {
                found |= self.report_type_names_in_tuple(inner);
            } else if self.is_meta_typed(expression) {
                self.report_expression_not_a_value(expression, NotAValueKind::TypeOrModule);
                found = true;
            }
        }
        found
    }

    /// Whether `node` typed as a meta-type, ie. names a type or a module.
    fn is_meta_typed(&self, node: &ir::Expression) -> bool {
        self.raw_typing_of_expression(node)
            .as_type_id()
            .is_some_and(|type_id| self.types.get_type_by_id(type_id).is_meta_type())
    }

    /// The type of `node` in a position that takes either a value or a type
    /// name, so a meta-type is left alone: the operand of an index access
    /// (`uint[]`), a component of a tuple and an argument of a built-in call
    /// (`abi.decode(data, (uint, bool))`). Reports the overload set
    /// [`Self::check_typing_of_expression`] does, and on top of it the typings
    /// that name something which is neither a value nor a type: a built-in (a
    /// namespace such as `abi`, or a built-in function), `super`, and an
    /// uncalled `new`.
    #[inline]
    pub(super) fn check_type_of_value_or_type_name_expression(
        &mut self,
        node: &ir::Expression,
    ) -> Option<TypeId> {
        // The typing is matched down to a `Copy` outcome first, which releases
        // the borrow of `binder` it came from and lets the reporting below take
        // the pass mutably.
        let outcome = match self.check_typing_of_expression(node) {
            Typing::Resolved(type_id) | Typing::This(type_id) => Ok(Some(*type_id)),
            // An overload set has already been reported and sunk above.
            Typing::Unresolved | Typing::Undetermined(_) => Ok(None),
            Typing::BuiltIn(_) => Err(NotAValueKind::BuiltIn),
            Typing::Super(_) => Err(NotAValueKind::Super),
            Typing::NewExpression(_) => Err(NotAValueKind::UncalledNew),
        };
        match outcome {
            Ok(type_id) => type_id,
            Err(kind) => {
                self.report_expression_not_a_value(node, kind);
                None
            }
        }
    }

    /// Reports every expression written to under `node` that does not denote a
    /// writable location: the left operand of an assignment, or the operand of
    /// `delete`, `++` or `--`. Descends through a tuple on its own, so a
    /// component of one is judged at its own range however deeply it is
    /// nested, as [`Self::check_type_of_value_expression`] does for the
    /// components that name a type. A write position is also a value
    /// position, so that check runs alongside this one, and what it rejects
    /// is not judged again here.
    pub(super) fn check_lvalues_under(&mut self, node: &ir::Expression) {
        // A tuple on the left hand side is written component-wise, so each
        // component is a write position of its own, and an omitted one writes
        // nothing. A single component is parenthesisation of the same write.
        if let ir::Expression::TupleExpression(tuple) = node {
            for item in tuple.items.iter() {
                if let Some(expression) = &item.expression {
                    self.check_lvalues_under(expression);
                }
            }
            return;
        }
        // Only an expression that typed as a value is judged: one that did not
        // is either unresolved or already reported as not a value.
        // __SLANG_VALUE_TYPING__ keep in sync with the typings
        // `Self::check_type_of_value_typing` accepts. The two cannot share
        // an accessor on `Typing`: this one only asks whether there is a value,
        // while that one also tells an unresolved typing, which reports
        // nothing, from one naming something that is not a value, which does.
        let is_value = match self.raw_typing_of_expression(node) {
            Typing::Resolved(type_id) => !self.types.get_type_by_id(*type_id).is_meta_type(),
            Typing::This(_) => true,
            _ => false,
        };
        if !is_value {
            return;
        }
        match self.write_target_of(node) {
            WriteTarget::WritableLocation => {}
            WriteTarget::Constant => self.report_write_to_constant(node),
            WriteTarget::Calldata(kind) => self.push_diagnostic(node, WriteToCalldata { kind }),
            WriteTarget::NotALocation => self.report_expression_not_an_lvalue(node),
        }
    }

    /// What `node`, in a position that is written to, denotes.
    fn write_target_of(&self, node: &ir::Expression) -> WriteTarget {
        match node {
            ir::Expression::Identifier(identifier) => {
                self.write_target_of_reference(identifier.id())
            }
            ir::Expression::MemberAccessExpression(member_access) => {
                let operand_typing = self.raw_typing_of_expression(&member_access.operand);
                // A member reached through a contract or interface reference is
                // an external access, which reads through the member's getter;
                // there is no setter to write through. Qualified by the name of
                // a base contract instead (`Base.x`), a state variable is the
                // same location as its plain name.
                if self.typing_is_contract_reference(operand_typing) {
                    return WriteTarget::NotALocation;
                }
                // A calldata struct is the read-only input of a call.
                if let Some(Type::Struct(struct_type)) = operand_typing
                    .as_type_id()
                    .map(|type_id| self.types.get_type_by_id(type_id))
                    && struct_type.location == DataLocation::Calldata
                {
                    return WriteTarget::Calldata(CalldataWriteKind::StructMember);
                }
                // Reaching a member through a type name rather than a value
                // (`S.field`) is already a resolution failure, so there is
                // nothing left to judge here.
                self.write_target_of_reference(member_access.member.id())
            }
            ir::Expression::IndexAccessExpression(index_access) => {
                // A range index yields a slice: a read-only view of the array
                // it comes from.
                if index_access.is_slice {
                    return WriteTarget::NotALocation;
                }
                let operand_type = self
                    .raw_typing_of_expression(&index_access.operand)
                    .as_type_id()
                    .map(|type_id| self.types.get_type_by_id(type_id));
                match operand_type {
                    // An element of an array is a location in its own right,
                    // unless the array is the read-only input of a call.
                    Some(
                        operand_type @ (Type::Array(_) | Type::FixedSizeArray(_) | Type::Bytes(_)),
                    ) => {
                        if operand_type.data_location() == Some(DataLocation::Calldata) {
                            WriteTarget::Calldata(CalldataWriteKind::ArrayElement)
                        } else {
                            WriteTarget::WritableLocation
                        }
                    }
                    // So is an element of a mapping, which only lives in
                    // storage.
                    Some(Type::Mapping(_)) => WriteTarget::WritableLocation,
                    // A single byte of a fixed-size byte array
                    // (`Type::ByteArray`) is deliberately left out: it is
                    // copied out of the word holding it, so it cannot be
                    // modified in place.
                    _ => WriteTarget::NotALocation,
                }
            }
            // `push()` appends an element and yields a reference to it, which
            // is the one call that denotes a location. `push(value)` writes the
            // element itself and yields nothing.
            ir::Expression::FunctionCallExpression(call) => {
                let ir::Expression::MemberAccessExpression(member_access) = &call.operand else {
                    return WriteTarget::NotALocation;
                };
                let is_empty_push_call = call.arguments.is_empty()
                    && matches!(
                        self.resolution_of_identifier(member_access.member.id()),
                        Some(Resolution::BuiltIn(InternalBuiltIn::ArrayPush(_)))
                    );
                if is_empty_push_call {
                    WriteTarget::WritableLocation
                } else {
                    WriteTarget::NotALocation
                }
            }
            _ => WriteTarget::NotALocation,
        }
    }

    /// What the declaration behind the identifier at `node_id` denotes: a
    /// location where it holds a value that lives somewhere (a variable, a
    /// parameter, a state variable or a member of a struct), and nothing
    /// writable where it declares no value at all (a function, a type, an enum
    /// member).
    fn write_target_of_reference(&self, node_id: NodeId) -> WriteTarget {
        let definition = self
            .resolution_of_identifier(node_id)
            .and_then(Resolution::as_definition_id)
            .and_then(|definition_id| self.binder.find_definition_by_id(definition_id));
        match definition {
            Some(
                Definition::Variable(_) | Definition::Parameter(_) | Definition::StructMember(_),
            ) => WriteTarget::WritableLocation,
            // A `public constant` state variable produces a getter, so it's
            // collected as a `Definition::StateVariable`. Non public ones are
            // converted to `ConstantDefinition` in the IR, so they are
            // collected as `Definition::Constant`.
            // TODO(validation) SDR[756]: an `immutable` one is a location only
            // within the constructor of the contract declaring it, and is
            // treated as writable everywhere until then. That needs a
            // `WriteTarget` variant of its own, plus the enclosing function off
            // the scope stack to tell the constructor from the rest.
            Some(Definition::StateVariable(state_variable)) => {
                if matches!(
                    state_variable.ir_node.attributes.mutability,
                    ir::StateVariableMutability::Constant
                ) {
                    WriteTarget::Constant
                } else {
                    WriteTarget::WritableLocation
                }
            }
            Some(Definition::Constant(_)) => WriteTarget::Constant,
            _ => WriteTarget::NotALocation,
        }
    }

    /// The resolution of the reference made through the identifier at
    /// `node_id`, if one was made there.
    fn resolution_of_identifier(&self, node_id: NodeId) -> Option<&Resolution> {
        self.binder
            .find_reference_by_identifier_node_id(node_id)
            .map(|reference| &reference.resolution)
    }

    /// Reports `node` as naming something other than a value. Kept out of line
    /// for the same reason as [`Self::report_ambiguous_reference`].
    #[cold]
    #[inline(never)]
    fn report_expression_not_a_value(&mut self, node: &ir::Expression, kind: NotAValueKind) {
        self.push_diagnostic(node, ExpressionNotAValue { kind });
    }

    /// Reports `node` as written to where it does not denote a writable
    /// location. Kept out of line for the same reason as
    /// [`Self::report_ambiguous_reference`].
    #[cold]
    #[inline(never)]
    fn report_expression_not_an_lvalue(&mut self, node: &ir::Expression) {
        self.push_diagnostic(node, ExpressionNotAnLValue);
    }

    /// Reports `node` as a write to a `constant` declaration. Kept out of line
    /// for the same reason as [`Self::report_ambiguous_reference`].
    #[cold]
    #[inline(never)]
    fn report_write_to_constant(&mut self, node: &ir::Expression) {
        self.push_diagnostic(node, WriteToConstant);
    }

    /// Narrows an overload lookup for a call down to the selected candidate,
    /// reporting when the arguments select none or several of them. A
    /// candidate is returned whenever there is one, so an ambiguous call can
    /// still be typed and its reference still points somewhere.
    pub(super) fn select_overload<T>(
        &mut self,
        operand: &ir::Expression,
        overload_match: OverloadMatch<T>,
    ) -> Option<T> {
        let identifier = reference_identifier_for_expression(operand)
            .expect("Overloaded operand cannot be traced back to identifier");
        match overload_match {
            OverloadMatch::None => {
                // Ruled out by the arguments: on a member that reads as
                // the operand's type not providing it, on a bare name as
                // a failed declaration lookup.
                if matches!(operand, ir::Expression::MemberAccessExpression(_)) {
                    let name = identifier.unparse().to_owned();
                    self.push_diagnostic(identifier, MemberNotFound { name });
                } else {
                    self.push_diagnostic(identifier, NoMatchingCallableDeclaration);
                }
                None
            }
            OverloadMatch::Unique(selected) => Some(selected),
            OverloadMatch::Ambiguous(selected) => {
                Self::report_ambiguous_identifier(
                    self.diagnostics,
                    self.file_node_mapper,
                    identifier,
                );
                Some(selected)
            }
        }
    }

    /// [`Self::select_overload`] for an emitted event, whose name is an
    /// identifier path rather than an expression.
    pub(super) fn select_event_overload<T>(
        &mut self,
        identifier: &ir::Identifier,
        overload_match: OverloadMatch<T>,
    ) -> Option<T> {
        match overload_match {
            OverloadMatch::None => {
                self.push_diagnostic(identifier, NoMatchingCallableDeclaration);
                None
            }
            OverloadMatch::Unique(selected) => Some(selected),
            OverloadMatch::Ambiguous(selected) => {
                Self::report_ambiguous_identifier(
                    self.diagnostics,
                    self.file_node_mapper,
                    identifier,
                );
                Some(selected)
            }
        }
    }

    /// Reports `node` as a reference that matched more than one declaration.
    /// Kept out of line so that reporting, which is rare, does not stop
    /// [`Self::check_typing_of_expression`] from inlining into its many
    /// callers.
    ///
    /// Takes the two fields it needs rather than the pass, so that a caller
    /// holding a typing borrowed out of `binder` can still report.
    #[cold]
    #[inline(never)]
    fn report_ambiguous_reference(
        diagnostics: &mut DiagnosticCollection,
        file_node_mapper: &FileNodeMapper,
        node: &ir::Expression,
    ) {
        if let Some(identifier) = reference_identifier_for_expression(node) {
            Self::report_ambiguous_identifier(diagnostics, file_node_mapper, identifier);
        }
    }

    /// The diagnostic is located at the identifier the reference was made
    /// through, which is also where its name comes from.
    fn report_ambiguous_identifier(
        diagnostics: &mut DiagnosticCollection,
        file_node_mapper: &FileNodeMapper,
        identifier: &ir::Identifier,
    ) {
        let (file_id, range) = node_location(identifier, file_node_mapper);
        let name = identifier.unparse().to_owned();
        diagnostics.push(file_id, range, AmbiguousReference { name });
    }

    pub(super) fn type_of_elementary_type(elementary_type: &ir::ElementaryType) -> Type {
        match elementary_type {
            ir::ElementaryType::AddressType(address_type) => Type::Address(AddressType {
                is_payable: address_type.is_payable,
            }),
            ir::ElementaryType::BytesKeyword(terminal) => {
                Type::from_bytes_keyword(terminal.unparse(), Some(DataLocation::Memory)).unwrap()
            }
            ir::ElementaryType::IntKeyword(terminal) => Type::from_int_keyword(terminal.unparse()),
            ir::ElementaryType::UintKeyword(terminal) => {
                Type::from_uint_keyword(terminal.unparse())
            }
            ir::ElementaryType::FixedKeyword(terminal) => {
                Type::from_fixed_keyword(terminal.unparse())
            }
            ir::ElementaryType::UfixedKeyword(terminal) => {
                Type::from_ufixed_keyword(terminal.unparse())
            }
            ir::ElementaryType::BoolKeyword(_) => Type::Boolean,
            ir::ElementaryType::StringKeyword(_) => Type::String(StringType {
                location: DataLocation::Memory,
            }),
        }
    }

    /// Registers the type a type definition (eg. a contract or a struct)
    /// declares, returning its id.
    fn type_id_of_type_definition(&mut self, definition_id: NodeId) -> TypeId {
        let type_ = self
            .type_of_definition(definition_id)
            .expect("definition kind is handled by type_of_definition");
        self.types.register_type(type_)
    }

    pub(super) fn type_of_definition(&self, definition_id: NodeId) -> Option<Type> {
        let definition = self.binder.find_definition_by_id(definition_id)?;
        definition.try_into().ok()
    }

    /// The ternary takes the mobile type of both branches before computing
    /// their common type.
    pub(super) fn type_of_conditional_expression(
        &mut self,
        node: &ir::ConditionalExpression,
    ) -> Option<TypeId> {
        let true_mobile = self.check_mobile_type_of_value_expression(&node.true_expression);
        let false_mobile = self.check_mobile_type_of_value_expression(&node.false_expression);
        let common = self.types.common_type(true_mobile?, false_mobile?);
        if common.is_none() {
            self.push_diagnostic(node, IncompatibleConditionalBranches);
        }
        common
    }

    /// The mobile type of a value expression that has no target type to check
    /// against (eg. a conditional branch), reporting why it has none.
    fn check_mobile_type_of_value_expression(&mut self, node: &ir::Expression) -> Option<TypeId> {
        let type_id = self.check_type_of_value_expression(node)?;
        self.check_mobile_type(node, type_id)
    }

    /// The mobile type of `type_id`, the type of `node`, reporting why it has
    /// none.
    fn check_mobile_type(&mut self, node: &ir::Expression, type_id: TypeId) -> Option<TypeId> {
        match self.types.compute_mobile_type(type_id) {
            Ok(mobile) => Some(mobile),
            Err(NoMobileType::NotAValue) => {
                self.push_diagnostic(
                    node,
                    ExpressionNotAValue {
                        kind: NotAValueKind::TypeOrModule,
                    },
                );
                None
            }
            Err(NoMobileType::PartiallyAppliedFunction) => {
                self.push_diagnostic(node, PartiallyAppliedFunctionUsedAsValue);
                None
            }
            Err(NoMobileType::LiteralTooLarge) => {
                self.push_diagnostic(node, LiteralTooLarge);
                None
            }
        }
    }

    /// Records the common type both operands of a comparison reconcile to
    /// before the comparison runs.
    pub(super) fn record_comparison_common_operand_type(
        &mut self,
        node_id: NodeId,
        left_type_id: Option<TypeId>,
        right_type_id: Option<TypeId>,
    ) {
        let common = left_type_id
            .zip(right_type_id)
            .and_then(|(left, right)| self.types.common_operand_type(left, right));
        self.binder.set_common_operand_type(node_id, common);
    }

    /// Returns the type of an binary operator expression. If both operands are
    /// number literals, applies `op` to fold them into a narrowed literal type;
    /// otherwise falls back to the implicit-convertibility rule between the
    /// operand types.
    pub(super) fn type_of_binary_operator_expression<F>(
        &mut self,
        left_type_id: Option<TypeId>,
        right_type_id: Option<TypeId>,
        op: F,
    ) -> Option<TypeId>
    where
        F: FnOnce(&Number, &Number) -> Option<Number>,
    {
        let left_type_id = left_type_id?;
        let right_type_id = right_type_id?;

        // If both operands are number constants, fold them using the given operator.
        if let (Some(left_value), Some(right_value)) = (
            self.types.number_value_of_type_id(left_type_id),
            self.types.number_value_of_type_id(right_type_id),
        ) {
            return op(&left_value, &right_value).map(|result| {
                self.types
                    .register_type(Type::Literal(result.to_literal_kind()))
            });
        }

        // TODO(validation) SDR[44]: check that both operands are valid for the operator
        // (needs additional parameter or check at the call site)
        //
        // TODO(validation) SDR[43]: a `None` here means the types are not
        // compatible; we should emit an error, or signal our caller.
        self.types.common_type(left_type_id, right_type_id)
    }

    pub(super) fn type_of_prefix_expression(
        &mut self,
        node: &ir::PrefixExpression,
        operand_type_id: Option<TypeId>,
    ) -> Option<TypeId> {
        match node.operator {
            ir::PrefixExpressionOperator::Minus(_) | ir::PrefixExpressionOperator::Tilde(_) => {
                // Fold `-<constant>` or `~<constant>` by operating on the
                // operand's known number value.
                let operand_type_id = operand_type_id?;
                if let Some(value) = self.types.number_value_of_type_id(operand_type_id) {
                    let result = match node.operator {
                        ir::PrefixExpressionOperator::Minus(_) => value.negate(),
                        ir::PrefixExpressionOperator::Tilde(_) => value.bit_not()?,
                        _ => unreachable!(),
                    };
                    Some(
                        self.types
                            .register_type(Type::Literal(result.to_literal_kind())),
                    )
                } else {
                    // TODO(validation) SDR[1734]: check that the operand type supports the operator
                    Some(operand_type_id)
                }
            }
            ir::PrefixExpressionOperator::PlusPlus(_)
            | ir::PrefixExpressionOperator::MinusMinus(_) => operand_type_id,
            ir::PrefixExpressionOperator::Bang(_) => {
                // TODO(validation) SDR[49]: check that the operand is boolean
                Some(self.types.boolean())
            }
            ir::PrefixExpressionOperator::DeleteKeyword(_) => Some(self.types.void()),
        }
    }

    /// Types an index access (`a[i]`) whose operand is of `operand_type_id`. On
    /// a type name it names an array type instead (eg. `uint[]` or `uint[3]`).
    pub(super) fn typing_of_index_expression(
        &mut self,
        node: &ir::IndexAccessExpression,
        operand_type_id: TypeId,
    ) -> Typing {
        match self.types.get_type_by_id(operand_type_id) {
            // Only a type name can be indexed without an index.
            Type::Array(_)
            | Type::FixedSizeArray(_)
            | Type::ByteArray(_)
            | Type::Bytes(_)
            | Type::Mapping(_)
                if node.start.is_none() =>
            {
                self.push_diagnostic(node, MissingIndex);
                Typing::Unresolved
            }
            // TODO(validation) SDR[58]: for fixed-size arrays, if the index is
            // resolvable at compile time we should check for out-of-bounds
            // accesses.
            Type::Array(ArrayType { element_type, .. })
            | Type::FixedSizeArray(FixedSizeArrayType { element_type, .. }) => {
                Typing::Resolved(*element_type)
            }
            Type::ByteArray(_) | Type::Bytes(_) => Typing::Resolved(self.types.bytes1()),
            Type::String(_) | Type::Literal(LiteralKind::String { .. }) => {
                self.push_diagnostic(node, StringIndexAccess);
                Typing::Unresolved
            }
            // Indexing a slice yields its array's element type.
            Type::ArraySlice(ArraySliceType { array_type_id }) => {
                match self.types.get_type_by_id(*array_type_id) {
                    Type::Array(_) | Type::Bytes(_) if node.start.is_none() => {
                        self.push_diagnostic(node, MissingIndex);
                        Typing::Unresolved
                    }
                    Type::Array(ArrayType { element_type, .. }) => Typing::Resolved(*element_type),
                    Type::Bytes(_) => Typing::Resolved(self.types.bytes1()),
                    Type::String(_) => {
                        self.push_diagnostic(node, StringIndexAccess);
                        Typing::Unresolved
                    }
                    _ => Typing::Unresolved,
                }
            }
            Type::Mapping(MappingType { value_type_id, .. }) => Typing::Resolved(*value_type_id),
            // Indexing a meta-type creates the meta-type of an array, eg. the
            // `uint[]` in `abi.decode(data, (uint[]))` or the fixed-size `uint[3]`.
            Type::MetaType(MetaType {
                type_id: element_type,
            }) => self.typing_of_indexed_meta_type(*element_type, node.start.as_ref()),
            // Indexing a user meta-type likewise creates the meta-type of an
            // array (eg. `MyStruct[]`).
            Type::UserMetaType(UserMetaType { definition_id }) => {
                if let Some(operand_type) = self.type_of_definition(*definition_id) {
                    let element_type = self.types.register_type(operand_type);
                    self.typing_of_indexed_meta_type(element_type, node.start.as_ref())
                } else {
                    Typing::Unresolved
                }
            }
            _ => {
                self.push_diagnostic(&node.operand, ExpressionNotIndexable);
                Typing::Unresolved
            }
        }
    }

    /// Types a range index (`a[i:j]`) whose operand is of `operand_type_id`.
    /// Only dynamically-sized calldata arrays with fixed-size elements (and
    /// slices of them) can be sliced, which yields a [`Type::ArraySlice`]
    /// wrapping the array. Anything else, including a type name, is reported
    /// and left unresolved.
    pub(super) fn typing_of_slice_expression(
        &mut self,
        node: &ir::IndexAccessExpression,
        operand_type_id: TypeId,
    ) -> Typing {
        let is_sliceable = match self.types.get_type_by_id(operand_type_id) {
            // Re-slicing a slice yields the same slice type.
            Type::ArraySlice(_) => return Typing::Resolved(operand_type_id),
            Type::Array(ArrayType {
                element_type,
                location,
            }) => *location == DataLocation::Calldata && self.is_fixed_size(*element_type),
            Type::Bytes(BytesType { location }) | Type::String(StringType { location }) => {
                *location == DataLocation::Calldata
            }
            _ => false,
        };
        if is_sliceable {
            Typing::Resolved(self.types.register_type(Type::ArraySlice(ArraySliceType {
                array_type_id: operand_type_id,
            })))
        } else {
            self.push_diagnostic(&node.operand, ExpressionNotSliceable);
            Typing::Unresolved
        }
    }

    /// Whether values of `type_id` have a fixed size: anything but a
    /// dynamically-sized array, `bytes`, `string`, or a fixed-size array or
    /// struct holding one of those.
    fn is_fixed_size(&self, type_id: TypeId) -> bool {
        match self.types.get_type_by_id(type_id) {
            Type::Array(_) | Type::Bytes(_) | Type::String(_) => false,
            Type::FixedSizeArray(FixedSizeArrayType { element_type, .. }) => {
                self.is_fixed_size(*element_type)
            }
            Type::Struct(StructType { definition_id, .. }) => matches!(
                self.binder.find_definition_by_id(*definition_id),
                Some(Definition::Struct(definition)) if definition.is_fixed_size
            ),
            _ => true,
        }
    }

    /// Unlike an array type name's length, a constant is not a length here: in
    /// expression position solc folds literals only, and rejects `uint[N]`.
    pub(super) fn typing_of_indexed_meta_type(
        &mut self,
        element_type: TypeId,
        size: Option<&ir::Expression>,
    ) -> Typing {
        let Some(size) = size else {
            return self.meta_typing_of(Type::Array(ArrayType {
                element_type,
                location: DataLocation::Memory,
            }));
        };
        let Some(size) = self.literal_array_size(size) else {
            // TODO(validation): a non-literal index is not an array length
            return Typing::Unresolved;
        };
        self.meta_typing_of(Type::FixedSizeArray(FixedSizeArrayType {
            element_type,
            size,
            location: DataLocation::Memory,
        }))
    }

    /// The length an array index denotes, or `None` unless it is a non-negative
    /// integer literal that fits a `U256`. The value is taken from the
    /// expression type to benefit from the constant folding of literals.
    fn literal_array_size(&mut self, size: &ir::Expression) -> Option<U256> {
        // The index is already typed as a value by the enclosing index access,
        // so this only reads back the typing it registered.
        let type_id = self.raw_typing_of_expression(size).as_type_id()?;
        let value = self.types.number_value_of_type_id(type_id)?;
        U256::try_from(value.as_integer()?).ok()
    }

    pub(super) fn type_of_array_expression(
        &mut self,
        array: &ir::ArrayExpression,
    ) -> Option<TypeId> {
        // The element type is folded item by item.
        // It becomes `None` once an item fails its checks or cannot be unified,
        // and stays so. Every later item is still checked, so its problems are
        // reported too, but it's not unified.
        let (first, rest) = array.items.split_first()?;
        let mut element_type = self
            .check_array_literal_item(first)
            .map(|(_, mobile_type_id)| mobile_type_id);

        for item in rest {
            let item_types = self.check_array_literal_item(item);
            element_type = match (element_type, item_types) {
                (Some(element_type), Some((item_type_id, item_mobile_type_id))) => {
                    if self
                        .types
                        .implicitly_convertible_to(item_type_id, element_type)
                    {
                        // If the item type can be converted to the element type, the element type is unchanged.
                        Some(element_type)
                    } else if self
                        .types
                        .implicitly_convertible_to(element_type, item_mobile_type_id)
                    {
                        // If the element type can be converted to the item mobile type, the element type is lifted.
                        Some(item_mobile_type_id)
                    } else {
                        // If neither type can be converted to the other, the array literal is ill-typed, and later
                        // items are not unified.
                        // TODO(validation) SDR[1741,1353]: types are not compatible
                        None
                    }
                }
                _ => None,
            };
        }
        let element_type = element_type?;
        // The elements of an array literal live in memory too, wherever they came from.
        Some(self.types.register_type_with_data_location(
            Type::FixedSizeArray(FixedSizeArrayType {
                element_type,
                size: U256::from(array.items.len()),
                location: DataLocation::Memory,
            }),
            DataLocation::Memory,
        ))
    }

    /// The type and the mobile type of one item of an array literal, reporting
    /// why it has none.
    fn check_array_literal_item(&mut self, item: &ir::Expression) -> Option<(TypeId, TypeId)> {
        let type_id = self.check_type_of_value_expression(item)?;
        let mobile_type_id = self.check_mobile_type(item, type_id)?;
        if !self.types.get_type_by_id(type_id).can_be_array_element() {
            // TODO(validation) SDR[750]: Error if the element type can't be an array element
            return None;
        }
        Some((type_id, mobile_type_id))
    }

    pub(super) fn type_of_left_typed_binary_operator_expression<F>(
        &mut self,
        left_type_id: Option<TypeId>,
        right_type_id: Option<TypeId>,
        op: F,
    ) -> Option<TypeId>
    where
        F: FnOnce(&Number, &Number) -> Option<Number>,
    {
        let left_type_id = left_type_id?;
        let right_type_id = right_type_id?;

        let left_value = self.types.number_value_of_type_id(left_type_id);
        let right_value = self.types.number_value_of_type_id(right_type_id);

        if let (Some(left_value), Some(right_value)) = (&left_value, &right_value) {
            // Both constants, so fold them
            op(left_value, right_value).map(|result| {
                self.types
                    .register_type(Type::Literal(result.to_literal_kind()))
            })
        } else if let Some(left_value) = &left_value {
            // For shifts or exponentiations, if the left operand is a literal,
            // the result is either a `uint256` or an `int256` depending on the
            // sign of `left_operand`.
            if left_value.is_negative() {
                Some(self.types.register_type(Type::Integer(IntegerType {
                    is_signed: true,
                    bits: 256,
                })))
            } else {
                Some(self.types.uint256())
            }
        } else {
            // TODO(validation) SDR[1735]: check that the operand types are valid (needs
            // additional parameter or validation at call site)
            Some(left_type_id)
        }
    }

    pub(super) fn typing_of_resolution(&mut self, resolution: &Resolution) -> Typing {
        match resolution {
            Resolution::Unresolved => Typing::Unresolved,
            Resolution::BuiltIn(built_in) => self.built_ins_resolver().typing_of(built_in),
            Resolution::Definition(definition_id) => {
                self.binder.node_typing(*definition_id).clone()
            }
            Resolution::Ambiguous(definitions) => {
                let mut type_ids = Vec::new();
                for definition_id in definitions {
                    if let &Typing::Resolved(type_id) = self.binder.node_typing(*definition_id) {
                        type_ids.push(type_id);
                    }
                }
                // This is `Unresolved` if none of them is typed, eg. the overrides of a modifier
                Typing::from(type_ids)
            }
        }
    }

    pub(super) fn typing_is_contract_reference(&self, typing: &Typing) -> bool {
        match typing {
            Typing::This(type_id) | Typing::Resolved(type_id) => matches!(
                self.types.get_type_by_id(*type_id),
                Type::Contract(_) | Type::Interface(_)
            ),
            _ => false,
        }
    }

    pub(super) fn typing_of_resolution_as_contract_value_member(
        &mut self,
        resolution: &Resolution,
    ) -> Typing {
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
        // Check if the target is a state variable with a getter or a function
        // with an externalized type; the member is accessed through that type.
        if let Some(member_type_id) =
            match self.binder.find_definition_by_id(definition_id).unwrap() {
                Definition::StateVariable(state_var_definition) => {
                    // A state variable without a getter is not externally visible, so
                    // member lookup never resolves to it through a contract value.
                    let Some(type_id) = state_var_definition.getter_type_id() else {
                        unreachable!("a state variable without a getter is not externally visible")
                    };
                    Some(type_id)
                }
                Definition::Function(function_definition) => {
                    function_definition.externalized_type_id
                }
                _ => None,
            }
        {
            return Typing::Resolved(member_type_id);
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

    /// Whether `contract_id` is accessed from a scope that neither is it nor
    /// derives from it (solc's "Foreign" access). The linearisation includes
    /// the contract itself, so containment means local/deriving access.
    pub(crate) fn is_foreign_contract(&self, contract_id: NodeId) -> bool {
        let Some(current_contract_id) = self.current_contract_node_id() else {
            return true;
        };
        !self
            .binder
            .get_linearised_bases(current_contract_id)
            .is_some_and(|bases| bases.contains(&contract_id))
    }

    /// Returns the typing of the *receiver* of a call — the operand of the
    /// member access being called (eg. for `a.f(...)`, the typing of `a`).
    /// Returns `None` when the call target is not a member access.
    fn type_id_of_value_receiver(&mut self, operand: &ir::Expression) -> Option<TypeId> {
        if let ir::Expression::MemberAccessExpression(member_access_expression) = operand {
            let type_id = self
                .check_typing_of_expression(&member_access_expression.operand)
                .as_type_id()?;
            // A meta-type operand is a namespace qualifier, not
            // a runtime value, so there is no receiver to bind as an implicit
            // first argument during overload resolution.
            if self.types.get_type_by_id(type_id).is_meta_type() {
                return None;
            }
            Some(type_id)
        } else {
            None
        }
    }

    /// Adjusts the type of a member reached through a member access whose
    /// operand types as `operand_typing`:
    /// - reference types with an "inherited" data location take the operand's
    ///   location;
    /// - functions attached via `using for` bind the receiver as their first
    ///   argument, producing a partially applied function;
    /// - `public` and `external` library functions, reached through the library
    ///   or bound, are called by a delegate call;
    /// - function declarations that are not callable through the operand's
    ///   contract/interface type name become the user meta type of their
    ///   definition.
    pub(super) fn adjust_member_access_type_for_operand(
        &mut self,
        type_id: TypeId,
        operand_typing: &Typing,
    ) -> TypeId {
        let type_ = self.types.get_type_by_id(type_id);

        if type_.is_inherited_location() {
            if let Some(operand_location) = operand_typing
                .as_type_id()
                .and_then(|type_id| self.types.get_type_by_id(type_id).data_location())
            {
                let type_ = type_.clone();
                return self
                    .types
                    .register_type_with_data_location(type_, operand_location);
            }
        } else if let Type::Function(function_type) = type_
            && let Some(receiver_type_id) = operand_typing.as_type_id()
        {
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

            if is_delegate_called && self.is_library_type_name(receiver_type_id) {
                return self.types.function_type_with_call_mode(
                    function_type.clone(),
                    CallMode::Delegate { bound: false },
                );
            }

            if let Some(declaration_type_id) = self
                .as_foreign_function_declaration_type(receiver_type_id, function_type.definition_id)
            {
                return declaration_type_id;
            }
        }
        type_id
    }

    /// Whether `definition_id` is a library function that is called by a
    /// delegate call when reached through its library or bound by a `using`
    /// directive: one declared `public` or `external`.
    pub(super) fn is_delegate_called_library_function(&self, definition_id: NodeId) -> bool {
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::Function(function_definition))
                if function_definition.ir_node.is_externally_visible()
        ) && matches!(
            self.binder
                .enclosing_definition_node_id(definition_id)
                .and_then(|library_id| self.binder.find_definition_by_id(library_id)),
            Some(Definition::Library(_))
        )
    }

    /// Whether `type_id` is the type of a library's name, eg. `L` in `L.f`.
    fn is_library_type_name(&self, type_id: TypeId) -> bool {
        matches!(
            self.types.get_type_by_id(type_id),
            Type::UserMetaType(UserMetaType { definition_id })
                if matches!(
                    self.binder.find_definition_by_id(*definition_id),
                    Some(Definition::Library(_))
                )
        )
    }

    /// Returns the user meta type of a function's definition when reaching the
    /// function through a contract/interface *type name* (eg. `C.g`) makes it
    /// a non-callable declaration with no mobile type: external functions
    /// always, and public functions of a *foreign* contract. Internal/private
    /// functions reached the same way stay normal callables (qualified base
    /// calls), as do members of library type names (`L.f`).
    fn as_foreign_function_declaration_type(
        &mut self,
        receiver_type_id: TypeId,
        function_definition_id: Option<NodeId>,
    ) -> Option<TypeId> {
        let Type::UserMetaType(UserMetaType { definition_id }) =
            self.types.get_type_by_id(receiver_type_id)
        else {
            return None;
        };
        if !matches!(
            self.binder.find_definition_by_id(*definition_id),
            Some(Definition::Contract(_) | Definition::Interface(_))
        ) {
            return None;
        }

        let contract_id = *definition_id;

        let definition_id = function_definition_id?;
        let Some(Definition::Function(function_definition)) =
            self.binder.find_definition_by_id(definition_id)
        else {
            return None;
        };
        let is_foreign_and_visible = match function_definition.ir_node.attributes.visibility {
            ir::FunctionVisibility::External => true,
            ir::FunctionVisibility::Public => self.is_foreign_contract(contract_id),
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

    /// Types the explicit conversion of the single argument of `node` to
    /// `target_type_id`, reporting it when the conversion is not allowed. The
    /// conversion is still typed as the target then, so that its uses are
    /// checked as usual.
    fn typing_of_cast(
        &mut self,
        node: &ir::FunctionCallExpression,
        argument_type_id: TypeId,
        target_type_id: TypeId,
    ) -> Typing {
        // The resulting cast type inherits the data location of the argument.
        let argument_type = self.types.get_type_by_id(argument_type_id);
        let type_id = if let Some(data_location) = argument_type.data_location() {
            let target_type = self.types.get_type_by_id(target_type_id).clone();
            self.types
                .register_type_with_data_location(target_type, data_location)
        } else {
            target_type_id
        };
        match self.check_explicit_conversion(argument_type_id, type_id) {
            Ok(()) => {}
            Err(ConversionError::NotAllowed) => {
                self.push_diagnostic(node, ExplicitConversionNotAllowed);
            }
            Err(ConversionError::InvalidUtf8 { position }) => {
                self.push_diagnostic(node, InvalidUtf8StringLiteral { position });
            }
        }
        Typing::Resolved(type_id)
    }

    /// Reports an explicit conversion that is not given exactly one argument.
    fn check_conversion_argument_count(
        &mut self,
        node: &ir::FunctionCallExpression,
        arguments: &[ir::Expression],
    ) {
        if arguments.len() != 1 {
            self.push_diagnostic(node, WrongArgumentCountInConversion);
        }
    }

    /// Collects the types of `arguments`, each of which is a value position.
    pub(super) fn collect_positional_argument_types(
        &mut self,
        arguments: &[ir::Expression],
    ) -> Option<Vec<TypeId>> {
        self.collect_argument_types(arguments, Self::check_type_of_value_expression)
    }

    /// Collects the types of `arguments` for a callee that accepts a type name
    /// in one of them: the second argument of `abi.decode`, the function
    /// `abi.encodeCall` encodes a call to, and the argument of a conversion,
    /// which only allows the library name in `address(L)`. Which of them is
    /// valid is up to the callee.
    pub(super) fn collect_argument_types_allowing_type_names(
        &mut self,
        arguments: &[ir::Expression],
    ) -> Option<Vec<TypeId>> {
        self.collect_argument_types(arguments, Self::check_type_of_value_or_type_name_expression)
    }

    // Generic over the check, rather than taking a function pointer, so that
    // each use can inline it.
    fn collect_argument_types(
        &mut self,
        arguments: &[ir::Expression],
        check: impl Fn(&mut Self, &ir::Expression) -> Option<TypeId>,
    ) -> Option<Vec<TypeId>> {
        // Every argument is checked before the result is folded, so one that has
        // no type does not stop the rest from being checked (and reported).
        let mut types = Vec::with_capacity(arguments.len());
        let mut all_typed = true;
        for argument in arguments {
            match check(self, argument) {
                Some(type_id) => types.push(type_id),
                None => all_typed = false,
            }
        }
        all_typed.then_some(types)
    }

    pub(super) fn typing_of_function_call_with_positional_arguments(
        &mut self,
        node: &ir::FunctionCallExpression,
        arguments: &[ir::Expression],
    ) -> Typing {
        let operand_typing = self.raw_typing_of_expression(&node.operand).clone();
        // A built-in and a conversion each accept a type name in an argument,
        // so theirs are not all value positions; see
        // [`Self::collect_argument_types_allowing_type_names`].
        let accepts_type_names = match &operand_typing {
            Typing::BuiltIn(_) => true,
            Typing::Resolved(type_id) => self.is_conversion_callee(*type_id),
            _ => false,
        };
        let argument_types = if accepts_type_names {
            self.collect_argument_types_allowing_type_names(arguments)
        } else {
            self.collect_positional_argument_types(arguments)
        };

        match operand_typing {
            Typing::Unresolved => {
                // The callee failed to resolve, which is already reported: it
                // is only uncallable as a consequence.
                Typing::Unresolved
            }
            Typing::This(_) | Typing::Super(_) => {
                // `this` and `super` name a contract instance, not a callable
                self.report_operand_not_callable(node);
                Typing::Unresolved
            }
            Typing::NewExpression(type_id) => {
                match self.types.get_type_by_id(type_id) {
                    // `new` creates a contract, a dynamic array (`new T[](n)`),
                    // or a dynamic `bytes`/`string` (`new bytes(n)`), yielding a
                    // value of that type.
                    Type::Array(_) | Type::Contract(_) | Type::Bytes(_) | Type::String(_) => {
                        self.check_positional_arguments_of_creation(
                            node,
                            type_id,
                            arguments,
                            argument_types.as_deref(),
                        );
                        Typing::Resolved(type_id)
                    }
                    _ => Typing::Unresolved,
                }
            }
            Typing::BuiltIn(built_in) => {
                self.check_positional_arguments_of_built_in_call(
                    node,
                    &built_in,
                    arguments,
                    argument_types.as_deref(),
                );
                self.typing_of_built_in_call(node, &built_in, argument_types.as_deref())
            }
            Typing::Resolved(type_id) => self.typing_of_type_called_with_positional_arguments(
                node,
                type_id,
                arguments,
                argument_types.as_deref(),
                false,
            ),
            Typing::Undetermined(type_ids) => {
                // No overload can accept an argument that has no type, so the
                // arguments cannot select one. The argument is reported where it
                // fails, and reporting the call as having no candidate on top of
                // that would just be a cascade.
                let Some(argument_types) = argument_types else {
                    return Typing::Unresolved;
                };
                let receiver_type_id = self.type_id_of_value_receiver(&node.operand);
                let overload_match = self.lookup_function_matching_positional_arguments(
                    &type_ids,
                    &argument_types,
                    receiver_type_id,
                );
                let candidate = self.select_overload(&node.operand, overload_match);

                if let Some(candidate_type_id) = candidate {
                    // The operand disambiguates to the selected overload, even
                    // when calling it turns out to be invalid
                    self.fixup_operand_expression(&node.operand, candidate_type_id);

                    // The selected overload already accepts the arguments.
                    self.typing_of_type_called_with_positional_arguments(
                        node,
                        candidate_type_id,
                        arguments,
                        Some(&argument_types),
                        true,
                    )
                } else {
                    Typing::Unresolved
                }
            }
        }
    }

    /// Narrows an overloaded call operand from its whole candidate set down to
    /// the single selected overload `candidate_type_id`: both the operand's
    /// reference (so it points at the selected declaration) and its recorded
    /// typing (so querying the operand yields the selected overload rather than
    /// the ambiguous `Undetermined` set) are updated.
    fn fixup_operand_expression(&mut self, operand: &ir::Expression, candidate_type_id: TypeId) {
        if let (Some(identifier), Some(definition_id)) = (
            reference_identifier_for_expression(operand),
            self.candidate_definition_id(candidate_type_id),
        ) {
            self.binder
                .fixup_reference(identifier.id(), Resolution::Definition(definition_id));
        }

        if let Some(operand_node_id) = operand.node_id() {
            self.binder
                .update_node_typing(operand_node_id, Typing::Resolved(candidate_type_id));
        }
    }

    /// Whether calling `type_id` is an explicit conversion (eg. `uint(x)` or
    /// `MyEnum(x)`), rather than a struct construction or a call that names an
    /// error or event.
    fn is_conversion_callee(&self, type_id: TypeId) -> bool {
        match self.types.get_type_by_id(type_id) {
            Type::MetaType(_) => true,
            Type::UserMetaType(UserMetaType { definition_id }) => self
                .binder
                .find_definition_by_id(*definition_id)
                .is_some_and(Definition::is_type_conversion_target),
            _ => false,
        }
    }

    /// Types a call whose operand is (or was disambiguated to) `type_id`: a
    /// function value is an actual call, a meta type is a cast (or a struct
    /// construction), and the user meta type of a function is a non-callable
    /// declaration reached through a contract/interface type name.
    /// `argument_types` remains optional because there are cascading
    /// diagnostics that are worth reporting regardless. `skip_arguments_check`
    /// is set when the arguments are already known to be accepted, eg. after
    /// selecting an overload by them.
    fn typing_of_type_called_with_positional_arguments(
        &mut self,
        node: &ir::FunctionCallExpression,
        type_id: TypeId,
        arguments: &[ir::Expression],
        argument_types: Option<&[TypeId]>,
        skip_arguments_check: bool,
    ) -> Typing {
        match self.types.get_type_by_id(type_id) {
            Type::Function(FunctionType { return_type, .. }) => {
                let return_type = *return_type;
                if !skip_arguments_check {
                    self.check_positional_arguments_of_function_call(
                        node,
                        type_id,
                        arguments,
                        argument_types,
                    );
                }
                Typing::Resolved(return_type)
            }
            Type::MetaType(MetaType {
                type_id: target_type_id,
            }) => {
                // This is an explicit cast to the (meta-)type, eg. `uint(x)`.
                let target_type_id = *target_type_id;
                self.check_conversion_argument_count(node, arguments);
                if let Some([argument_type_id]) = argument_types {
                    self.typing_of_cast(node, *argument_type_id, target_type_id)
                } else {
                    Typing::Unresolved
                }
            }
            Type::UserMetaType(UserMetaType { definition_id }) => {
                // A cast to the type of the definition (eg. `MyEnum(1)`), or a
                // struct construction. A UDVT only converts from itself, as
                // other values convert via `wrap`/`unwrap`.
                let definition_id = *definition_id;
                match self.binder.find_definition_by_id(definition_id) {
                    Some(definition) if definition.is_type_conversion_target() => {
                        self.check_conversion_argument_count(node, arguments);
                        let type_id = self.type_id_of_type_definition(definition_id);
                        if let Some([argument_type_id]) = argument_types {
                            self.typing_of_cast(node, *argument_type_id, type_id)
                        } else {
                            Typing::Resolved(type_id)
                        }
                    }
                    Some(Definition::Struct(_)) => {
                        self.check_positional_arguments_of_struct_construction(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        Typing::Resolved(self.type_id_of_type_definition(definition_id))
                    }
                    Some(Definition::Error(_)) => {
                        // TODO(validation): an error instance is only valid in
                        // a `revert` statement or as the second parameter of a
                        // `require`/`assert`. See SDR[1504]
                        self.check_positional_arguments_of_event_or_error(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        let type_id = self
                            .types
                            .register_type(Type::Error(ErrorType { definition_id }));
                        Typing::Resolved(type_id)
                    }
                    Some(Definition::Event(_)) => {
                        // TODO(validation) SDR[950]: an event invocation has
                        // to be prefixed by `emit`.
                        self.check_positional_arguments_of_event_or_error(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        let type_id = self
                            .types
                            .register_type(Type::Event(EventType { definition_id }));
                        Typing::Resolved(type_id)
                    }
                    Some(Definition::Function(_)) => {
                        // Calling a function referenced through a contract/interface
                        // type name (eg. `C.f()`) is invalid: it's a non-callable
                        // declaration.
                        let (file_id, range) = node_location(node, self.file_node_mapper);

                        self.diagnostics
                            .push(file_id, range, CannotCallViaContractTypeName);
                        Typing::Unresolved
                    }
                    Some(_) => {
                        // Report any other definitions as expression not
                        // callable. In practice only path imports can ever
                        // reach here, but it's a safe default.
                        self.report_operand_not_callable(node);
                        Typing::Unresolved
                    }
                    None => {
                        unreachable!("Invalid user meta type; not linking a definition");
                    }
                }
            }
            _ => {
                // The operand is a value of some other type, which is not
                // callable (eg. `1(2)`, or a mapping, which is indexed).
                self.report_operand_not_callable(node);
                Typing::Unresolved
            }
        }
    }

    pub(super) fn collect_named_argument_types<'a>(
        &mut self,
        arguments: &'a [ir::NamedArgument],
    ) -> Option<Vec<(&'a str, TypeId)>> {
        // As in `collect_positional_argument_types`, every argument is checked
        // before the result is folded.
        let mut types = Vec::with_capacity(arguments.len());
        let mut all_typed = true;
        for argument in arguments {
            match self.check_type_of_value_expression(&argument.value) {
                Some(type_id) => types.push((argument.name.unparse(), type_id)),
                None => all_typed = false,
            }
        }
        all_typed.then_some(types)
    }

    pub(super) fn typing_of_function_call_with_named_arguments(
        &mut self,
        node: &ir::FunctionCallExpression,
        arguments: &[ir::NamedArgument],
    ) -> Typing {
        let operand_typing = self.raw_typing_of_expression(&node.operand).clone();
        let argument_types = self.collect_named_argument_types(arguments);

        let (typing, definition_id) = match operand_typing {
            Typing::Unresolved => {
                // The callee failed to resolve, which is already reported: it
                // is only uncallable as a consequence.
                (Typing::Unresolved, None)
            }
            Typing::This(_) | Typing::Super(_) => {
                // `this` and `super` name a contract instance, not a callable
                self.report_operand_not_callable(node);
                (Typing::Unresolved, None)
            }
            Typing::Resolved(type_id) => self.typing_of_type_called_with_named_arguments(
                node,
                type_id,
                arguments,
                argument_types.as_deref(),
                false,
            ),
            Typing::Undetermined(type_ids) => {
                // As in the positional form, an argument without a type cannot
                // select an overload, and reporting the call would only cascade.
                match argument_types.as_deref() {
                    None => (Typing::Unresolved, None),
                    Some(argument_types) => {
                        let receiver_type_id = self.type_id_of_value_receiver(&node.operand);
                        let overload_match = self.lookup_function_matching_named_arguments(
                            &type_ids,
                            argument_types,
                            receiver_type_id,
                        );
                        let candidate = self.select_overload(&node.operand, overload_match);

                        if let Some(candidate_type_id) = candidate {
                            // The operand disambiguates to the selected overload,
                            // even when calling it turns out to be invalid
                            self.fixup_operand_expression(&node.operand, candidate_type_id);

                            // The selected overload already accepts the arguments.
                            self.typing_of_type_called_with_named_arguments(
                                node,
                                candidate_type_id,
                                arguments,
                                Some(argument_types),
                                true,
                            )
                        } else {
                            (Typing::Unresolved, None)
                        }
                    }
                }
            }
            Typing::NewExpression(type_id) => {
                // The arguments of a contract creation name the parameters of
                // its constructor; those of any other creation name nothing.
                let (typing, definition_id) = match self.types.get_type_by_id(type_id) {
                    Type::Contract(ContractType { definition_id }) => {
                        (Typing::Resolved(type_id), Some(*definition_id))
                    }
                    // only contracts can be created with `new` and named
                    // arguments
                    _ => (Typing::Unresolved, None),
                };
                self.check_named_arguments_of_creation(
                    node,
                    type_id,
                    arguments,
                    argument_types.as_deref(),
                );
                (typing, definition_id)
            }
            Typing::BuiltIn(built_in) => {
                self.check_named_arguments_of_built_in_call(node, &built_in, arguments);
                // NOTE: the parameters of a built-in have no names, so named
                // arguments are not supported. For compatibility with solc, an
                // empty `{}` is still typed, as the same call without
                // arguments.
                let typing = if arguments.is_empty() {
                    self.typing_of_built_in_call(node, &built_in, Some(&[]))
                } else {
                    Typing::Unresolved
                };
                (typing, None)
            }
        };

        // Reference and resolve named arguments
        self.resolve_named_arguments(arguments, definition_id);

        typing
    }

    /// Types a call with named arguments whose operand is (or was
    /// disambiguated to) `type_id`, additionally returning the definition the
    /// operand resolves to (if any). Only function values, struct constructions
    /// and error constructions are callable this way; the user meta types of a
    /// function and of an event are non-callable declarations, reached through
    /// a contract/interface type name and outside an `emit` statement
    /// respectively. Anything else, including the alias of an imported file, is
    /// not callable at all. `skip_arguments_check` is set when the arguments
    /// are already known to be accepted, eg. after selecting an overload by
    /// them.
    fn typing_of_type_called_with_named_arguments(
        &mut self,
        node: &ir::FunctionCallExpression,
        type_id: TypeId,
        arguments: &[ir::NamedArgument],
        argument_types: Option<&[(&str, TypeId)]>,
        skip_arguments_check: bool,
    ) -> (Typing, Option<NodeId>) {
        match self.types.get_type_by_id(type_id) {
            Type::Function(FunctionType {
                definition_id,
                return_type,
                ..
            }) => {
                let (definition_id, return_type) = (*definition_id, *return_type);
                if !skip_arguments_check {
                    self.check_named_arguments_of_function_call(
                        node,
                        type_id,
                        arguments,
                        argument_types,
                    );
                }
                (Typing::Resolved(return_type), definition_id)
            }
            Type::MetaType(_) => {
                // A cast to the given type, which takes no named arguments.
                self.push_diagnostic(node, NamedArgumentsInConversion);
                (Typing::Unresolved, None)
            }
            Type::UserMetaType(UserMetaType { definition_id }) => {
                // Function call with named arguments are only valid in user
                // types of the struct kind, which results in the construction
                // of such struct in memory
                let definition_id = *definition_id;
                match self.binder.find_definition_by_id(definition_id) {
                    Some(definition) if definition.is_type_conversion_target() => {
                        // A cast to the type of the definition, which takes no
                        // named arguments.
                        self.push_diagnostic(node, NamedArgumentsInConversion);
                        (Typing::Unresolved, None)
                    }
                    Some(Definition::Struct(_)) => {
                        // struct construction
                        self.check_named_arguments_of_struct_construction(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        let type_id = self.type_id_of_type_definition(definition_id);
                        (Typing::Resolved(type_id), Some(definition_id))
                    }
                    Some(Definition::Error(_)) => {
                        // error "instantiation"
                        // TODO(validation): an error instance is only valid in
                        // a `revert` statement or as the second parameter of a
                        // `require`/`assert`
                        self.check_named_arguments_of_event_or_error(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        let type_id = self
                            .types
                            .register_type(Type::Error(ErrorType { definition_id }));
                        (Typing::Resolved(type_id), Some(definition_id))
                    }
                    Some(Definition::Event(_)) => {
                        // TODO(validation) SDR[950]: an event invocation has to
                        // be prefixed by `emit` so this type is not valid in
                        // any other position.
                        self.check_named_arguments_of_event_or_error(
                            node,
                            definition_id,
                            arguments,
                            argument_types,
                        );
                        let type_id = self
                            .types
                            .register_type(Type::Event(EventType { definition_id }));
                        (Typing::Resolved(type_id), Some(definition_id))
                    }
                    Some(Definition::Function(_)) => {
                        // Calling a function via a contract/interface type name is
                        // invalid. Still return the definition so the argument
                        // names resolve against its parameters.
                        let (file_id, range) = node_location(node, self.file_node_mapper);

                        self.diagnostics
                            .push(file_id, range, CannotCallViaContractTypeName);
                        (Typing::Unresolved, Some(definition_id))
                    }
                    Some(_) => {
                        // Report any other definitions as expression not
                        // callable through named arguments. In practice only
                        // path imports can ever reach here, but it's a safe
                        // default.
                        self.report_operand_not_callable(node);
                        (Typing::Unresolved, None)
                    }
                    None => {
                        unreachable!("Invalid user meta type; not linking a definition");
                    }
                }
            }
            _ => {
                // The operand is a value of some other type, which is not
                // callable (eg. `3({a: 1})`).
                self.report_operand_not_callable(node);
                (Typing::Unresolved, None)
            }
        }
    }

    /// Reports the callee of a call as not callable.
    fn report_operand_not_callable(&mut self, node: &ir::FunctionCallExpression) {
        let (file_id, range) = node_location(node, self.file_node_mapper);
        self.diagnostics.push(file_id, range, ExpressionNotCallable);
    }

    /// Types a call to `built_in` with positional `argument_types`, reporting
    /// the call if it produces no result type.
    fn typing_of_built_in_call(
        &mut self,
        node: &ir::FunctionCallExpression,
        built_in: &InternalBuiltIn,
        argument_types: Option<&[TypeId]>,
    ) -> Typing {
        match self
            .built_ins_resolver()
            .type_of_function_call(built_in, argument_types)
        {
            Ok(type_id) => Typing::Resolved(type_id),
            Err(error) => {
                self.report_built_in_call_error(node, error);
                Typing::Unresolved
            }
        }
    }

    /// Reports a built-in call that produced no result type, at the call site.
    /// The failures that carry no diagnostic are silent by design: the
    /// arguments, or what the call depends on, already reported their own
    /// failure.
    fn report_built_in_call_error(
        &mut self,
        node: &ir::FunctionCallExpression,
        error: BuiltInCallError,
    ) {
        match error {
            BuiltInCallError::Diagnostic(kind) => self.push_diagnostic(node, kind),
            BuiltInCallError::InvalidArguments | BuiltInCallError::UnresolvedDependency => {}
        }
    }

    /// Whether `resolution` names a modifier, or the overrides of one. A
    /// modifier is not a value, so a reference to one is unresolved, and only a
    /// function header can make one: check only unresolved references.
    pub(super) fn resolves_to_modifier(&self, resolution: &Resolution) -> bool {
        let is_modifier = |definition_id: &NodeId| {
            matches!(
                self.binder.find_definition_by_id(*definition_id),
                Some(Definition::Modifier(_))
            )
        };
        match resolution {
            Resolution::Definition(definition_id) => is_modifier(definition_id),
            Resolution::Ambiguous(definition_ids) => definition_ids.iter().all(is_modifier),
            Resolution::BuiltIn(_) | Resolution::Unresolved => false,
        }
    }

    /// Whether `definition_id` is an event.
    pub(super) fn is_event_definition(&self, definition_id: NodeId) -> bool {
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::Event(_))
        )
    }

    /// Whether `definition_id` is an error.
    pub(super) fn is_error_definition(&self, definition_id: NodeId) -> bool {
        matches!(
            self.binder.find_definition_by_id(definition_id),
            Some(Definition::Error(_))
        )
    }

    /// Whether a callee typed as `typing` can take call options: only a
    /// function called by a message call can, ie. an external function, a
    /// contract creation, or the low-level `call`, `delegatecall` and
    /// `staticcall` of an address. Returns `None` when `typing` is not a
    /// function at all (eg. a value, a type name or `msg`), or did not resolve.
    pub(super) fn call_options_allowed(&self, typing: &Typing) -> Option<bool> {
        match typing {
            Typing::Resolved(type_id) => self.call_options_allowed_for_type(*type_id),
            Typing::NewExpression(type_id) => Some(matches!(
                self.types.get_type_by_id(*type_id),
                Type::Contract(_)
            )),
            Typing::BuiltIn(built_in) => match built_in {
                InternalBuiltIn::AddressCall
                | InternalBuiltIn::AddressDelegatecall
                | InternalBuiltIn::AddressStaticcall => Some(true),
                InternalBuiltIn::Abi
                | InternalBuiltIn::Block
                | InternalBuiltIn::Msg
                | InternalBuiltIn::Tx
                | InternalBuiltIn::ModifierUnderscore => None,
                _ => Some(false),
            },
            // Overloads of one name are all called the same way, so the set is
            // rejected only when none of them can take call options.
            Typing::Undetermined(type_ids) => type_ids
                .iter()
                .filter_map(|type_id| self.call_options_allowed_for_type(*type_id))
                .reduce(|any_allowed, allowed| any_allowed || allowed),
            Typing::This(_) | Typing::Super(_) | Typing::Unresolved => None,
        }
    }

    fn call_options_allowed_for_type(&self, type_id: TypeId) -> Option<bool> {
        match self.types.get_type_by_id(type_id) {
            Type::Function(function_type) => Some(function_type.call_mode.is_external()),
            // A function declaration reached through its contract's name, or an
            // event or error, is called as a function but not externally.
            Type::UserMetaType(UserMetaType { definition_id }) => {
                match self.binder.find_definition_by_id(*definition_id) {
                    Some(Definition::Function(_) | Definition::Event(_) | Definition::Error(_)) => {
                        Some(false)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

// Given an expression node that resolves to a reference, return the identifier
// the reference was made through. If the expression cannot be traced back to a
// single reference, return `None`.
fn reference_identifier_for_expression(node: &ir::Expression) -> Option<&ir::Identifier> {
    match &node {
        ir::Expression::MemberAccessExpression(f) => Some(&f.member),
        ir::Expression::Identifier(f) => Some(f),
        ir::Expression::CallOptionsExpression(f) => reference_identifier_for_expression(&f.operand),
        _ => None,
    }
}

/// Typing functions for literals
impl Pass<'_> {
    pub(super) fn type_of_string_expression(node: &ir::StringExpression) -> Type {
        // Hex string literals carry distinct provenance (mirroring `HexInteger`
        // vs `Integer`); regular and unicode strings share `String` since they
        // are indistinguishable once decoded.
        let kind = match node {
            ir::StringExpression::StringLiterals(literals) => LiteralKind::String {
                value: literals::value_of_string_literals(literals).into_boxed_slice(),
            },
            ir::StringExpression::HexStringLiterals(literals) => LiteralKind::HexString {
                value: literals::value_of_hex_string_literals(literals).into_boxed_slice(),
            },
            ir::StringExpression::UnicodeStringLiterals(literals) => LiteralKind::String {
                value: literals::value_of_unicode_string_literals(literals).into_boxed_slice(),
            },
        };
        Type::Literal(kind)
    }

    pub(super) fn type_of_hex_number_expression(
        hex_number_expression: &ir::HexNumberExpression,
    ) -> Option<Type> {
        let mut hex_number = hex_number_expression.literal.unparse().to_owned();
        hex_number.retain(|character| character != '_');
        // Source-text byte width: `0x` prefix is stripped
        let digits = u32::try_from(hex_number.len().saturating_sub(2)).ok()?;
        if digits == 40 {
            // TODO(validation) SDR[38]: verify the address is valid (ie. has a valid checksum)
            // We need at least an implementation of SHA3 to compute the checksum
            return Some(Type::Address(AddressType { is_payable: false }));
        }
        let value = Number::from_hex_number_expression(hex_number_expression)?
            .into_integer()
            .expect("hex literal must parse to an integer")
            .to_biguint()
            .expect("hex literal must be non-negative");
        // Each pair of hex digits is one byte. An odd digit count spans no
        // whole number of bytes, so the literal is a plain integer.
        if digits % 2 == 1 {
            return Some(Type::Literal(LiteralKind::Integer {
                value: value.into(),
            }));
        }
        Some(Type::Literal(LiteralKind::HexInteger {
            value,
            bytes: digits / 2,
        }))
    }
}

/// What an expression in a position that is written to denotes, which decides
/// whether the write is valid and, where it is not, what to report.
enum WriteTarget {
    /// A location the write can go to.
    WritableLocation,
    /// A `constant` declaration: it holds a value, but one fixed at compile
    /// time, so there is no location behind it to write to.
    Constant,
    /// An element of a calldata array or a member of a calldata struct: a
    /// location, but in the read-only input of a call.
    Calldata(CalldataWriteKind),
    /// No location at all: a computed value such as a call result or an
    /// operator application, an external access that reads through a getter,
    /// or a name that denotes no value in the first place.
    NotALocation,
}
