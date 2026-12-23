use rules::actions::ActionAim;
use rules::areas::{ActiveArea, AreaPlacement};
use rules::battlefields::Position;
use rules::combat::{Intent, PlannedAreaMove};
use rules::combatants::{Combatant, CombatantID};
use rules::effects::Effect;

use crate::effect_appraiser::EffectAppraiser;
use crate::hit_chance::HitChance;
use crate::ranked_intent::RankedIntent;
use crate::surroundings::Surroundings;

pub(crate) struct AreaAdvisor<'battle> {
    surroundings: Surroundings<'battle>,
}

impl<'battle> AreaAdvisor<'battle> {
    const VALUE_OF_GETTING_CLOSER: i64 = 1;

    pub fn new(surroundings: Surroundings<'battle>) -> AreaAdvisor<'battle> {
        AreaAdvisor { surroundings }
    }

    pub fn ranked_area_moves(&self) -> Vec<RankedIntent> {
        let combatant_id: CombatantID = self.surroundings.combatant.id();
        let mut ranked_area_moves: Vec<RankedIntent> = Vec::new();
        for active_area in self.surroundings.battle.active_areas() {
            let can_move: bool = active_area.source().combatant_id == combatant_id
                && active_area.lasting_area().movement.is_some()
                && !active_area.has_moved_this_turn();
            if can_move {
                ranked_area_moves.extend(self.ranked_moves_of(active_area));
            }
        }
        ranked_area_moves
    }

    fn ranked_moves_of(&self, active_area: &ActiveArea) -> Vec<RankedIntent> {
        let mut current_target_ids: Vec<CombatantID> = Vec::new();
        current_target_ids.extend(active_area.occupant_ids());
        let current_value: i64 = self.value_of(active_area, &current_target_ids);

        let mut ranked_moves: Vec<RankedIntent> = Vec::new();
        for enemy in self.surroundings.standing_enemies() {
            if let Some((aim, target_ids)) = self.move_toward(active_area, enemy) {
                let value: i64 = self
                    .value_of(active_area, &target_ids)
                    .max(AreaAdvisor::VALUE_OF_GETTING_CLOSER);
                ranked_moves.push(RankedIntent {
                    value: value - current_value,
                    intent: Intent::MoveArea {
                        combatant_id: self.surroundings.combatant.id(),
                        area_id: active_area.id(),
                        aim,
                    },
                });
            }
        }
        ranked_moves
    }

    fn move_toward(
        &self,
        active_area: &ActiveArea,
        enemy: &Combatant,
    ) -> Option<(ActionAim, Vec<CombatantID>)> {
        let center: Position = match active_area.placement() {
            AreaPlacement::AtPoint { center } => center,
            _ => {
                return self.plan(
                    active_area,
                    ActionAim::Direction {
                        toward: enemy.position(),
                    },
                );
            }
        };
        for step in self
            .surroundings
            .battle
            .battlefield()
            .steps_between(center, enemy.position())
            .into_iter()
            .rev()
        {
            let planned_move: Option<(ActionAim, Vec<CombatantID>)> =
                self.plan(active_area, ActionAim::Point { center: step });
            if planned_move.is_some() {
                return planned_move;
            }
        }
        None
    }

    fn plan(
        &self,
        active_area: &ActiveArea,
        aim: ActionAim,
    ) -> Option<(ActionAim, Vec<CombatantID>)> {
        let planned_area_move: PlannedAreaMove = self
            .surroundings
            .battle
            .plan_area_move(self.surroundings.combatant.id(), active_area.id(), &aim)
            .ok()?;
        Some((aim, planned_area_move.target_ids))
    }

    fn value_of(&self, active_area: &ActiveArea, target_ids: &[CombatantID]) -> i64 {
        let appraiser: EffectAppraiser<'_> = EffectAppraiser::new(self.surroundings);
        let mut value: i64 = 0;
        for target_id in target_ids {
            let target: &Combatant = match self.surroundings.battle.combatant(*target_id) {
                Some(target) if !target.is_down() => target,
                _ => continue,
            };
            let effects: Vec<Effect> = active_area.effects_against(target);
            value += appraiser.value_of(&effects, target, HitChance::CERTAIN);
        }
        value
    }
}
