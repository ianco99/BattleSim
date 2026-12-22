use rules::attacks::{AttackCost, AttackDefinition};
use rules::combatants::StatBlock;
use rules::effects::Effect;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AttackSheet {
    pub attack_index: usize,
    pub name: String,
    pub is_ranged: bool,
    pub is_bonus_action: bool,
    pub range: String,
    pub normal_distance_in_feet: u32,
    pub longest_distance_in_feet: u32,
    pub attack_bonus: i64,
    pub effects: String,
}

impl AttackSheet {
    pub fn all_of(stat_block: &StatBlock) -> Vec<AttackSheet> {
        let mut attack_sheets: Vec<AttackSheet> = Vec::new();
        for (attack_index, attack) in stat_block.attacks.iter().enumerate() {
            attack_sheets.push(AttackSheet::create(attack_index, attack, stat_block));
        }
        attack_sheets
    }

    fn create(
        attack_index: usize,
        attack: &AttackDefinition,
        stat_block: &StatBlock,
    ) -> AttackSheet {
        AttackSheet {
            attack_index,
            name: attack.name.clone(),
            is_ranged: attack.range.is_ranged(),
            is_bonus_action: attack.cost != AttackCost::Action,
            range: attack.range.to_string(),
            normal_distance_in_feet: attack.range.normal_distance_in_feet(),
            longest_distance_in_feet: attack.range.longest_distance_in_feet(),
            attack_bonus: attack
                .attack_bonus
                .value(&stat_block.ability_scores, stat_block.proficiency_bonus),
            effects: Effect::describe_all(&attack.hit_effects),
        }
    }
}
