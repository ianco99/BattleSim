use rules::combatants::{Ability, Combatant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HitChance {
    twentieths: i64,
}

impl HitChance {
    pub const CERTAIN: HitChance = HitChance {
        twentieths: HitChance::SIDES_OF_THE_DIE,
    };
    const SIDES_OF_THE_DIE: i64 = 20;
    const LOWEST: i64 = 1;
    const HIGHEST: i64 = 19;

    pub fn of_attack(attack_bonus: i64, armor_class: u32) -> HitChance {
        HitChance::clamped(HitChance::SIDES_OF_THE_DIE + 1 + attack_bonus - i64::from(armor_class))
    }

    pub fn of_failed_save(
        target: &Combatant,
        ability: Ability,
        difficulty_class: u32,
    ) -> HitChance {
        HitChance::clamped(i64::from(difficulty_class) - target.saving_throw_bonus(ability) - 1)
    }

    pub fn with_disadvantage(self) -> HitChance {
        HitChance::clamped(self.twentieths * self.twentieths / HitChance::SIDES_OF_THE_DIE)
    }

    pub fn counting_half_on_a_miss(self) -> HitChance {
        HitChance {
            twentieths: (self.twentieths + HitChance::SIDES_OF_THE_DIE) / 2,
        }
    }

    pub fn applied_to(self, points: i64) -> i64 {
        points * self.twentieths
    }

    fn clamped(twentieths: i64) -> HitChance {
        HitChance {
            twentieths: twentieths.clamp(HitChance::LOWEST, HitChance::HIGHEST),
        }
    }
}
