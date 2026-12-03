use language_v2_definition::model::{
    EvmTargetSpecifier, Language, ReservedName, VersionSpecifier, YulArity,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct BuiltInContextModel {
    pub name: String,
    pub scopes: Vec<BuiltInScopeModel>,
    pub reserved_names: Vec<ReservedName>,
}

#[derive(Serialize)]
pub struct BuiltInScopeModel {
    pub name: String,
    pub definitions: Vec<BuiltInDefinitionModel>,
}

#[derive(Serialize)]
pub struct BuiltInDefinitionModel {
    pub name: String,
    pub spelling: String,
    pub enabled: VersionSpecifier,
    pub evm_enabled: EvmTargetSpecifier,
    pub internal_parameter: Option<String>,
    pub yul_arity: Option<YulArity>,
}

pub fn build_built_ins_model(language: &Language) -> Vec<BuiltInContextModel> {
    language
        .built_ins
        .iter()
        .map(|context| BuiltInContextModel {
            name: context.name.to_string(),
            scopes: context
                .scopes
                .iter()
                .map(|scope| BuiltInScopeModel {
                    name: scope.name.to_string(),
                    definitions: scope
                        .definitions
                        .iter()
                        .map(|def| BuiltInDefinitionModel {
                            name: def.name.to_string(),
                            spelling: def.spelling.clone(),
                            enabled: def.enabled.clone().unwrap_or_default(),
                            evm_enabled: def.evm_enabled.clone().unwrap_or_default(),
                            internal_parameter: def
                                .internal_parameter
                                .as_ref()
                                .map(|x| x.value.clone()),
                            yul_arity: def.yul_arity.clone(),
                        })
                        .collect(),
                })
                .collect(),
            reserved_names: context.reserved_names.clone().unwrap_or_default(),
        })
        .collect()
}
