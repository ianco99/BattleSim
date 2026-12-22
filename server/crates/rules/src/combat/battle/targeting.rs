use crate::actions::{ActionAim, ActionTargeting};
use crate::battlefields::{AreaOfEffect, AreaShape, MapPoint, OccupiedSpace, Position};
use crate::combat::{Battle, RuleViolation, TargetSearch};
use crate::combatants::{Combatant, CombatantID, CreatureType, LifeState};

impl Battle {
    pub(super) fn find_targets(
        &self,
        target_search: TargetSearch,
        aim: &ActionAim,
    ) -> Result<Vec<CombatantID>, RuleViolation> {
        let combatant_id: CombatantID = target_search.combatant_id;
        match (target_search.targeting, aim) {
            (ActionTargeting::Oneself, ActionAim::Oneself) => Ok(vec![combatant_id]),
            (
                ActionTargeting::Creatures {
                    can_repeat_targets,
                    is_sight_required,
                    creature_type,
                    ..
                },
                ActionAim::Creatures { target_ids },
            ) => {
                Battle::require_target_count(
                    target_ids,
                    target_search.maximum_count,
                    can_repeat_targets,
                )?;
                for target_id in target_ids {
                    self.require_suitable_target(target_search, *target_id, is_sight_required)?;
                    self.require_creature_type(*target_id, creature_type)?;
                }
                Ok(target_ids.clone())
            }
            (
                ActionTargeting::Area {
                    shape: AreaShape::Emanation { radius_in_feet },
                    is_sparing_allies,
                },
                ActionAim::Oneself,
            ) => Ok(self.combatant_ids_around(combatant_id, radius_in_feet, is_sparing_allies)),
            (
                ActionTargeting::Area {
                    shape: shape @ (AreaShape::Sphere { .. } | AreaShape::Square { .. }),
                    is_sparing_allies,
                },
                ActionAim::Point { center },
            ) => {
                self.require_point_within(combatant_id, *center, target_search.range_in_feet)?;
                let center_point: MapPoint = MapPoint::at(*center);
                Ok(self.combatant_ids_in(
                    AreaOfEffect::new(shape, center_point, center_point),
                    combatant_id,
                    is_sparing_allies,
                ))
            }
            (
                ActionTargeting::Area {
                    shape,
                    is_sparing_allies,
                },
                ActionAim::Direction { toward },
            ) if shape.has_direction() => Ok(self.combatant_ids_in(
                self.area_from(combatant_id, shape, *toward)?,
                combatant_id,
                is_sparing_allies,
            )),
            _ => Err(RuleViolation::WrongAim {
                combatant_id,
                action_option: target_search.action_option,
            }),
        }
    }

    fn require_suitable_target(
        &self,
        target_search: TargetSearch,
        target_id: CombatantID,
        is_sight_required: bool,
    ) -> Result<(), RuleViolation> {
        let combatant_id: CombatantID = target_search.combatant_id;
        if target_search.is_harmful {
            self.require_target_open_to_harm(combatant_id, target_id)?;
        } else {
            self.require_target_not_dead(target_id)?;
        }
        self.require_target_within(combatant_id, target_id, target_search.range_in_feet)?;
        if is_sight_required {
            self.require_target_in_sight(combatant_id, target_id)?;
        }
        Ok(())
    }

    pub(super) fn combatant_ids_around(
        &self,
        combatant_id: CombatantID,
        radius_in_feet: u32,
        is_sparing_allies: bool,
    ) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for other_combatant in self.state.roster().combatants_other_than(combatant_id) {
            if other_combatant.life_state() != LifeState::Dead
                && !(is_sparing_allies && self.are_allies(combatant_id, other_combatant.id()))
                && self
                    .state
                    .distance_between(combatant_id, other_combatant.id())
                    <= radius_in_feet
            {
                combatant_ids.push(other_combatant.id());
            }
        }
        combatant_ids
    }

    fn require_target_count(
        target_ids: &[CombatantID],
        maximum_count: u32,
        can_repeat_targets: bool,
    ) -> Result<(), RuleViolation> {
        let minimum_count: u32 = if can_repeat_targets { maximum_count } else { 1 };
        let given_count: u32 = u32::try_from(target_ids.len()).unwrap_or(u32::MAX);
        if !(minimum_count..=maximum_count).contains(&given_count) {
            return Err(RuleViolation::WrongTargetCount {
                minimum_count,
                maximum_count,
                given_count,
            });
        }
        if can_repeat_targets {
            return Ok(());
        }

        for (target_position, target_id) in target_ids.iter().enumerate() {
            if target_ids[..target_position].contains(target_id) {
                return Err(RuleViolation::RepeatedTarget {
                    target_id: *target_id,
                });
            }
        }
        Ok(())
    }

    fn require_creature_type(
        &self,
        target_id: CombatantID,
        required_creature_type: Option<CreatureType>,
    ) -> Result<(), RuleViolation> {
        let target: &Combatant = self.state.roster().require(target_id)?;
        match required_creature_type {
            Some(creature_type) if target.stat_block().creature_type != creature_type => {
                Err(RuleViolation::WrongCreatureType {
                    target_id,
                    creature_type,
                })
            }
            _ => Ok(()),
        }
    }

    fn require_point_within(
        &self,
        combatant_id: CombatantID,
        point: Position,
        range_in_feet: u32,
    ) -> Result<(), RuleViolation> {
        self.state.battlefield().check_point(point)?;
        let distance_in_feet: u32 = self
            .state
            .battlefield()
            .distance_to_point_in_feet(self.state.roster()[combatant_id].space(), point);
        if distance_in_feet > range_in_feet {
            return Err(RuleViolation::PointBeyondRange {
                point,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    fn area_from(
        &self,
        combatant_id: CombatantID,
        shape: AreaShape,
        toward: Position,
    ) -> Result<AreaOfEffect, RuleViolation> {
        self.state.battlefield().check_position(toward)?;
        let own_space: OccupiedSpace = self.state.roster()[combatant_id].space();
        let aimed_point: MapPoint = self.state.battlefield().middle_of_space(toward);
        let nearest_own_point: MapPoint = self
            .state
            .battlefield()
            .point_nearest_to(own_space, aimed_point);
        if nearest_own_point == aimed_point {
            return Err(RuleViolation::AimedAtOwnSpace { combatant_id });
        }
        Ok(AreaOfEffect::new(shape, nearest_own_point, aimed_point))
    }

    fn are_allies(&self, combatant_id: CombatantID, other_combatant_id: CombatantID) -> bool {
        self.state.roster()[combatant_id].side_id()
            == self.state.roster()[other_combatant_id].side_id()
    }

    fn combatant_ids_in(
        &self,
        area_of_effect: AreaOfEffect,
        user_id: CombatantID,
        is_sparing_allies: bool,
    ) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if combatant.life_state() == LifeState::Dead
                || (is_sparing_allies && self.are_allies(user_id, combatant.id()))
            {
                continue;
            }
            for point in self.state.battlefield().points_in_space(combatant.space()) {
                if area_of_effect.covers(point) {
                    combatant_ids.push(combatant.id());
                    break;
                }
            }
        }
        combatant_ids
    }
}
