use std::fmt::Debug;
use std::rc::Rc;

use indexmap::IndexMap;
use inflector::Inflector;
use semver::Version;

use crate::compiler::analysis::Analysis;
use crate::internals::Spanned;
use crate::model::{
    Identifier, SpannedBuiltInContext, SpannedBuiltInDefinition, SpannedBuiltInFunction,
    SpannedBuiltInScope, SpannedBuiltInSymbol, SpannedEnumItem, SpannedEnumVariant,
    SpannedEvmTargetSpecifier, SpannedField, SpannedFragmentItem, SpannedItem, SpannedKeywordItem,
    SpannedPrecedenceExpression, SpannedPrecedenceItem, SpannedPrecedenceOperator,
    SpannedPrimaryExpression, SpannedRepeatedItem, SpannedReservedName, SpannedSeparatedItem,
    SpannedStructItem, SpannedTokenItem, SpannedVersionSpecifier,
};

pub(crate) fn run(analysis: &mut Analysis) {
    let language = Rc::clone(&analysis.language);

    for evm_target in &language.evm_targets {
        check_evm_target_definition(analysis, evm_target);
    }

    for item in language.items() {
        check_item(analysis, item);
    }

    for built_in_context in &language.built_ins {
        check_built_in_context(analysis, built_in_context);
    }
}

fn check_evm_target_definition(analysis: &mut Analysis, evm_target: &Spanned<Identifier>) {
    let actual = evm_target.as_str();
    let expected = actual.to_pascal_case();

    if actual != expected.as_str() {
        analysis.errors.add(
            evm_target,
            &EvmTargetErrors::IncorrectCase(evm_target, expected),
        );
    }
}

fn check_item(analysis: &mut Analysis, item: &SpannedItem) {
    match item {
        SpannedItem::Struct { item } => {
            check_struct(analysis, item);
        }
        SpannedItem::Enum { item } => {
            check_enum(analysis, item);
        }
        SpannedItem::Repeated { item } => {
            check_repeated(analysis, item);
        }
        SpannedItem::Separated { item } => {
            check_separated(analysis, item);
        }
        SpannedItem::Precedence { item } => {
            check_precedence(analysis, item);
        }
        SpannedItem::Trivia { item: _ } => {
            // Unversioned
        }
        SpannedItem::Keyword { item } => {
            check_keyword(analysis, item);
        }
        SpannedItem::Token { item } => {
            check_token(analysis, item);
        }
        SpannedItem::Fragment { item } => {
            check_fragment(analysis, item);
        }
    }
}

fn check_struct(analysis: &mut Analysis, item: &SpannedStructItem) {
    let SpannedStructItem {
        name: _,
        documentable: _,
        enabled,
        switch_lexical_context: _,
        fields,
        parser_options: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
    check_fields(analysis, fields);
}

fn check_enum(analysis: &mut Analysis, item: &SpannedEnumItem) {
    let SpannedEnumItem {
        name: _,
        enabled,
        variants,
        parser_options: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());

    for variant in variants {
        let SpannedEnumVariant {
            reference: _,
            enabled,
        } = variant;

        check_version_specifier(analysis, enabled.as_ref());
    }
}

fn check_repeated(analysis: &mut Analysis, item: &SpannedRepeatedItem) {
    let SpannedRepeatedItem {
        name: _,
        reference: _,
        allow_empty: _,
        enabled,
        parser_options: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
}

fn check_separated(analysis: &mut Analysis, item: &SpannedSeparatedItem) {
    let SpannedSeparatedItem {
        name: _,
        reference: _,
        separator: _,
        allow_empty: _,
        enabled,
        parser_options: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
}

fn check_precedence(analysis: &mut Analysis, item: &SpannedPrecedenceItem) {
    let SpannedPrecedenceItem {
        name: _,
        enabled,
        precedence_expressions,
        primary_expressions,
        parser_options: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());

    for precedence_expression in precedence_expressions {
        let SpannedPrecedenceExpression { name: _, operators } = precedence_expression.as_ref();

        for operator in operators {
            let SpannedPrecedenceOperator {
                model: _,
                enabled,
                fields,
            } = operator;

            check_version_specifier(analysis, enabled.as_ref());
            check_fields(analysis, fields);
        }
    }

    for primary_expression in primary_expressions {
        let SpannedPrimaryExpression {
            reference: _,
            enabled,
        } = primary_expression;

        check_version_specifier(analysis, enabled.as_ref());
    }
}

fn check_fields(analysis: &mut Analysis, fields: &IndexMap<Spanned<Identifier>, SpannedField>) {
    for field in fields.values() {
        match field {
            SpannedField::Required { reference: _ } => {}
            SpannedField::Optional {
                reference: _,
                enabled,
            } => {
                check_version_specifier(analysis, enabled.as_ref());
            }
        }
    }
}

fn check_keyword(analysis: &mut Analysis, item: &SpannedKeywordItem) {
    let SpannedKeywordItem {
        name: _,
        enabled,
        reserved,
        scanner: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
    check_version_specifier(analysis, reserved.as_ref());
}

fn check_token(analysis: &mut Analysis, item: &SpannedTokenItem) {
    let SpannedTokenItem {
        name: _,
        enabled,
        definitions: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
}

fn check_fragment(analysis: &mut Analysis, item: &SpannedFragmentItem) {
    let SpannedFragmentItem {
        name: _,
        enabled,
        scanner: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
}

fn check_built_in_context(analysis: &mut Analysis, context: &SpannedBuiltInContext) {
    let SpannedBuiltInContext {
        name: _,
        scopes,
        reserved_names,
    } = context;

    for scope in scopes {
        check_built_in_scope(analysis, scope);
    }

    for reserved_name in reserved_names.iter().flatten() {
        check_reserved_name(analysis, reserved_name);
    }
}

fn check_reserved_name(analysis: &mut Analysis, reserved_name: &SpannedReservedName) {
    let SpannedReservedName {
        symbol: _,
        enabled,
        evm_enabled,
    } = reserved_name;

    if let Some(enabled) = enabled
        && matches!(**enabled, SpannedVersionSpecifier::Never)
    {
        analysis
            .errors
            .add(enabled, &ReservedNameErrors::NeverReserved);
    }

    check_version_specifier(analysis, enabled.as_ref());
    check_evm_target_specifier(analysis, evm_enabled.as_ref());
}

fn check_built_in_scope(analysis: &mut Analysis, scope: &SpannedBuiltInScope) {
    let SpannedBuiltInScope {
        name: _,
        definitions,
    } = scope;

    for definition in definitions {
        check_built_in_definition(analysis, definition);
    }
}

fn check_built_in_definition(analysis: &mut Analysis, definition: &SpannedBuiltInDefinition) {
    match definition {
        SpannedBuiltInDefinition::BuiltInFunction { item } => {
            check_built_in_function(analysis, item);
        }
        SpannedBuiltInDefinition::BuiltInSymbol { item } => {
            check_built_in_symbol(analysis, item);
        }
    }
}

fn check_built_in_function(analysis: &mut Analysis, item: &SpannedBuiltInFunction) {
    let SpannedBuiltInFunction {
        name: _,
        symbol: _,
        enabled,
        evm_enabled,
        internal_parameter: _,
        arity: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
    check_evm_target_specifier(analysis, evm_enabled.as_ref());
}

fn check_built_in_symbol(analysis: &mut Analysis, item: &SpannedBuiltInSymbol) {
    let SpannedBuiltInSymbol {
        name: _,
        symbol: _,
        enabled,
        evm_enabled,
        internal_parameter: _,
    } = item;

    check_version_specifier(analysis, enabled.as_ref());
    check_evm_target_specifier(analysis, evm_enabled.as_ref());
}

fn check_version_specifier(
    analysis: &mut Analysis,
    specifier: Option<&Spanned<SpannedVersionSpecifier>>,
) {
    let Some(specifier) = specifier else {
        return;
    };

    let first_version = analysis.language.versions.first().unwrap().clone();

    match &**specifier {
        SpannedVersionSpecifier::Always => {
            analysis
                .errors
                .add(specifier, &VersionErrors::RedundantAlways);
        }
        SpannedVersionSpecifier::Never => {}
        SpannedVersionSpecifier::From { from } => {
            check_version(analysis, from);

            if *from == first_version {
                analysis
                    .errors
                    .add(from, &VersionErrors::RedundantFrom(from));
            }
        }
        SpannedVersionSpecifier::Till { till } => {
            check_version(analysis, till);

            if *till == first_version {
                analysis
                    .errors
                    .add(till, &VersionErrors::RedundantTill(till));
            }
        }
        SpannedVersionSpecifier::Range { from, till } => {
            if from >= till {
                analysis
                    .errors
                    .add(from, &VersionErrors::UnorderedVersionPair(from, till));
                return;
            }

            check_version(analysis, from);
            check_version(analysis, till);

            if *from == first_version {
                analysis
                    .errors
                    .add(from, &VersionErrors::RedundantRangeFrom(from));
            }
        }
    }
}

fn check_version(analysis: &mut Analysis, version: &Spanned<Version>) {
    if !analysis.language.versions.contains(version) {
        analysis
            .errors
            .add(version, &VersionErrors::VersionNotFound(version));
    }
}

fn check_evm_target_specifier(
    analysis: &mut Analysis,
    specifier: Option<&Spanned<SpannedEvmTargetSpecifier>>,
) {
    let Some(specifier) = specifier else {
        return;
    };

    let first_evm_target = analysis.language.evm_targets.first().unwrap().clone();

    match &**specifier {
        SpannedEvmTargetSpecifier::Always => {
            analysis
                .errors
                .add(specifier, &EvmTargetErrors::RedundantAlways);
        }
        SpannedEvmTargetSpecifier::From { from } => {
            check_evm_target(analysis, from);

            if *from == first_evm_target {
                analysis
                    .errors
                    .add(from, &EvmTargetErrors::RedundantFrom(from));
            }
        }
        SpannedEvmTargetSpecifier::Till { till } => {
            check_evm_target(analysis, till);

            if *till == first_evm_target {
                analysis
                    .errors
                    .add(till, &EvmTargetErrors::RedundantTill(till));
            }
        }
        SpannedEvmTargetSpecifier::Range { from, till } => {
            if let (Some(from_index), Some(till_index)) = (
                analysis.language.evm_targets.get_index_of(from),
                analysis.language.evm_targets.get_index_of(till),
            ) && from_index >= till_index
            {
                analysis
                    .errors
                    .add(from, &EvmTargetErrors::UnorderedEvmTargetPair(from, till));
                return;
            }

            check_evm_target(analysis, from);
            check_evm_target(analysis, till);

            if *from == first_evm_target {
                analysis
                    .errors
                    .add(from, &EvmTargetErrors::RedundantRangeFrom(from));
            }
        }
    }
}

fn check_evm_target(analysis: &mut Analysis, evm_target: &Spanned<Identifier>) {
    if !analysis.language.evm_targets.contains(evm_target) {
        analysis
            .errors
            .add(evm_target, &EvmTargetErrors::EvmTargetNotFound(evm_target));
    }
}

#[derive(thiserror::Error, Debug)]
enum VersionErrors<'err> {
    #[error("Version '{0}' does not exist in the language definition.")]
    VersionNotFound(&'err Version),
    #[error("Version '{0}' must be less than corresponding version '{1}'.")]
    UnorderedVersionPair(&'err Version, &'err Version),
    #[error(
        "Explicit 'Always' is redundant, since it is the default when 'enabled' is not specified."
    )]
    RedundantAlways,
    #[error(
        "'From' with the first supported version '{0}' is equivalent to 'Always', and can be removed."
    )]
    RedundantFrom(&'err Version),
    #[error("'Till' with the first supported version '{0}' is equivalent to 'Never'.")]
    RedundantTill(&'err Version),
    #[error("'Range' starting from the first supported version '{0}' can be simplified to 'Till'.")]
    RedundantRangeFrom(&'err Version),
}

#[derive(thiserror::Error, Debug)]
enum EvmTargetErrors<'err> {
    #[error("EVM target '{0}' does not exist in the language definition.")]
    EvmTargetNotFound(&'err Identifier),
    #[error("EVM target '{0}' must use PascalCase spelling ('{1}').")]
    IncorrectCase(&'err Identifier, String),
    #[error("EVM target '{0}' must precede corresponding EVM target '{1}'.")]
    UnorderedEvmTargetPair(&'err Identifier, &'err Identifier),
    #[error(
        "Explicit 'Always' is redundant, since it is the default when 'evm_enabled' is not specified."
    )]
    RedundantAlways,
    #[error(
        "'From' with the first supported EVM target '{0}' is equivalent to 'Always', and can be removed."
    )]
    RedundantFrom(&'err Identifier),
    #[error(
        "'Till' with the first supported EVM target '{0}' produces an empty range, disabling the built-in on every EVM target."
    )]
    RedundantTill(&'err Identifier),
    #[error(
        "'Range' starting from the first supported EVM target '{0}' can be simplified to 'Till'."
    )]
    RedundantRangeFrom(&'err Identifier),
}

#[derive(thiserror::Error, Debug)]
enum ReservedNameErrors {
    #[error("'Never' reserves the name in no version: remove the entry instead.")]
    NeverReserved,
}
