use indexmap::IndexSet;
use language_v2_definition::model::{
    BuiltInArity, BuiltInDefinition, EvmTargetSpecifier, Language, ReservedName, VersionSpecifier,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct BuiltInContextModel {
    pub name: String,
    pub internal_parameters: Vec<String>,
    pub scopes: Vec<BuiltInScopeModel>,
    pub reserved_names: Vec<ReservedName>,
}

#[derive(Serialize)]
pub struct BuiltInScopeModel {
    pub name: String,
    pub internal_parameter: Option<String>,
    pub definitions: Vec<BuiltInDefinitionModel>,
}

/// Which variant of [`BuiltInDefinition`] a definition is.
#[derive(Serialize)]
pub enum BuiltInKind {
    Function,
    Symbol,
}

#[derive(Serialize)]
pub struct BuiltInDefinitionModel {
    pub kind: BuiltInKind,
    pub name: String,
    pub symbol: String,
    pub enabled: VersionSpecifier,
    pub evm_enabled: EvmTargetSpecifier,
    pub internal_parameter: Option<String>,
    pub arity: Option<BuiltInArity>,
}

pub fn build_built_ins_model(language: &Language) -> Vec<BuiltInContextModel> {
    language
        .built_ins
        .iter()
        .map(|context| {
            let scopes: Vec<_> = context
                .scopes
                .iter()
                .map(|scope| {
                    let name = scope.name.to_string();
                    let definitions: Vec<_> = scope
                        .definitions
                        .iter()
                        .map(build_definition_model)
                        .collect();

                    BuiltInScopeModel {
                        internal_parameter: scope_internal_parameter(&name, &definitions),
                        name,
                        definitions,
                    }
                })
                .collect();

            BuiltInContextModel {
                name: context.name.to_string(),
                internal_parameters: scopes
                    .iter()
                    .filter_map(|scope| scope.internal_parameter.clone())
                    .collect::<IndexSet<_>>()
                    .into_iter()
                    .collect(),
                scopes,
                reserved_names: context.reserved_names.clone().unwrap_or_default(),
            }
        })
        .collect()
}

/// The model of `definition`, which has an arity only if it is a function.
fn build_definition_model(definition: &BuiltInDefinition) -> BuiltInDefinitionModel {
    match definition {
        BuiltInDefinition::BuiltInFunction { item } => BuiltInDefinitionModel {
            kind: BuiltInKind::Function,
            name: item.name.to_string(),
            symbol: item.symbol.clone(),
            enabled: item.enabled.clone().unwrap_or_default(),
            evm_enabled: item.evm_enabled.clone().unwrap_or_default(),
            internal_parameter: item.internal_parameter.as_ref().map(|x| x.value.clone()),
            arity: Some(item.arity.clone()),
        },
        BuiltInDefinition::BuiltInSymbol { item } => BuiltInDefinitionModel {
            kind: BuiltInKind::Symbol,
            name: item.name.to_string(),
            symbol: item.symbol.clone(),
            enabled: item.enabled.clone().unwrap_or_default(),
            evm_enabled: item.evm_enabled.clone().unwrap_or_default(),
            internal_parameter: item.internal_parameter.as_ref().map(|x| x.value.clone()),
            arity: None,
        },
    }
}

/// The type of the internal parameter shared by the `definitions` of the scope
/// `name` that have one.
///
/// # Panics
///
/// If two definitions have parameters of different types: the lookup generated
/// for the scope takes a single one.
fn scope_internal_parameter(name: &str, definitions: &[BuiltInDefinitionModel]) -> Option<String> {
    let mut parameters = definitions
        .iter()
        .filter_map(|definition| definition.internal_parameter.as_ref());

    let first = parameters.next()?;
    assert!(
        parameters.all(|parameter| parameter == first),
        "Built-in scope '{name}' mixes internal parameters of different types.",
    );
    Some(first.clone())
}
