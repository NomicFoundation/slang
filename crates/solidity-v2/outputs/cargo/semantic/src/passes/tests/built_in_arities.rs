//! Tests that the hand-written rules on the arguments and the result of a call
//! to a built-in function agree with the arity the language definition gives it.

use slang_solidity_v2_common::nodes::NodeId;
use smallvec::smallvec;

use super::support::{Analyse, Analysis};
use crate::binder::Definition;
use crate::built_ins::{
    BuiltInArity, BuiltInCallError, BuiltInOverloadMatch, BuiltInsResolver, InternalBuiltIn,
};
use crate::types::{TupleType, Type, TypeId, TypeRegistry};

/// The number of values a call with the result type `type_id` returns.
fn count_returned_values(types: &TypeRegistry, type_id: TypeId) -> usize {
    match types.get_type_by_id(type_id) {
        Type::Tuple(TupleType { types }) => types.len(),
        _ => 1,
    }
}

/// The node of the one user-defined value type of `analysis`.
fn find_user_defined_value_type(analysis: &Analysis) -> NodeId {
    analysis
        .binder()
        .definitions()
        .values()
        .find(|definition| matches!(definition, Definition::UserDefinedValueType(_)))
        .expect("the source declares a user-defined value type")
        .node_id()
}

#[test]
fn solidity_built_ins_follow_their_arity() {
    let analysis = Analysis::of_source("type Amount is uint256;")
        .run(Analyse::Types)
        .expect_no_diagnostics();
    let definition_id = find_user_defined_value_type(&analysis);
    let (binder, mut types) = analysis.into_binder_and_types();
    let uint256 = types.uint256();

    for built_in in InternalBuiltIn::all_in_solidity_context(uint256, definition_id) {
        let mut resolver = BuiltInsResolver::new(&binder, &mut types);

        let parameter_types = resolver.parameter_types_of(&built_in);
        let has_leading_parameters = resolver.leading_parameter_types_of(&built_in).is_some();
        let is_overloaded =
            resolver.match_overload(&built_in, &[]) != BuiltInOverloadMatch::NotOverloaded;
        let is_callable = !matches!(
            resolver.type_of_function_call(&built_in, Some(&[])),
            Err(BuiltInCallError::Diagnostic(_))
        );

        let arity = built_in.arity();
        assert_eq!(
            is_callable,
            arity.is_some(),
            "{built_in:?} must declare an arity if and only if it is callable"
        );
        assert_eq!(
            is_overloaded,
            arity == Some(BuiltInArity::Overloaded),
            "{built_in:?} declared arity doesn't match how it's checked"
        );
        if has_leading_parameters {
            assert_eq!(
                arity,
                Some(BuiltInArity::Variadic),
                "{built_in:?} expected to declare variadic arity"
            );
        }

        let Some(BuiltInArity::Fixed {
            parameters,
            returns,
        }) = arity
        else {
            assert_eq!(
                parameter_types, None,
                "{built_in:?} has checked parameter types but declares no fixed arity"
            );
            continue;
        };

        let argument_types = match built_in {
            // The type of its second argument depends on the first, so it has a
            // rule of its own instead of a list of parameter types.
            InternalBuiltIn::AbiEncodeCall => {
                assert_eq!(parameter_types, None);
                smallvec![uint256; parameters]
            }
            // No supported version has them, so no rule checks their arguments.
            InternalBuiltIn::Sha3 | InternalBuiltIn::Suicide => {
                assert_eq!(parameter_types, None);
                smallvec![uint256; parameters]
            }
            _ => parameter_types.unwrap_or_else(|| panic!("{built_in:?} has no parameter types")),
        };
        assert_eq!(
            argument_types.len(),
            parameters,
            "{built_in:?} has mismatched declared arity with checked parameter types"
        );

        let result_type = resolver
            .type_of_function_call(&built_in, Some(&argument_types))
            .unwrap_or_else(|error| panic!("a call to {built_in:?} has no type: {error:?}"));
        assert_eq!(
            count_returned_values(&types, result_type),
            returns,
            "{built_in:?} declared return value count doesn't match typing of call"
        );
    }
}

#[test]
fn yul_built_in_functions_have_a_fixed_arity() {
    for built_in in InternalBuiltIn::all_in_yul_context() {
        assert!(
            matches!(built_in.arity(), None | Some(BuiltInArity::Fixed { .. })),
            "{built_in:?} declares non-fixed arity"
        );
    }
}
