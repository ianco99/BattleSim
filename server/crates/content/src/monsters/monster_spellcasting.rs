use rules::combatants::{Ability, ResourcePool};
use rules::spells::{InnateCasting, Spell, SpellSlots, Spellcasting};
use serde::{Deserialize, Serialize};

use crate::ContentLibrary;
use crate::monsters::InnateCastingDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct MonsterSpellcasting {
    pub ability: Ability,
    pub caster_level: u32,
    #[serde(default)]
    pub spell_slots: Vec<u32>,
    #[serde(default)]
    pub spell_ids: Vec<String>,
    #[serde(default)]
    pub innate_castings: Vec<InnateCastingDefinition>,
}

impl MonsterSpellcasting {
    pub fn mentioned_spell_ids(&self) -> Vec<&str> {
        let mut mentioned_spell_ids: Vec<&str> = Vec::new();
        for spell_id in &self.spell_ids {
            mentioned_spell_ids.push(spell_id);
        }
        for innate_casting in &self.innate_castings {
            mentioned_spell_ids.push(&innate_casting.spell_id);
        }
        mentioned_spell_ids
    }

    pub fn create_spellcasting(&self, library: &ContentLibrary) -> Spellcasting {
        let mut spells: Vec<Spell> = Vec::new();
        for spell_id in self.mentioned_spell_ids() {
            if let Some(spell) = library.find_spell(spell_id) {
                spells.push(spell.create_spell());
            }
        }
        let mut innate_castings: Vec<InnateCasting> = Vec::new();
        for innate_casting in &self.innate_castings {
            if let Some(spell) = library.find_spell(&innate_casting.spell_id) {
                innate_castings.push(innate_casting.create_innate_casting(spell));
            }
        }
        Spellcasting {
            ability: self.ability,
            caster_level: self.caster_level,
            spell_slots: SpellSlots::from_first_level(&self.spell_slots),
            spells,
            innate_castings,
        }
    }

    pub fn create_resource_pools(&self, library: &ContentLibrary) -> Vec<ResourcePool> {
        let mut resource_pools: Vec<ResourcePool> = Vec::new();
        for innate_casting in &self.innate_castings {
            if let Some(spell) = library.find_spell(&innate_casting.spell_id)
                && let Some(resource_pool) = innate_casting.create_resource_pool(spell)
            {
                resource_pools.push(resource_pool);
            }
        }
        resource_pools
    }
}
