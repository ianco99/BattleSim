use crate::combatants::Combatant;
use crate::conditions::Exhaustion;
use crate::rulesets::Edition;
use crate::spells::SpellCastThisTurn;

pub trait Ruleset: Send + Sync {
    fn edition(&self) -> Edition;

    fn is_ally_space_difficult_terrain(&self) -> bool;

    fn can_move_through_incapacitated_enemies(&self) -> bool;

    fn is_movement_hindered_by_tiny_creatures(&self) -> bool;

    fn can_drop_prone_without_speed(&self) -> bool;

    fn can_move_while_stunned(&self) -> bool;

    fn is_grappled_attacker_hindered_against_others(&self) -> bool;

    fn is_grappling_contested(&self) -> bool;

    fn has_initiative_advantage(&self, combatant: &Combatant) -> bool;

    fn has_initiative_disadvantage(&self, combatant: &Combatant) -> bool;

    fn is_fooled_by_stealth(&self, observer: &Combatant, stealth_total: i64) -> bool;

    fn can_cast_in_same_turn(
        &self,
        earlier_spell: SpellCastThisTurn,
        next_spell: SpellCastThisTurn,
    ) -> bool;

    fn is_simultaneous_damage_rolled_once(&self) -> bool;

    fn concentration_difficulty_class(&self, damage_amount: u32) -> u32;

    fn exhaustion_d20_penalty(&self, exhaustion: Exhaustion) -> u32;

    fn has_exhaustion_disadvantage_on_ability_checks(&self, exhaustion: Exhaustion) -> bool;

    fn has_exhaustion_disadvantage_on_attacks_and_saving_throws(
        &self,
        exhaustion: Exhaustion,
    ) -> bool;

    fn speed_after_exhaustion_in_feet(&self, speed_in_feet: u32, exhaustion: Exhaustion) -> u32;

    fn maximum_hit_points_after_exhaustion(
        &self,
        maximum_hit_points: u32,
        exhaustion: Exhaustion,
    ) -> u32;
}
