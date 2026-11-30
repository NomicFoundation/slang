use super::super::{ContractDefinition, Definition, InterfaceDefinition};

#[derive(Clone, Copy)]
pub enum ContractBase<'a> {
    Contract(ContractDefinition<'a>),
    Interface(InterfaceDefinition<'a>),
}

impl<'a> ContractBase<'a> {
    pub(crate) fn from_definition(definition: &Definition<'a>) -> Option<Self> {
        match definition {
            Definition::Contract(contract) => Some(Self::Contract(*contract)),
            Definition::Interface(interface) => Some(Self::Interface(*interface)),
            _ => None,
        }
    }
}
