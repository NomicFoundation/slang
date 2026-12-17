//! Checks for the special `receive` function.
//!
//! A `receive` function may not declare parameters or read `msg.data`,
//! and a library may not declare one.
//!
//! Note that the v2 grammar already rejects most malformed special functions
//! as syntax errors (a `receive` with `internal`/`public` visibility, with
//! `view`/`pure` mutability, or with a `returns` clause). Only the forms that
//! parse cleanly need a semantic check here.

use slang_solidity_v2_common::diagnostics::DiagnosticCollection;
use slang_solidity_v2_common::diagnostics::kinds::semantic::MsgDataInReceiveFunction;
use slang_solidity_v2_common::diagnostics::kinds::structure::{
    LibraryReceiveFunction, MultipleReceiveFunctions,
};
use slang_solidity_v2_common::diagnostics::kinds::type_system::ReceiveFunctionParameters;
use slang_solidity_v2_ir::ir::visitor::Visitor;
use slang_solidity_v2_ir::ir::{self, TextRange};

use crate::binder::{Binder, Definition, Resolution, Typing};
use crate::built_ins::InternalBuiltIn;
use crate::context::FileNodeMapper;
use crate::passes::common::node_location;
use crate::types::{Type, TypeRegistry};

/// Validates every `receive` function in the program.
pub(crate) fn check_receive_functions(
    binder: &Binder,
    types: &TypeRegistry,
    file_node_mapper: &FileNodeMapper,
    diagnostics: &mut DiagnosticCollection,
) {
    for definition in binder.definitions().values() {
        let (members, enclosing_is_library) = match definition {
            Definition::Contract(contract) => (&contract.ir_node.members, false),
            Definition::Interface(interface) => (&interface.ir_node.members, false),
            Definition::Library(library) => (&library.ir_node.members, true),
            _ => continue,
        };

        let mut receive_count = 0usize;

        for member in members.iter() {
            let ir::ContractMember::FunctionDefinition(function) = member else {
                continue;
            };

            if matches!(function.kind, ir::FunctionKind::Receive) {
                receive_count += 1;

                // A container may declare at most one receive function. As in
                // solc, the error is reported on every receive beyond the first.
                if receive_count > 1 {
                    diagnostics.push(
                        file_node_mapper
                            .file_id_from_node_id(function.id())
                            .to_owned(),
                        function.signature_text_range(),
                        MultipleReceiveFunctions,
                    );
                }

                check_receive_function(
                    function,
                    enclosing_is_library,
                    binder,
                    types,
                    file_node_mapper,
                    diagnostics,
                );
            }
        }
    }
}

/// Emits the diagnostics for a single `receive` function:
///
/// * libraries cannot declare a receive function;
/// * a receive function cannot take parameters; and
/// * a receive function cannot read `msg.data`.
///
/// The checks are independent, mirroring solc, so a single receive can emit
/// more than one of them.
fn check_receive_function(
    node: &ir::FunctionDefinition,
    enclosing_is_library: bool,
    binder: &Binder,
    types: &TypeRegistry,
    file_node_mapper: &FileNodeMapper,
    diagnostics: &mut DiagnosticCollection,
) {
    let file_id = file_node_mapper.file_id_from_node_id(node.id()).to_owned();
    let signature_range = node.signature_text_range();

    // Libraries cannot declare a receive function.
    if enclosing_is_library {
        diagnostics.push(
            file_id.clone(),
            signature_range.clone(),
            LibraryReceiveFunction,
        );
    }

    let &Typing::Resolved(type_id) = binder.node_typing(node.id()) else {
        unreachable!("receive function definition is not typed");
    };
    let Type::Function(function_type) = types.get_type_by_id(type_id) else {
        unreachable!("type of function definition is not a function");
    };

    // A receive function cannot take parameters.
    //
    // Note: It also cannot return values, but that is already rejected by the grammar.
    if !function_type.parameter_types.is_empty() {
        let parameters_range = node
            .parameters
            .calculate_text_range()
            .expect("Parameters are not empty");
        diagnostics.push(file_id, parameters_range, ReceiveFunctionParameters);
    }

    ir::visitor::accept_function_definition(
        node,
        &mut MsgDataReporter {
            binder,
            file_node_mapper,
            diagnostics,
        },
    );
}

/// Reports each read of `msg.data`, which is always empty in a receive
/// function.
struct MsgDataReporter<'a> {
    binder: &'a Binder,
    file_node_mapper: &'a FileNodeMapper,
    diagnostics: &'a mut DiagnosticCollection,
}

impl Visitor for MsgDataReporter<'_> {
    fn enter_member_access_expression(&mut self, node: &ir::MemberAccessExpression) -> bool {
        if let Some(reference) = self
            .binder
            .find_reference_by_identifier_node_id(node.member.id())
            && matches!(
                reference.resolution,
                Resolution::BuiltIn(InternalBuiltIn::MsgData)
            )
        {
            let (file_id, range) = node_location(node, self.file_node_mapper);
            self.diagnostics
                .push(file_id, range, MsgDataInReceiveFunction);
        }
        true
    }
}
