use serde::{Deserialize, Serialize};

use crate::combatants::Ability;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct AbilityScores {
    pub strength: u32,
    pub dexterity: u32,
    pub constitution: u32,
    pub intelligence: u32,
    pub wisdom: u32,
    pub charisma: u32,
}

impl AbilityScores {
    pub const LOWEST_SCORE: u32 = 1;
    pub const HIGHEST_SCORE: u32 = 30;
    const AVERAGE_SCORE: i64 = 10;
    const SCORE_POINTS_PER_MODIFIER_POINT: i64 = 2;

    pub fn score(&self, ability: Ability) -> u32 {
        match ability {
            Ability::Strength => self.strength,
            Ability::Dexterity => self.dexterity,
            Ability::Constitution => self.constitution,
            Ability::Intelligence => self.intelligence,
            Ability::Wisdom => self.wisdom,
            Ability::Charisma => self.charisma,
        }
    }

    pub fn increased(&self, ability: Ability, amount: u32) -> AbilityScores {
        let mut increased_scores: AbilityScores = *self;
        let score: &mut u32 = match ability {
            Ability::Strength => &mut increased_scores.strength,
            Ability::Dexterity => &mut increased_scores.dexterity,
            Ability::Constitution => &mut increased_scores.constitution,
            Ability::Intelligence => &mut increased_scores.intelligence,
            Ability::Wisdom => &mut increased_scores.wisdom,
            Ability::Charisma => &mut increased_scores.charisma,
        };
        *score = score.saturating_add(amount);
        increased_scores
    }

    pub fn modifier(&self, ability: Ability) -> i64 {
        let distance_from_average: i64 =
            i64::from(self.score(ability)) - AbilityScores::AVERAGE_SCORE;
        distance_from_average.div_euclid(AbilityScores::SCORE_POINTS_PER_MODIFIER_POINT)
    }
}
