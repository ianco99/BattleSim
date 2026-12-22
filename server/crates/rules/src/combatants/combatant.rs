use crate::actions::BasicAction;
use crate::attacks::{AttackBonus, AttackDefinition};
use crate::battlefields::{Battlefield, Position};
use crate::combatants::{Ability, CombatantID, HitPoints, LifeState, SideID, StatBlock};
use crate::ruleset::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Combatant {
    id: CombatantID,
    side_id: SideID,
    stat_block: StatBlock,
    hit_points: HitPoints,
    life_state: LifeState,
    position: Position,
    has_used_reaction: bool,
}

impl Combatant {
    //TODO: Space depends on creature size
    pub const SPACE_IN_FEET: u32 = 5;

    pub(crate) fn new(
        id: CombatantID,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    ) -> Combatant {
        let hit_points: HitPoints = HitPoints::new(stat_block.maximum_hit_points);
        Combatant {
            id,
            side_id,
            stat_block,
            hit_points,
            life_state: LifeState::Conscious,
            position,
            has_used_reaction: false,
        }
    }

    pub fn id(&self) -> CombatantID {
        self.id
    }

    pub fn side_id(&self) -> SideID {
        self.side_id
    }

    pub fn name(&self) -> &str {
        &self.stat_block.name
    }

    pub fn stat_block(&self) -> &StatBlock {
        &self.stat_block
    }

    pub fn hit_points(&self) -> HitPoints {
        self.hit_points
    }

    pub fn life_state(&self) -> LifeState {
        self.life_state
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn armor_class(&self) -> u32 {
        self.stat_block.armor_class
    }

    pub fn speed_in_feet(&self) -> u32 {
        self.stat_block.speed_in_feet
    }

    pub fn initiative_bonus(&self) -> i64 {
        self.stat_block.ability_scores.modifier(Ability::Dexterity)
    }

    pub fn attack(&self, attack_index: usize) -> Option<&AttackDefinition> {
        self.stat_block.attacks.get(attack_index)
    }

    pub fn attack_bonus_for(&self, attack: &AttackDefinition) -> i64 {
        attack.attack_bonus.value(
            &self.stat_block.ability_scores,
            self.stat_block.proficiency_bonus,
        )
    }

    pub fn is_conscious(&self) -> bool {
        self.life_state.is_conscious()
    }

    pub fn has_used_reaction(&self) -> bool {
        self.has_used_reaction
    }

    pub fn can_take_reaction(&self) -> bool {
        self.is_conscious() && !self.has_used_reaction
    }

    pub fn can_take_as_bonus_action(&self, basic_action: BasicAction) -> bool {
        self.stat_block.bonus_action_options.contains(&basic_action)
    }

    pub fn melee_attacks_losing_reach(
        &self,
        distance_before_in_feet: u32,
        distance_after_in_feet: u32,
    ) -> Vec<usize> {
        let mut attack_indices: Vec<usize> = Vec::new();
        for (attack_index, attack) in self.stat_block.attacks.iter().enumerate() {
            if attack
                .range
                .is_leaving_melee_reach(distance_before_in_feet, distance_after_in_feet)
            {
                attack_indices.push(attack_index);
            }
        }
        attack_indices
    }

    pub fn occupies_space_at(&self, position: Position, battlefield: &dyn Battlefield) -> bool {
        self.life_state != LifeState::Dead
            && battlefield.distance_in_feet(self.position, position) < Combatant::SPACE_IN_FEET
    }

    //TODO: Tiny creatures and creatures two sizes apart can be moved through
    pub fn can_move_through_space_of(&self, occupant: &Combatant, ruleset: Ruleset) -> bool {
        if occupant.side_id == self.side_id {
            return true;
        }

        match ruleset {
            Ruleset::Srd51 => false,
            Ruleset::Srd52 => !occupant.is_conscious(),
        }
    }

    pub fn is_slowed_by_space_of(&self, occupant: &Combatant, ruleset: Ruleset) -> bool {
        match ruleset {
            Ruleset::Srd51 => true,
            Ruleset::Srd52 => occupant.side_id != self.side_id,
        }
    }

    pub fn life_state_after_damage(&self, amount: u32, is_critical_hit: bool) -> LifeState {
        if amount == 0 {
            return self.life_state;
        }

        match self.life_state {
            LifeState::Dead => LifeState::Dead,
            LifeState::Conscious => {
                if amount < self.hit_points.current() {
                    return LifeState::Conscious;
                }

                let damage_beyond_zero: u32 = amount - self.hit_points.current();
                if damage_beyond_zero >= self.hit_points.maximum()
                    || !self.stat_block.can_make_death_saving_throws
                {
                    return LifeState::Dead;
                }

                LifeState::Dying {
                    successes: 0,
                    failures: 0,
                }
            }
            LifeState::Dying { .. } | LifeState::Stable => {
                if amount >= self.hit_points.maximum() {
                    return LifeState::Dead;
                }

                self.life_state
                    .after_damage_at_zero_hit_points(is_critical_hit)
            }
        }
    }

    pub fn life_state_after_healing(&self, amount: u32) -> LifeState {
        if amount == 0 || self.life_state == LifeState::Dead {
            return self.life_state;
        }

        LifeState::Conscious
    }

    pub(crate) fn set_current_hit_points(&mut self, current_hit_points: u32) {
        self.hit_points = self.hit_points.with_current(current_hit_points);
    }

    pub(crate) fn set_life_state(&mut self, life_state: LifeState) {
        self.life_state = life_state;
    }

    pub(crate) fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    pub(crate) fn set_has_used_reaction(&mut self, has_used_reaction: bool) {
        self.has_used_reaction = has_used_reaction;
    }

    pub(crate) fn set_attack_bonus(&mut self, attack_index: usize, attack_bonus: AttackBonus) {
        if let Some(attack) = self.stat_block.attacks.get_mut(attack_index) {
            attack.attack_bonus = attack_bonus;
        }
    }
}
