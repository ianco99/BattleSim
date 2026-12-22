use crate::actions::CastingTime;
use crate::combatants::Combatant;
use crate::conditions::Exhaustion;
use crate::rulesets::{Edition, Ruleset};
use crate::spells::SpellCastThisTurn;

pub struct Srd51Ruleset;

impl Srd51Ruleset {
    const LOWEST_CONCENTRATION_DIFFICULTY_CLASS: u32 = 10;
    const EXHAUSTED_ABILITY_CHECKS_LEVEL: u32 = 1;
    const EXHAUSTED_HALF_SPEED_LEVEL: u32 = 2;
    const EXHAUSTED_ATTACKS_AND_SAVING_THROWS_LEVEL: u32 = 3;
    const EXHAUSTED_HALF_HIT_POINTS_LEVEL: u32 = 4;
    const EXHAUSTED_NO_SPEED_LEVEL: u32 = 5;
}

impl Ruleset for Srd51Ruleset {
    fn edition(&self) -> Edition {
        Edition::Srd51
    }

    fn is_ally_space_difficult_terrain(&self) -> bool {
        true
    }

    fn can_move_through_incapacitated_enemies(&self) -> bool {
        false
    }

    fn is_movement_hindered_by_tiny_creatures(&self) -> bool {
        true
    }

    fn can_drop_prone_without_speed(&self) -> bool {
        true
    }

    fn can_move_while_stunned(&self) -> bool {
        false
    }

    fn is_grappled_attacker_hindered_against_others(&self) -> bool {
        false
    }

    fn is_grappling_contested(&self) -> bool {
        true
    }

    fn has_initiative_advantage(&self, _combatant: &Combatant) -> bool {
        false
    }

    fn has_initiative_disadvantage(&self, _combatant: &Combatant) -> bool {
        false
    }

    fn is_fooled_by_stealth(&self, observer: &Combatant, stealth_total: i64) -> bool {
        stealth_total > observer.passive_perception(self)
    }

    fn can_cast_in_same_turn(
        &self,
        earlier_spell: SpellCastThisTurn,
        next_spell: SpellCastThisTurn,
    ) -> bool {
        let is_earlier_spell_fine: bool = next_spell.casting_time != CastingTime::BonusAction
            || earlier_spell.is_action_cantrip();
        let is_next_spell_fine: bool = earlier_spell.casting_time != CastingTime::BonusAction
            || next_spell.is_action_cantrip();
        is_earlier_spell_fine && is_next_spell_fine
    }

    fn is_simultaneous_damage_rolled_once(&self) -> bool {
        true
    }

    fn concentration_difficulty_class(&self, damage_amount: u32) -> u32 {
        (damage_amount / 2).max(Srd51Ruleset::LOWEST_CONCENTRATION_DIFFICULTY_CLASS)
    }

    fn exhaustion_d20_penalty(&self, _exhaustion: Exhaustion) -> u32 {
        0
    }

    fn has_exhaustion_disadvantage_on_ability_checks(&self, exhaustion: Exhaustion) -> bool {
        exhaustion.level() >= Srd51Ruleset::EXHAUSTED_ABILITY_CHECKS_LEVEL
    }

    fn has_exhaustion_disadvantage_on_attacks_and_saving_throws(
        &self,
        exhaustion: Exhaustion,
    ) -> bool {
        exhaustion.level() >= Srd51Ruleset::EXHAUSTED_ATTACKS_AND_SAVING_THROWS_LEVEL
    }

    fn speed_after_exhaustion_in_feet(&self, speed_in_feet: u32, exhaustion: Exhaustion) -> u32 {
        if exhaustion.level() >= Srd51Ruleset::EXHAUSTED_NO_SPEED_LEVEL {
            return 0;
        }
        if exhaustion.level() >= Srd51Ruleset::EXHAUSTED_HALF_SPEED_LEVEL {
            return speed_in_feet / 2;
        }
        speed_in_feet
    }

    fn maximum_hit_points_after_exhaustion(
        &self,
        maximum_hit_points: u32,
        exhaustion: Exhaustion,
    ) -> u32 {
        if exhaustion.level() >= Srd51Ruleset::EXHAUSTED_HALF_HIT_POINTS_LEVEL {
            return maximum_hit_points / 2;
        }
        maximum_hit_points
    }
}
