use rules::combatants::{Ability, StatBlock};
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AbilitySheet {
    pub ability: Ability,
    pub score: u32,
    pub modifier: i64,
    pub saving_throw_bonus: i64,
    pub is_proficient: bool,
}

impl AbilitySheet {
    pub fn all_of(stat_block: &StatBlock) -> Vec<AbilitySheet> {
        let mut ability_sheets: Vec<AbilitySheet> = Vec::new();
        for ability in Ability::ALL {
            let modifier: i64 = stat_block.ability_scores.modifier(ability);
            let is_proficient: bool = stat_block.saving_throw_proficiencies.contains(&ability);
            let proficiency_bonus: i64 = if is_proficient {
                i64::from(stat_block.proficiency_bonus)
            } else {
                0
            };
            ability_sheets.push(AbilitySheet {
                ability,
                score: stat_block.ability_scores.score(ability),
                modifier,
                saving_throw_bonus: modifier + proficiency_bonus,
                is_proficient,
            });
        }
        ability_sheets
    }
}
