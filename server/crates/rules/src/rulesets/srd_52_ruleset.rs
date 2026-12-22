use crate::combatants::Combatant;
use crate::conditions::{Condition, Exhaustion};
use crate::rulesets::{Edition, Ruleset};
use crate::spells::SpellCastThisTurn;

pub struct Srd52Ruleset;

impl Srd52Ruleset {
    const HIDE_DIFFICULTY_CLASS: i64 = 15;
    const LOWEST_CONCENTRATION_DIFFICULTY_CLASS: u32 = 10;
    const HIGHEST_CONCENTRATION_DIFFICULTY_CLASS: u32 = 30;
    const D20_PENALTY_PER_EXHAUSTION_LEVEL: u32 = 2;
    const SPEED_PENALTY_PER_EXHAUSTION_LEVEL_IN_FEET: u32 = 5;
}

impl Ruleset for Srd52Ruleset {
    fn edition(&self) -> Edition {
        Edition::Srd52
    }

    fn is_ally_space_difficult_terrain(&self) -> bool {
        false
    }

    fn can_move_through_incapacitated_enemies(&self) -> bool {
        true
    }

    fn is_movement_hindered_by_tiny_creatures(&self) -> bool {
        false
    }

    fn can_drop_prone_without_speed(&self) -> bool {
        false
    }

    fn can_move_while_stunned(&self) -> bool {
        true
    }

    fn is_grappled_attacker_hindered_against_others(&self) -> bool {
        true
    }

    fn is_grappling_contested(&self) -> bool {
        false
    }

    fn has_initiative_advantage(&self, combatant: &Combatant) -> bool {
        combatant.conditions().has(Condition::Invisible)
    }

    fn has_initiative_disadvantage(&self, combatant: &Combatant) -> bool {
        combatant.conditions().is_incapacitated()
    }

    fn is_fooled_by_stealth(&self, _observer: &Combatant, stealth_total: i64) -> bool {
        stealth_total >= Srd52Ruleset::HIDE_DIFFICULTY_CLASS
    }

    fn can_cast_in_same_turn(
        &self,
        earlier_spell: SpellCastThisTurn,
        next_spell: SpellCastThisTurn,
    ) -> bool {
        earlier_spell.is_cantrip() || next_spell.is_cantrip()
    }

    fn is_simultaneous_damage_rolled_once(&self) -> bool {
        false
    }

    fn concentration_difficulty_class(&self, damage_amount: u32) -> u32 {
        (damage_amount / 2).clamp(
            Srd52Ruleset::LOWEST_CONCENTRATION_DIFFICULTY_CLASS,
            Srd52Ruleset::HIGHEST_CONCENTRATION_DIFFICULTY_CLASS,
        )
    }

    fn exhaustion_d20_penalty(&self, exhaustion: Exhaustion) -> u32 {
        exhaustion.level() * Srd52Ruleset::D20_PENALTY_PER_EXHAUSTION_LEVEL
    }

    fn has_exhaustion_disadvantage_on_ability_checks(&self, _exhaustion: Exhaustion) -> bool {
        false
    }

    fn has_exhaustion_disadvantage_on_attacks_and_saving_throws(
        &self,
        _exhaustion: Exhaustion,
    ) -> bool {
        false
    }

    fn speed_after_exhaustion_in_feet(&self, speed_in_feet: u32, exhaustion: Exhaustion) -> u32 {
        speed_in_feet.saturating_sub(
            exhaustion.level() * Srd52Ruleset::SPEED_PENALTY_PER_EXHAUSTION_LEVEL_IN_FEET,
        )
    }

    fn maximum_hit_points_after_exhaustion(
        &self,
        maximum_hit_points: u32,
        _exhaustion: Exhaustion,
    ) -> u32 {
        maximum_hit_points
    }
}
