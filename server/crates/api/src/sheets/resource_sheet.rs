use rules::combatants::StatBlock;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ResourceSheet {
    pub name: String,
    pub maximum: u32,
}

impl ResourceSheet {
    pub fn all_of(stat_block: &StatBlock) -> Vec<ResourceSheet> {
        let mut resource_sheets: Vec<ResourceSheet> = Vec::new();
        for resource in &stat_block.resources {
            resource_sheets.push(ResourceSheet {
                name: resource.name.clone(),
                maximum: resource.maximum,
            });
        }
        resource_sheets
    }
}
