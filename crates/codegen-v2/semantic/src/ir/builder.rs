use std::collections::BTreeSet;

use language_v2_definition::model::{self, Language};

use super::model::NodeType;
use super::{IrModel, IrModelMutator, ModelWithBuilder};

pub fn build_v2_ir_model(language: &Language) -> ModelWithBuilder {
    let cst_model = IrModel::from_language(language);
    let mut mutator = IrModelMutator::create_from(&cst_model);

    // TODO(v2): consider modifying the parser to generate its output with:
    // - redundant unique terminals already elided
    // - optional unique terminals converted to boolean values instead
    // This would reduce the amount of work and allocations the parser needs to
    // do, since we're dropping them in the IR model anyways.

    remove_redundant_terminal_nodes(&cst_model, &mut mutator);
    flatten_contract_specifiers(&mut mutator);
    simplify_identifier_path_element(&mut mutator);
    unify_function_types(&mut mutator);
    normalize_catch_clauses(&mut mutator);
    flatten_function_attributes(&mut mutator);
    flatten_modifier_attributes(&mut mutator);
    flatten_state_variable_attributes(&mut mutator);
    transmute_constant_state_variables(&mut mutator);
    collapse_redundant_node_types(&mut mutator);
    restrict_invocation_arguments(&mut mutator);
    simplify_string_literals(&mut mutator);
    normalize_experimental_feature(&mut mutator);
    normalize_abicoder_version(&mut mutator);
    normalize_assembly_statement(&mut mutator);
    normalize_version_pragma(&mut mutator);
    normalize_yul_terminals(&mut mutator);
    simplify_imports(&mut mutator);
    simplify_parameters(&mut mutator);
    simplify_mapping_type_parameters(&mut mutator);
    rename_operator_fields(&mut mutator);
    rename_operator_choice_types(&mut mutator);
    simplify_booleans(&mut mutator);
    reshape_yul_switch_cases(&mut mutator);

    // Final clean-up:
    remove_unused_types(&mut mutator);
    remove_unreferenced_terminals(&mut mutator);

    mutator.into()
}

fn remove_redundant_terminal_nodes(cst_model: &IrModel, mutator: &mut IrModelMutator) {
    // remove fields from sequences that contain redundant terminal nodes
    for (sequence_id, sequence) in &cst_model.sequences {
        for field in &sequence.fields {
            if !field.is_optional
                && field.field_type.is_terminal()
                && cst_model.terminals[field.field_type.as_identifier()]
                    .unique_symbol
                    .is_some()
            {
                mutator.remove_sequence_field(sequence_id, &field.label);
            }
        }
    }
}

fn flatten_contract_specifiers(mutator: &mut IrModelMutator) {
    // Flatten contract specifiers and bring the inherited types and storage
    // layout to the contract definition itself.
    mutator.remove_type("ContractSpecifiers");
    mutator.remove_type("ContractSpecifier");
    mutator.collapse_sequence("InheritanceSpecifier");
    mutator.collapse_sequence("StorageLayoutSpecifier");
    mutator.insert_sequence_field_before(
        "ContractDefinition",
        "inheritance_types",
        "InheritanceTypes",
        false,
        "members",
    );
    mutator.insert_sequence_field_before(
        "ContractDefinition",
        "storage_layout",
        "Expression",
        true,
        "members",
    );
}

fn simplify_identifier_path_element(mutator: &mut IrModelMutator) {
    // Collapse `IdentifierPathElement` by expanding the `AddressKeyword` variant
    mutator.collapse_choice("IdentifierPathElement", "Identifier");
}

fn unify_function_types(mutator: &mut IrModelMutator) {
    // Unifiy function definition types
    mutator.add_enum_type(
        "FunctionKind",
        &["Regular", "Constructor", "Fallback", "Receive"],
    );

    // Add the kind to the FunctionDefinition type, which will now hold all kinds
    mutator.insert_sequence_field_before(
        "FunctionDefinition",
        "kind",
        "FunctionKind",
        false,
        "parameters",
    );

    // Then remove other specific function types and related attributes
    mutator.remove_type("ConstructorDefinition");
    mutator.remove_type("ConstructorAttributes");
    mutator.remove_type("ConstructorAttribute");

    mutator.remove_type("FallbackFunctionDefinition");
    mutator.remove_type("FallbackFunctionAttributes");
    mutator.remove_type("FallbackFunctionAttribute");

    mutator.remove_type("ReceiveFunctionDefinition");
    mutator.remove_type("ReceiveFunctionAttributes");
    mutator.remove_type("ReceiveFunctionAttribute");

    // This also requires modifying the name and body fields
    mutator.remove_sequence_field("FunctionDefinition", "name");
    mutator.insert_sequence_field_before(
        "FunctionDefinition",
        "name",
        "Identifier",
        true,
        "parameters",
    );

    // `function receive()` and `function fallback()` are regular functions named after the
    // keyword, so every `FunctionName` variant becomes an `Identifier`
    mutator.collapse_choice("FunctionName", "Identifier");

    // Flatten 'FunctionBody' into an optional 'Block':
    mutator.remove_type("FunctionBody");
    mutator.add_sequence_field("FunctionDefinition", "body", "Block", true);

    // Flatten 'ModifierBody' into an optional 'Block':
    mutator.remove_type("ModifierBody");
    mutator.add_sequence_field("ModifierDefinition", "body", "Block", true);
}

fn flatten_modifier_attributes(mutator: &mut IrModelMutator) {
    // Modifiers keep their own definition type, with their attributes reduced
    // to the two they accept
    mutator.remove_type("ModifierAttributes");
    mutator.remove_type("ModifierAttribute");

    mutator.add_sequence_type("ModifierAttributes");
    mutator.add_sequence_boolean("ModifierAttributes", "is_virtual");
    mutator.add_sequence_field(
        "ModifierAttributes",
        "override_specifier",
        "OverridePaths",
        true,
    );

    // Parameters are optional in the source, but empty when omitted
    mutator.remove_sequence_field("ModifierDefinition", "parameters");
    mutator.insert_sequence_field_before(
        "ModifierDefinition",
        "parameters",
        "Parameters",
        false,
        "body",
    );
    mutator.insert_sequence_field_before(
        "ModifierDefinition",
        "attributes",
        "ModifierAttributes",
        false,
        "body",
    );
}

fn normalize_catch_clauses(mutator: &mut IrModelMutator) {
    // Replace `CatchClauseError` with a plain enum and lift the parameters into `CatchClause`
    mutator.remove_type("CatchClauseError");

    mutator.add_enum_type("CatchClauseKind", &["Error", "Panic", "LowLevel"]);
    mutator.insert_sequence_field_before("CatchClause", "kind", "CatchClauseKind", false, "body");
    mutator.insert_sequence_field_before("CatchClause", "parameters", "Parameters", true, "body");

    // Remove and add back the clauses collection type to allow a custom builder
    mutator.remove_type("CatchClauses");
    mutator.add_collection_type("CatchClauses", "CatchClause");
    mutator.add_sequence_field("TryStatement", "catch_clauses", "CatchClauses", false);
}

fn flatten_function_attributes(mutator: &mut IrModelMutator) {
    // Function visibility, computed from a subset of the attributes
    mutator.add_enum_type(
        "FunctionVisibility",
        &["Public", "Private", "Internal", "External"],
    );

    // Function mutability, computed from a subset of the attributes
    mutator.add_enum_type(
        "FunctionMutability",
        &["Pure", "View", "NonPayable", "Payable"],
    );

    mutator.add_collection_type("ModifierInvocations", "ModifierInvocation");

    mutator.remove_type("FunctionAttributes");
    mutator.remove_type("FunctionAttribute");

    mutator.add_sequence_type("FunctionAttributes");
    mutator.add_sequence_field(
        "FunctionAttributes",
        "visibility",
        "FunctionVisibility",
        false,
    );
    mutator.add_sequence_boolean("FunctionAttributes", "has_explicit_visibility");
    mutator.add_sequence_field(
        "FunctionAttributes",
        "mutability",
        "FunctionMutability",
        false,
    );
    mutator.add_sequence_boolean("FunctionAttributes", "is_virtual");
    mutator.add_sequence_field(
        "FunctionAttributes",
        "override_specifier",
        "OverridePaths",
        true,
    );
    mutator.add_sequence_field(
        "FunctionAttributes",
        "modifier_invocations",
        "ModifierInvocations",
        false,
    );

    mutator.insert_sequence_field_before(
        "FunctionDefinition",
        "attributes",
        "FunctionAttributes",
        false,
        "returns",
    );

    mutator.remove_type("FunctionTypeAttributes");
    mutator.remove_type("FunctionTypeAttribute");

    mutator.add_sequence_type("FunctionTypeAttributes");
    mutator.add_sequence_field(
        "FunctionTypeAttributes",
        "visibility",
        "FunctionVisibility",
        false,
    );
    mutator.add_sequence_field(
        "FunctionTypeAttributes",
        "mutability",
        "FunctionMutability",
        false,
    );

    mutator.insert_sequence_field_before(
        "FunctionType",
        "attributes",
        "FunctionTypeAttributes",
        false,
        "returns",
    );
}

fn flatten_state_variable_attributes(mutator: &mut IrModelMutator) {
    // State variable visibility, computed from a subset of the attributes
    mutator.add_enum_type(
        "StateVariableVisibility",
        &["Public", "Private", "Internal"],
    );

    // State variable mutability, computed from a subset of the attributes.
    // NB. Even though most constant declarations are transformed into
    // `ConstantDefinition`, those with `public` visibility need to generate a
    // getter and thus we still need to represent them using a
    // `StateVariableDefinition`.
    mutator.add_enum_type(
        "StateVariableMutability",
        &["Mutable", "Constant", "Immutable", "Transient"],
    );

    mutator.remove_type("StateVariableAttributes");
    mutator.remove_type("StateVariableAttribute");

    mutator.add_sequence_type("StateVariableAttributes");
    mutator.add_sequence_field(
        "StateVariableAttributes",
        "visibility",
        "StateVariableVisibility",
        false,
    );
    mutator.add_sequence_field(
        "StateVariableAttributes",
        "mutability",
        "StateVariableMutability",
        false,
    );
    mutator.add_sequence_field(
        "StateVariableAttributes",
        "override_specifier",
        "OverridePaths",
        true,
    );

    mutator.add_sequence_field(
        "StateVariableDefinition",
        "attributes",
        "StateVariableAttributes",
        false,
    );
}

fn transmute_constant_state_variables(mutator: &mut IrModelMutator) {
    // State variables that are marked constant and are not public will be
    // transformed into `ConstantDefinition` (ie. the type used for top-level
    // constant definitions). Public constant state variables *cannot* be
    // transformed because they generate a getter, so it makes more sense to
    // keep them as `StateVariableDefinition`
    mutator.add_choice_variant("ContractMember", "ConstantDefinition");

    // Modify `ConstantDefinition` to accomodate for constant state variables
    mutator.add_sequence_field(
        "ConstantDefinition",
        "visibility",
        "StateVariableVisibility",
        true,
    );

    // ...and make the value optional because state variables may not define it
    // NOTE: this is not valid Solidity, but we still want to support the
    // representation until we have robust validation
    mutator.remove_sequence_field("ConstantDefinition", "value");
    mutator.add_sequence_field("ConstantDefinition", "value", "Expression", true);
}

fn collapse_redundant_node_types(mutator: &mut IrModelMutator) {
    // Collapse redundant node types
    mutator.collapse_sequence("ParametersDeclaration");
    mutator.collapse_sequence("ReturnsDeclaration");
    mutator.collapse_sequence("YulParametersDeclaration");
    mutator.collapse_sequence("YulReturnsDeclaration");
    mutator.collapse_sequence("ImportAlias");
    mutator.collapse_sequence("ElseBranch");
    mutator.collapse_sequence("UsingAlias");
    mutator.collapse_sequence("StateVariableDefinitionValue");
    mutator.collapse_sequence("OverridePathsDeclaration");
    mutator.collapse_sequence("VariableDeclarationValue");
    mutator.collapse_sequence("NamedArgumentGroup");

    // Collapse IndexAccessEnd manually (requires code in the transformer
    // implementation) because it's an optional containing an optional, and that
    // complicates automatic code generation in the transformer.
    mutator.remove_type("IndexAccessEnd");
    mutator.add_sequence_field("IndexAccessExpression", "end", "Expression", true);
    mutator.add_sequence_boolean("IndexAccessExpression", "is_slice");

    // Collapse the middle node in ArgumentsDeclaration
    mutator.remove_type("PositionalArgumentsDeclaration");
    mutator.remove_type("NamedArgumentsDeclaration");
    mutator.add_choice_variant("ArgumentsDeclaration", "PositionalArguments");
    mutator.add_choice_variant("ArgumentsDeclaration", "NamedArguments");
}

fn restrict_invocation_arguments(mutator: &mut IrModelMutator) {
    // Modifier invocations and base constructor calls only accept positional
    // arguments; named ones are rejected while lowering to the IR.
    for type_name in ["ModifierInvocation", "InheritanceType"] {
        mutator.remove_sequence_field(type_name, "arguments");
        mutator.add_sequence_field(type_name, "arguments", "PositionalArguments", true);
    }
}

fn simplify_string_literals(mutator: &mut IrModelMutator) {
    // Normalize StringLiteral kinds between Solidity and Yul.
    // Note: `PragmaStringLiteral` is rewritten in the IR into a structured strong type.
    mutator.normalize_terminal("YulStringLiteral", "StringLiteral");
    mutator.normalize_terminal("YulHexStringLiteral", "HexStringLiteral");
}

fn normalize_assembly_statement(mutator: &mut IrModelMutator) {
    // The dialect label and the flag list are both validated while lowering to
    // the IR, so neither needs to survive into it. `memory-safe` is the only
    // flag the language defines, so the whole list reduces to a single boolean;
    // this is the one place to revisit if more flags are ever added.
    mutator.remove_type("YulFlags");
    mutator.remove_type("YulFlagsDeclaration");
    mutator.remove_sequence_field("AssemblyStatement", "label");

    mutator.insert_sequence_boolean_before("AssemblyStatement", "is_memory_safe", "body");
}

fn normalize_experimental_feature(mutator: &mut IrModelMutator) {
    // Normalize string literals into a strongly-typed enum of known feature names:
    mutator.remove_type("ExperimentalFeature");
    mutator.add_enum_type(
        "ExperimentalFeature",
        &["ABIEncoderV2", "SMTChecker", "Solidity", "Unrecognized"],
    );
    mutator.add_sequence_field(
        "ExperimentalPragma",
        "feature",
        "ExperimentalFeature",
        false,
    );
}

fn normalize_abicoder_version(mutator: &mut IrModelMutator) {
    mutator.remove_type("AbicoderVersion");
    mutator.add_enum_type("AbicoderVersion", &["V1", "V2"]);
    mutator.add_sequence_field("AbicoderPragma", "version", "AbicoderVersion", false);
}

fn normalize_version_pragma(mutator: &mut IrModelMutator) {
    mutator.remove_type("VersionPragmaExpressionSets");
    mutator.remove_type("VersionPragmaExpressionSet");
    mutator.remove_type("VersionPragmaExpression");
    mutator.remove_type("VersionPragmaRange");
    mutator.remove_type("VersionPragmaTerm");
    mutator.remove_type("VersionPragmaSpecifier");
    mutator.remove_type("VersionPragmaComponents");
    mutator.remove_type("VersionPragmaComponent");
    mutator.remove_type("VersionPragmaOperator");

    mutator.add_enum_type(
        "VersionPragmaOperator",
        &[
            "Caret",
            "Tilde",
            "Equal",
            "LessThan",
            "LessThanEqual",
            "GreaterThan",
            "GreaterThanEqual",
        ],
    );

    mutator.add_external_type("usize");

    mutator.add_enum_type("VersionPragmaComponent", &["Wildcard", "Unrecognized"]);
    mutator.add_labelled_choice_variant("VersionPragmaComponent", "Number", "usize");
    mutator.add_collection_type("VersionPragmaSpecifier", "VersionPragmaComponent");

    mutator.add_sequence_type("VersionPragmaComparator");
    mutator.add_sequence_field(
        "VersionPragmaComparator",
        "operator",
        "VersionPragmaOperator",
        false,
    );
    mutator.add_sequence_field(
        "VersionPragmaComparator",
        "specifier",
        "VersionPragmaSpecifier",
        false,
    );

    mutator.add_collection_type("VersionPragmaExpressionSet", "VersionPragmaComparator");
    mutator.add_collection_type("VersionPragmaExpressionSets", "VersionPragmaExpressionSet");
    mutator.add_sequence_field(
        "VersionPragma",
        "sets",
        "VersionPragmaExpressionSets",
        false,
    );
}

fn normalize_yul_terminals(mutator: &mut IrModelMutator) {
    mutator.normalize_terminal("YulIdentifier", "Identifier");
    mutator.normalize_terminal("YulDecimalLiteral", "DecimalLiteral");
    mutator.normalize_terminal("YulHexLiteral", "HexLiteral");
    mutator.normalize_terminal("YulTrueKeyword", "TrueKeyword");
    mutator.normalize_terminal("YulFalseKeyword", "FalseKeyword");
}

fn simplify_imports(mutator: &mut IrModelMutator) {
    // Collapse `ImportDirective` which is only a container for the `ImportClause`
    mutator.collapse_sequence("ImportDirective");
    // Remove `NamedImport`, since it can be converted to the equivalent `PathImport`
    mutator.remove_type("NamedImport");
    // TODO: collapsing `ImportDirective` means that the `ImportClause` gets
    // lifted to the `SourceUnitMember` enum and its name is inconsistent with
    // the rest of the variants (eg. `PragmaDirective` or `UsingDirective`). We
    // want to either rename `ImportClause` to `ImportDirective` (this may lead
    // to confusion due to the difference against the CST) or find a new better
    // name.
}

fn simplify_parameters(mutator: &mut IrModelMutator) {
    // Replace `EventParameter` and `ErrorParameter` with `Parameter`. This
    // requires adding an `indexed` attribute (required for event parameters).
    mutator.add_sequence_field("Parameter", "indexed_keyword", "IndexedKeyword", true);

    mutator.remove_type("EventParametersDeclaration");
    mutator.remove_type("EventParameters");
    mutator.remove_type("EventParameter");
    mutator.add_sequence_field("EventDefinition", "parameters", "Parameters", false);

    mutator.remove_type("ErrorParametersDeclaration");
    mutator.remove_type("ErrorParameters");
    mutator.remove_type("ErrorParameter");
    mutator.add_sequence_field("ErrorDefinition", "parameters", "Parameters", false);
}

fn simplify_booleans(mutator: &mut IrModelMutator) {
    mutator.convert_optional_to_boolean("AddressType", "payable_keyword", "is_payable");
    mutator.convert_optional_to_boolean("ContractDefinition", "abstract_keyword", "is_abstract");
    mutator.convert_optional_to_boolean("EventDefinition", "anonymous_keyword", "is_anonymous");
    mutator.convert_optional_to_boolean("Parameter", "indexed_keyword", "is_indexed");
    mutator.convert_optional_to_boolean("UsingDirective", "global_keyword", "is_global");
}

fn simplify_mapping_type_parameters(mutator: &mut IrModelMutator) {
    // Replace `MappingKey` and `MappingValue` with regular `Parameter` types.
    // `MappingKeyType` is a subset of `TypeName` and can be removed as well.
    mutator.remove_type("MappingKeyType");
    mutator.remove_type("MappingKey");
    mutator.remove_type("MappingValue");

    mutator.add_sequence_field("MappingType", "key_type", "Parameter", false);
    mutator.add_sequence_field("MappingType", "value_type", "Parameter", false);
}

fn reshape_yul_switch_cases(mutator: &mut IrModelMutator) {
    // Tighten the shape of `YulSwitchStatement` so the IR can only represent a
    // well-formed switch: a list of value cases plus at most one `default` case.
    mutator.add_collection_type("YulValueCases", "YulValueCase");

    mutator.remove_sequence_field("YulSwitchStatement", "cases");
    mutator.add_sequence_field("YulSwitchStatement", "value_cases", "YulValueCases", false);
    mutator.add_sequence_field("YulSwitchStatement", "default_case", "YulDefaultCase", true);

    // Remove the collection before its item type: `remove_type` on the item
    // would otherwise cascade-drop `YulSwitchCases`, leaving the second call
    // with nothing to find.
    mutator.remove_type("YulSwitchCases");
    mutator.remove_type("YulSwitchCase");
}

fn remove_unused_types(mutator: &mut IrModelMutator) {
    // `OverrideSpecifier` was used both in function attributes and state
    // variable attributes, but it's no longer needed
    mutator.remove_type("OverrideSpecifier");
}

// Rename auto-generated operator fields like `expression_prefix_expression_operator`
// down to a uniform `operator` so consumers don't have to spell out the long
// generated name. The long names come from `add_precedence_expression`'s
// multi-operator branch, which formats `<base>_<expression>_Operator`.
fn rename_operator_fields(mutator: &mut IrModelMutator) {
    let renames: Vec<(model::Identifier, model::Identifier)> = mutator
        .sequences
        .iter()
        .flat_map(|(sequence_id, sequence)| {
            sequence
                .fields
                .iter()
                .filter(|field| {
                    let label = field.label.as_str();
                    label.ends_with("_operator")
                })
                .map(move |field| (sequence_id.clone(), field.label.clone()))
        })
        .collect();

    for (sequence_id, old_label) in renames {
        mutator.rename_sequence_field(sequence_id.as_str(), old_label.as_str(), "operator");
    }
}

// Rename auto-generated operator choice types from `Expression_<X>_Operator`
// down to the more idiomatic `<X>Operator`. The long names come from
// `add_precedence_expression`'s multi-operator branch (see ir/model.rs), which
// formats `<base>_<expression>_Operator`.
fn rename_operator_choice_types(mutator: &mut IrModelMutator) {
    let renames: Vec<(String, String)> = mutator
        .choices
        .keys()
        .filter_map(|name| {
            let middle = name
                .as_str()
                .strip_prefix("Expression_")?
                .strip_suffix("_Operator")?;
            Some((name.as_str().to_owned(), format!("{middle}Operator")))
        })
        .collect();

    for (old_name, new_name) in renames {
        mutator.rename_choice_type(&old_name, &new_name);
    }
}

// Removes terminals that are no longer referenced by any sequence field,
// choice variant, or collection item. Useful as a final cleanup after
// mutations like `remove_redundant_terminal_nodes` strip otherwise-unique
// terminals from sequence fields.
fn remove_unreferenced_terminals(mutator: &mut IrModelMutator) {
    let mut referenced: BTreeSet<model::Identifier> = BTreeSet::new();
    let mut add_reference = |node_type: &NodeType| {
        if node_type.is_terminal() {
            referenced.insert(node_type.as_identifier().clone());
        }
    };

    for sequence in mutator.sequences.values() {
        for field in &sequence.fields {
            add_reference(&field.target_type);
        }
    }
    for choice in mutator.choices.values() {
        for variant in &choice.variants {
            add_reference(&variant.target);
        }
    }
    for collection in mutator.collections.values() {
        add_reference(&collection.target_item_type);
    }
    // Targets of collapsed/normalized constructs are referenced by the
    // builder even when no live field/variant points at them directly.
    for collapsed in mutator.collapsed_sequences.values() {
        add_reference(&collapsed.target_type);
    }
    for collapsed in mutator.collapsed_choices.values() {
        add_reference(&collapsed.target);
    }
    for normalized in mutator.normalized_terminals.values() {
        referenced.insert(normalized.target.clone());
    }

    mutator.terminals.retain(|id, _| referenced.contains(id));
}
