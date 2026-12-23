use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::actions::{BasicAction, SpecialActionDefinition};
use crate::attacks::{AttackDefinition, DamageAffinities, Multiattack};
use crate::combatants::{
    Ability, AbilityScores, CreatureSize, CreatureTrait, CreatureType, MovementKind, ResourcePool,
    SkillProficiency, SpecialSpeed,
};
use crate::conditions::ConditionKind;
use crate::spells::{SpellSlots, Spellcasting};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatBlock {
    pub name: String,
    pub size: CreatureSize,
    pub creature_type: CreatureType,
    pub ability_scores: AbilityScores,
    pub proficiency_bonus: u32,
    pub saving_throw_proficiencies: Vec<Ability>,
    pub skill_proficiencies: Vec<SkillProficiency>,
    pub armor_class: u32,
    pub is_wearing_armor: bool,
    pub initiative_bonus: Option<i64>,
    pub maximum_hit_points: u32,
    pub speed_in_feet: u32,
    pub special_speeds: Vec<SpecialSpeed>,
    pub damage_affinities: DamageAffinities,
    pub condition_immunities: Vec<ConditionKind>,
    pub is_immune_to_exhaustion: bool,
    pub can_make_death_saving_throws: bool,
    pub traits: Vec<CreatureTrait>,
    pub resources: Vec<ResourcePool>,
    pub bonus_action_options: Vec<BasicAction>,
    pub attacks: Vec<AttackDefinition>,
    pub multiattack: Multiattack,
    pub special_actions: Vec<SpecialActionDefinition>,
    pub spellcasting: Option<Spellcasting>,
}

impl StatBlock {
    pub fn has_legendary_actions(&self) -> bool {
        for special_action in &self.special_actions {
            if special_action.is_legendary() {
                return true;
            }
        }
        false
    }

    pub fn usual_speed_in_feet(&self) -> u32 {
        let mut usual_speed_in_feet: u32 = self.speed_in_feet;
        let mut fastest_speed_in_feet: u32 = self.speed_in_feet;
        for special_speed in &self.special_speeds {
            if special_speed.movement_kind == MovementKind::Flying {
                usual_speed_in_feet = usual_speed_in_feet.max(special_speed.in_feet);
            }
            fastest_speed_in_feet = fastest_speed_in_feet.max(special_speed.in_feet);
        }
        if usual_speed_in_feet == 0 {
            return fastest_speed_in_feet;
        }
        usual_speed_in_feet
    }

    pub fn all_spell_slots(&self) -> SpellSlots {
        match &self.spellcasting {
            Some(spellcasting) => spellcasting.spell_slots.clone(),
            None => SpellSlots::default(),
        }
    }

    pub fn all_resource_counts(&self) -> BTreeMap<String, u32> {
        let mut resource_counts_by_name: BTreeMap<String, u32> = BTreeMap::new();
        for resource in &self.resources {
            resource_counts_by_name.insert(resource.name.clone(), resource.maximum);
        }
        resource_counts_by_name
    }

    pub(crate) fn set_usual_speed(&mut self, speed_in_feet: u32) {
        self.speed_in_feet = speed_in_feet;
        for special_speed in &mut self.special_speeds {
            if special_speed.movement_kind == MovementKind::Flying {
                special_speed.in_feet = speed_in_feet;
            }
        }
    }
}
