use crate::actions::{ActionAim, ActionTargeting};
use crate::areas::AreaPlacement;
use crate::battlefields::{AreaShape, MapPoint, OccupiedSpace, Position};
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
                if !self.is_acting_freely(combatant_id) || target_ids.is_empty() {
                    Battle::require_target_count(
                        target_ids,
                        target_search.maximum_count,
                        can_repeat_targets,
                    )?;
                }
                for target_id in target_ids {
                    self.require_suitable_target(target_search, *target_id, is_sight_required)?;
                    if !self.is_acting_freely(combatant_id) {
                        self.require_creature_type(*target_id, creature_type)?;
                    }
                }
                Ok(target_ids.clone())
            }
            (ActionTargeting::Space, ActionAim::Space { position }) => {
                self.require_destination_within(
                    combatant_id,
                    *position,
                    target_search.range_in_feet,
                )?;
                Ok(vec![combatant_id])
            }
            (
                ActionTargeting::Area {
                    shape,
                    is_sparing_allies,
                },
                _,
            ) => Ok(self.combatant_ids_in(
                shape,
                self.place_area(target_search, shape, aim)?,
                combatant_id,
                is_sparing_allies,
            )),
            _ => Err(RuleViolation::WrongAim {
                combatant_id,
                action_option: target_search.action_option,
            }),
        }
    }

    pub(super) fn place_area(
        &self,
        target_search: TargetSearch,
        shape: AreaShape,
        aim: &ActionAim,
    ) -> Result<AreaPlacement, RuleViolation> {
        let combatant_id: CombatantID = target_search.combatant_id;
        let source_space: OccupiedSpace = self.state.roster()[combatant_id].space();
        match (shape, aim) {
            (AreaShape::Emanation { .. }, ActionAim::Oneself) => {
                Ok(AreaPlacement::AroundSource { source_space })
            }
            (AreaShape::Sphere { .. } | AreaShape::Square { .. }, ActionAim::Point { center }) => {
                self.require_point_within(combatant_id, *center, target_search.range_in_feet)?;
                Ok(AreaPlacement::AtPoint { center: *center })
            }
            (AreaShape::Wall { .. }, ActionAim::Wall { start, toward }) => {
                self.require_wall_within(
                    combatant_id,
                    *start,
                    *toward,
                    target_search.range_in_feet,
                )?;
                Ok(AreaPlacement::AlongWall {
                    start: *start,
                    toward: *toward,
                })
            }
            (shape, ActionAim::Direction { toward }) if shape.has_direction() => {
                self.require_aim_away_from(combatant_id, source_space, *toward)?;
                Ok(AreaPlacement::FromSource {
                    source_space,
                    toward: *toward,
                })
            }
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
        if distance_in_feet > range_in_feet && !self.is_acting_freely(combatant_id) {
            return Err(RuleViolation::PointBeyondRange {
                point,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    fn require_destination_within(
        &self,
        combatant_id: CombatantID,
        destination: Position,
        range_in_feet: u32,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let destination_space: OccupiedSpace = combatant.space_at(destination);
        self.state
            .check_space_is_free(destination_space, Some(combatant_id))?;
        let distance_in_feet: u32 = self
            .state
            .battlefield()
            .distance_between_spaces(combatant.space(), destination_space);
        if distance_in_feet > range_in_feet && !self.is_acting_freely(combatant_id) {
            return Err(RuleViolation::PointBeyondRange {
                point: destination,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    fn require_wall_within(
        &self,
        combatant_id: CombatantID,
        start: Position,
        toward: Position,
        range_in_feet: u32,
    ) -> Result<(), RuleViolation> {
        self.state.battlefield().check_position(start)?;
        self.state.battlefield().check_position(toward)?;
        if start == toward {
            return Err(RuleViolation::WallWithoutDirection { start });
        }
        let distance_in_feet: u32 = self.state.battlefield().distance_between_spaces(
            self.state.roster()[combatant_id].space(),
            OccupiedSpace::new(start, OccupiedSpace::SMALLEST_SIDE_IN_FEET),
        );
        if distance_in_feet > range_in_feet && !self.is_acting_freely(combatant_id) {
            return Err(RuleViolation::PointBeyondRange {
                point: start,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    fn require_aim_away_from(
        &self,
        combatant_id: CombatantID,
        own_space: OccupiedSpace,
        toward: Position,
    ) -> Result<(), RuleViolation> {
        self.state.battlefield().check_position(toward)?;
        let aimed_point: MapPoint = self.state.battlefield().middle_of_space(toward);
        let nearest_own_point: MapPoint = self
            .state
            .battlefield()
            .point_nearest_to(own_space, aimed_point);
        if nearest_own_point == aimed_point {
            return Err(RuleViolation::AimedAtOwnSpace { combatant_id });
        }
        Ok(())
    }

    fn are_allies(&self, combatant_id: CombatantID, other_combatant_id: CombatantID) -> bool {
        self.state.roster()[combatant_id].side_id()
            == self.state.roster()[other_combatant_id].side_id()
    }

    fn combatant_ids_in(
        &self,
        shape: AreaShape,
        placement: AreaPlacement,
        user_id: CombatantID,
        is_sparing_allies: bool,
    ) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            let is_own_user: bool = shape.starts_at_its_user() && combatant.id() == user_id;
            if combatant.life_state() != LifeState::Dead
                && !is_own_user
                && !(is_sparing_allies && self.are_allies(user_id, combatant.id()))
                && placement.is_covering(shape, combatant.space(), self.state.battlefield())
            {
                combatant_ids.push(combatant.id());
            }
        }
        combatant_ids
    }
}
