use rules::actions::ResourceCost;
use rules::combatants::ResourcePool;
use rules::spells::InnateCasting;
use serde::{Deserialize, Serialize};

use crate::spells::SpellDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct InnateCastingDefinition {
    pub spell_id: String,
    #[serde(default)]
    pub casting_level: Option<u32>,
    #[serde(default)]
    pub daily_uses: Option<u32>,
}

impl InnateCastingDefinition {
    pub fn create_innate_casting(&self, spell: &SpellDefinition) -> InnateCasting {
        InnateCasting {
            spell_id: self.spell_id.clone(),
            casting_level: self.casting_level.unwrap_or(spell.level),
            resource_cost: self.daily_uses.map(|_| ResourceCost {
                resource: spell.display_name.clone(),
                amount: 1,
            }),
        }
    }

    pub fn create_resource_pool(&self, spell: &SpellDefinition) -> Option<ResourcePool> {
        Some(ResourcePool {
            name: spell.display_name.clone(),
            maximum: self.daily_uses?,
            is_regained_each_turn: false,
        })
    }
}
