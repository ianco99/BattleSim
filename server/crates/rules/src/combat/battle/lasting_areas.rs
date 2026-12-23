use std::collections::BTreeSet;

use crate::actions::{ActionAim, ActionCost, ActionTargeting};
use crate::areas::{ActiveArea, AreaID, AreaMoment, AreaMovement, AreaPlacement};
use crate::battlefields::{OccupiedSpace, Position};
use crate::combat::{
    Battle, BattleEvent, PlannedAreaMove, PlannedSpell, RuleViolation, TargetSearch,
};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::conditions::Condition;
use crate::effects::{
    Effect, EffectContext, EffectDuration, EffectEnding, EffectSource, LastingEffectGroup,
    TurnMoment,
};
use crate::spells::SpellResolution;

impl Battle {
    const DRIFT_STEP_IN_FEET: u32 = 5;

    pub(super) fn plan_area(
        &self,
        planned_spell: &PlannedSpell,
        target_search: TargetSearch,
        aim: &ActionAim,
    ) -> Result<Option<ActiveArea>, RuleViolation> {
        let caster_id: CombatantID = target_search.combatant_id;
        let round_of_next_turn: u32 = self.state.turn_tracker().round_of_next_turn(caster_id);
        let (shape, is_sparing_allies) = match target_search.targeting {
            ActionTargeting::Area {
                shape,
                is_sparing_allies,
            } => (shape, is_sparing_allies),
            _ => return Ok(None),
        };
        let (Some(lasting_area), Some(ending)) = (
            &planned_spell.spell.lasting_area,
            planned_spell.spell.duration.ending_from(round_of_next_turn),
        ) else {
            return Ok(None);
        };
        let (saving_throw, is_damage_halved_on_success): (Option<SavingThrow>, bool) =
            match planned_spell.spell.resolution {
                SpellResolution::SavingThrow {
                    ability,
                    is_damage_halved_on_success,
                    ..
                } => (
                    Some(SavingThrow {
                        ability,
                        difficulty_class: planned_spell.difficulty_class,
                    }),
                    is_damage_halved_on_success,
                ),
                _ => (None, false),
            };

        let mut active_area: ActiveArea = ActiveArea {
            id: self.state.active_areas().next_area_id(),
            source: EffectSource {
                combatant_id: caster_id,
                action_option: target_search.action_option,
            },
            effect_id: planned_spell.spell.id.clone(),
            shape,
            placement: self.place_area(target_search, shape, aim)?,
            spared_side_id: is_sparing_allies.then(|| self.state.roster()[caster_id].side_id()),
            lasting_area: lasting_area.clone(),
            effects: planned_spell.effects.clone(),
            saving_throw,
            is_damage_halved_on_success,
            ending,
            occupant_ids: planned_spell.target_ids.iter().copied().collect(),
            affected_this_turn_ids: BTreeSet::new(),
            has_moved_this_turn: false,
        };
        if active_area.acts_when(AreaMoment::AreaAppears) {
            active_area.affected_this_turn_ids = active_area.occupant_ids.clone();
        }
        Ok(Some(active_area))
    }

    pub(super) fn start_area(&mut self, active_area: &ActiveArea) {
        self.record(BattleEvent::AreaAppeared {
            active_area: Box::new(active_area.clone()),
        });
        for combatant_id in &active_area.occupant_ids {
            self.start_effects_inside(active_area, *combatant_id);
        }
    }

    pub(super) fn end_area(&mut self, area_id: AreaID) {
        let active_area: ActiveArea = match self.state.active_areas().find(area_id) {
            Some(active_area) => active_area.clone(),
            None => return,
        };
        self.record(BattleEvent::AreaEnded {
            area_id,
            source: active_area.source,
        });
        for combatant_id in &active_area.occupant_ids {
            self.end_effects_inside(&active_area, *combatant_id);
        }
    }

    pub(super) fn end_areas_from(&mut self, source: EffectSource) {
        for area_id in self.state.active_areas().area_ids_from(source) {
            self.end_area(area_id);
        }
    }

    pub(super) fn end_areas_running_out_at(
        &mut self,
        combatant_id: CombatantID,
        moment: TurnMoment,
    ) {
        let round: u32 = self.state.turn_tracker().round();
        let mut finished_area_ids: Vec<AreaID> = Vec::new();
        for active_area in self.state.active_areas().all() {
            if active_area.source.combatant_id == combatant_id
                && active_area.ending.is_over_at(moment, round)
            {
                finished_area_ids.push(active_area.id);
            }
        }
        for area_id in finished_area_ids {
            self.end_area(area_id);
        }
    }

    pub(super) fn resolve_end_area(&mut self, area_id: AreaID) -> Result<(), RuleViolation> {
        let active_area: &ActiveArea = self.require_area(area_id)?;
        let caster_id: CombatantID = active_area.source.combatant_id;
        if active_area.ending == EffectEnding::WithConcentration {
            self.end_concentration(caster_id);
        } else {
            self.end_area(area_id);
        }
        self.settle_consequences();
        Ok(())
    }

    pub fn plan_area_move(
        &self,
        combatant_id: CombatantID,
        area_id: AreaID,
        aim: &ActionAim,
    ) -> Result<PlannedAreaMove, RuleViolation> {
        self.require_turn_to_act(combatant_id)?;
        let active_area: &ActiveArea = self.require_area(area_id)?;
        if active_area.source.combatant_id != combatant_id {
            return Err(RuleViolation::NotTheirArea {
                combatant_id,
                area_id,
            });
        }
        let movement: AreaMovement = active_area
            .lasting_area
            .movement
            .ok_or(RuleViolation::AreaCannotMove { area_id })?;
        if active_area.has_moved_this_turn {
            return Err(RuleViolation::AreaAlreadyMoved { area_id });
        }
        match movement.cost {
            Some(ActionCost::Action) => {
                self.require_action(combatant_id)?;
            }
            Some(ActionCost::BonusAction) => {
                self.require_unused_bonus_action(combatant_id)?;
            }
            None => {}
        }

        let placement: AreaPlacement =
            self.placement_after_moving(active_area, movement.distance_in_feet, aim)?;
        let mut target_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if active_area.can_affect(combatant)
                && placement.is_covering(
                    active_area.shape,
                    combatant.space(),
                    self.state.battlefield(),
                )
            {
                target_ids.push(combatant.id());
            }
        }
        Ok(PlannedAreaMove {
            placement,
            target_ids,
        })
    }

    pub(super) fn resolve_move_area(
        &mut self,
        combatant_id: CombatantID,
        area_id: AreaID,
        aim: &ActionAim,
    ) -> Result<(), RuleViolation> {
        let planned_area_move: PlannedAreaMove = self.plan_area_move(combatant_id, area_id, aim)?;
        let active_area: &ActiveArea = self.require_area(area_id)?;
        let source: EffectSource = active_area.source;
        let cost: Option<ActionCost> = active_area
            .lasting_area
            .movement
            .and_then(|movement: AreaMovement| movement.cost);

        match cost {
            Some(ActionCost::Action) => self.record(BattleEvent::ActionUsed { combatant_id }),
            Some(ActionCost::BonusAction) => {
                self.record(BattleEvent::BonusActionUsed { combatant_id });
            }
            None => {}
        }
        self.record(BattleEvent::AreaMoved {
            area_id,
            source,
            placement: planned_area_move.placement,
        });
        self.update_occupants_of(area_id, Some(AreaMoment::AreaReachesCreature));
        self.settle_consequences();
        Ok(())
    }

    fn placement_after_moving(
        &self,
        active_area: &ActiveArea,
        distance_in_feet: u32,
        aim: &ActionAim,
    ) -> Result<AreaPlacement, RuleViolation> {
        if let (AreaPlacement::AtPoint { center }, ActionAim::Point { center: new_center }) =
            (active_area.placement, aim)
        {
            self.state.battlefield().check_point(*new_center)?;
            let moved_distance_in_feet: u32 = self
                .state
                .battlefield()
                .distance_in_feet(center, *new_center);
            if moved_distance_in_feet > distance_in_feet {
                return Err(RuleViolation::AreaMovedTooFar {
                    area_id: active_area.id,
                    distance_in_feet: moved_distance_in_feet,
                    maximum_distance_in_feet: distance_in_feet,
                });
            }
            return Ok(AreaPlacement::AtPoint {
                center: *new_center,
            });
        }

        self.place_area(
            TargetSearch {
                combatant_id: active_area.source.combatant_id,
                action_option: active_area.source.action_option,
                targeting: ActionTargeting::Area {
                    shape: active_area.shape,
                    is_sparing_allies: false,
                },
                maximum_count: 1,
                range_in_feet: 0,
                is_harmful: false,
            },
            active_area.shape,
            aim,
        )
    }

    pub(super) fn drift_areas_of(&mut self, combatant_id: CombatantID) {
        for area_id in self.state.active_areas().area_ids() {
            let active_area: &ActiveArea = match self.state.active_areas().find(area_id) {
                Some(active_area) if active_area.source.combatant_id == combatant_id => active_area,
                _ => continue,
            };
            let source: EffectSource = active_area.source;
            let center: Position = match active_area.placement {
                AreaPlacement::AtPoint { center } => center,
                _ => continue,
            };
            let new_center: Position = self.point_after_drifting(
                combatant_id,
                center,
                active_area.lasting_area.drift_in_feet,
            );
            if new_center == center {
                continue;
            }
            self.record(BattleEvent::AreaCarried {
                area_id,
                source,
                placement: AreaPlacement::AtPoint { center: new_center },
            });
            self.update_occupants_of(area_id, Some(AreaMoment::AreaReachesCreature));
        }
    }

    fn point_after_drifting(
        &self,
        combatant_id: CombatantID,
        center: Position,
        drift_in_feet: u32,
    ) -> Position {
        let own_space: OccupiedSpace = self.state.roster()[combatant_id].space();
        let mut drifted_center: Position = center;
        for _ in 0..drift_in_feet / Battle::DRIFT_STEP_IN_FEET {
            let next_center: Position = self.state.battlefield().step_away_from(
                own_space,
                OccupiedSpace::new(drifted_center, OccupiedSpace::SMALLEST_SIDE_IN_FEET),
            );
            if self.state.battlefield().check_point(next_center).is_err() {
                break;
            }
            drifted_center = next_center;
        }
        drifted_center
    }

    pub(super) fn apply_areas_during_turn(
        &mut self,
        combatant_id: CombatantID,
        moment: AreaMoment,
    ) {
        for area_id in self.state.active_areas().area_ids() {
            self.act_on_occupant(area_id, combatant_id, moment);
        }
    }

    pub(super) fn settle_areas(&mut self) {
        self.update_areas(true);
    }

    pub(super) fn update_areas_quietly(&mut self) {
        self.update_areas(false);
    }

    fn update_areas(&mut self, can_act: bool) {
        if !self.state.is_in_progress() {
            return;
        }
        let mut settled_event_count: usize = usize::MAX;
        while settled_event_count != self.event_log.len() {
            settled_event_count = self.event_log.len();
            for area_id in self.state.active_areas().area_ids() {
                let moment: AreaMoment = if self.carry_area_with_its_source(area_id) {
                    AreaMoment::AreaReachesCreature
                } else {
                    AreaMoment::CreatureEnters
                };
                self.update_occupants_of(area_id, can_act.then_some(moment));
            }
        }
    }

    fn carry_area_with_its_source(&mut self, area_id: AreaID) -> bool {
        let active_area: &ActiveArea = match self.state.active_areas().find(area_id) {
            Some(active_area) => active_area,
            None => return false,
        };
        let source: EffectSource = active_area.source;
        let source_space: OccupiedSpace = self.state.roster()[source.combatant_id].space();
        let is_in_place: bool = active_area
            .placement
            .source_space()
            .is_none_or(|known_space: OccupiedSpace| known_space == source_space);
        if is_in_place {
            return false;
        }

        self.record(BattleEvent::AreaCarried {
            area_id,
            source,
            placement: active_area.placement.following(source_space),
        });
        true
    }

    fn update_occupants_of(&mut self, area_id: AreaID, moment: Option<AreaMoment>) {
        let active_area: ActiveArea = match self.state.active_areas().find(area_id) {
            Some(active_area) => active_area.clone(),
            None => return,
        };
        let present_ids: BTreeSet<CombatantID> =
            self.combatant_ids_inside(&active_area, active_area.placement);

        for combatant_id in active_area.occupant_ids.difference(&present_ids) {
            self.record(BattleEvent::AreaLeft {
                area_id,
                source: active_area.source,
                combatant_id: *combatant_id,
            });
            self.end_effects_inside(&active_area, *combatant_id);
        }
        for combatant_id in present_ids.difference(&active_area.occupant_ids) {
            if self.state.active_areas().find(area_id).is_none() {
                return;
            }
            self.record(BattleEvent::AreaEntered {
                area_id,
                source: active_area.source,
                combatant_id: *combatant_id,
            });
            self.start_effects_inside(&active_area, *combatant_id);
            if let Some(moment) = moment {
                self.act_on_occupant(area_id, *combatant_id, moment);
            }
        }
    }

    fn combatant_ids_inside(
        &self,
        active_area: &ActiveArea,
        placement: AreaPlacement,
    ) -> BTreeSet<CombatantID> {
        let mut combatant_ids: BTreeSet<CombatantID> = BTreeSet::new();
        for combatant in self.state.roster().combatants() {
            if active_area.can_affect(combatant)
                && placement.is_covering(
                    active_area.shape,
                    combatant.space(),
                    self.state.battlefield(),
                )
            {
                combatant_ids.insert(combatant.id());
            }
        }
        combatant_ids
    }

    fn act_on_occupant(&mut self, area_id: AreaID, combatant_id: CombatantID, moment: AreaMoment) {
        let active_area: ActiveArea = match self.state.active_areas().find(area_id) {
            Some(active_area)
                if active_area.acts_when(moment)
                    && active_area.has_occupant(combatant_id)
                    && !active_area.is_done_with(combatant_id) =>
            {
                active_area.clone()
            }
            _ => return,
        };
        let effects: Vec<Effect> = active_area.effects_against(&self.state.roster()[combatant_id]);
        self.apply_area_effects(&active_area, &effects, combatant_id);
    }

    fn apply_area_effects(
        &mut self,
        active_area: &ActiveArea,
        effects: &[Effect],
        combatant_id: CombatantID,
    ) {
        if effects.is_empty() || self.state.roster()[combatant_id].life_state() == LifeState::Dead {
            return;
        }
        self.record(BattleEvent::AreaTookEffect {
            area_id: active_area.id,
            source: active_area.source,
            combatant_id,
        });
        let first_new_event_index: usize = self.event_log.len();
        self.apply_effects(
            effects,
            EffectContext::from_source(active_area.source, combatant_id),
        );
        self.test_concentration_after_damage_since(first_new_event_index);
    }

    fn start_effects_inside(&mut self, active_area: &ActiveArea, combatant_id: CombatantID) {
        if active_area.lasting_area.effects_while_inside.is_empty() {
            return;
        }
        self.start_effects_with_ending(
            combatant_id,
            active_area.source,
            &LastingEffectGroup {
                effect_id: active_area.effect_id.clone(),
                duration: EffectDuration::Instantaneous,
                effects: active_area.lasting_area.effects_while_inside.clone(),
                repeated_saving_throw: None,
                effects_of_failing_again: Vec::new(),
                escape_check: None,
                end_triggers: Vec::new(),
            },
            active_area.ending,
        );
    }

    fn end_effects_inside(&mut self, active_area: &ActiveArea, combatant_id: CombatantID) {
        if active_area.does_lose_effects_outside()
            && self.state.roster()[combatant_id]
                .active_effects()
                .has(active_area.source)
        {
            self.end_effect_on(combatant_id, active_area.source);
        }
    }

    pub(super) fn is_step_noticed_by_an_area(
        &self,
        combatant_id: CombatantID,
        position: Position,
    ) -> bool {
        let mover: &Combatant = &self.state.roster()[combatant_id];
        let space_after_step: OccupiedSpace = mover.space_at(position);
        for active_area in self.state.active_areas().all() {
            if active_area.source.combatant_id == combatant_id
                && active_area.placement.source_space().is_some()
            {
                let placement_after_step: AreaPlacement =
                    active_area.placement.following(space_after_step);
                if self.combatant_ids_inside(active_area, placement_after_step)
                    != active_area.occupant_ids
                {
                    return true;
                }
                continue;
            }

            let is_inside: bool =
                active_area.is_covering(mover, space_after_step, self.state.battlefield());
            if is_inside != active_area.has_occupant(combatant_id)
                || (is_inside && !active_area.lasting_area.effects_per_step_inside.is_empty())
            {
                return true;
            }
        }
        false
    }

    pub(super) fn can_walk_on_after_areas_act(&mut self, combatant_id: CombatantID) -> bool {
        let mover: &Combatant = &self.state.roster()[combatant_id];
        let position: Position = mover.position();
        let was_prone: bool = mover.conditions().has(Condition::Prone);

        self.settle_areas();
        for area_id in self.state.active_areas().area_ids() {
            let active_area: ActiveArea = match self.state.active_areas().find(area_id) {
                Some(active_area) if active_area.has_occupant(combatant_id) => active_area.clone(),
                _ => continue,
            };
            self.apply_area_effects(
                &active_area,
                &active_area.lasting_area.effects_per_step_inside,
                combatant_id,
            );
        }

        let mover: &Combatant = &self.state.roster()[combatant_id];
        mover.can_move(self.state.ruleset())
            && mover.position() == position
            && mover.conditions().has(Condition::Prone) == was_prone
    }

    fn require_area(&self, area_id: AreaID) -> Result<&ActiveArea, RuleViolation> {
        self.state
            .active_areas()
            .find(area_id)
            .ok_or(RuleViolation::UnknownArea { area_id })
    }
}
