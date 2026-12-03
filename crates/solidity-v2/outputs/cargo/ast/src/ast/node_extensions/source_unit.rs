use slang_solidity_v2_common::files::FileId;

use super::super::{ContractDefinition, SourceUnitMember, SourceUnitStruct};

impl<'a> SourceUnitStruct<'a> {
    pub fn file_id(&self) -> &'a FileId {
        self.semantic().file_id_from_node_id(self.ir_node().id())
    }

    pub fn contracts(&self) -> Vec<ContractDefinition<'a>> {
        self.members()
            .iter()
            .filter_map(|member| {
                if let SourceUnitMember::ContractDefinition(contract) = member {
                    Some(contract)
                } else {
                    None
                }
            })
            .collect()
    }
}
