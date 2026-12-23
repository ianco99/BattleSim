use crate::actions::ActionOption;
use crate::areas::ActiveAreas;
use crate::battlefields::{Battlefield, OccupiedSpace};
use crate::combat::{
    BattleEvent, BattlePhase, CombatantRoster, InterruptedAction, InterruptedMove, RuleViolation,
    TurnState, TurnTracker,
};
use crate::combatants::{Combatant, CombatantID, LifeState};
use crate::conditions::{ActiveCondition, Condition, Exhaustion};
use crate::rulesets::Ruleset;

pub struct BattleState {
    ruleset: Box<dyn Ruleset>,
    battlefield: Box<dyn Battlefield>,
    phase: BattlePhase,
    roster: CombatantRoster,
    turn_tracker: TurnTracker,
    active_areas: ActiveAreas,
    interrupted_action: Option<InterruptedAction>,
    interrupted_move: Option<InterruptedMove>,
    triggered_combatant_id: Option<CombatantID>,
    is_field_of_view_hiding_enabled: bool,
    is_ending_automatic: bool,
}

impl BattleState {
    pub fn new(ruleset: Box<dyn Ruleset>, battlefield: Box<dyn Battlefield>) -> BattleState {
        BattleState {
            ruleset,
            battlefield,
            phase: BattlePhase::Setup,
            roster: CombatantRoster::new(),
            turn_tracker: TurnTracker::new(),
            active_areas: ActiveAreas::default(),
            interrupted_action: None,
            interrupted_move: None,
            triggered_combatant_id: None,
            is_field_of_view_hiding_enabled: false,
            is_ending_automatic: true,
        }
    }

    pub fn ruleset(&self) -> &dyn Ruleset {
        self.ruleset.as_ref()
    }

    pub fn battlefield(&self) -> &dyn Battlefield {
        self.battlefield.as_ref()
    }

    pub fn phase(&self) -> BattlePhase {
        self.phase
    }

    pub fn roster(&self) -> &CombatantRoster {
        &self.roster
    }

    pub fn turn_tracker(&self) -> &TurnTracker {
        &self.turn_tracker
    }

    pub fn active_areas(&self) -> &ActiveAreas {
        &self.active_areas
    }

    pub fn interrupted_action(&self) -> Option<&InterruptedAction> {
        self.interrupted_action.as_ref()
    }

    pub fn interrupted_move(&self) -> Option<&InterruptedMove> {
        self.interrupted_move.as_ref()
    }

    pub fn triggered_combatant_id(&self) -> Option<CombatantID> {
        self.triggered_combatant_id
    }

    pub fn awaited_reactor_id(&self) -> Option<CombatantID> {
        if let Some(interrupted_action) = &self.interrupted_action
            && let Some(offer) = interrupted_action.offers().first()
        {
            return Some(offer.reactor_id());
        }
        if let Some(interrupted_move) = &self.interrupted_move
            && let Some(offer) = interrupted_move.offers().first()
        {
            return Some(offer.reactor_id());
        }
        self.triggered_combatant_id
    }

    pub fn is_in_progress(&self) -> bool {
        self.phase == BattlePhase::InProgress
    }

    pub fn is_move_interrupted(&self, combatant_id: CombatantID) -> bool {
        match &self.interrupted_move {
            Some(interrupted_move) => interrupted_move.combatant_id() == combatant_id,
            None => false,
        }
    }

    pub fn distance_between(
        &self,
        combatant_id: CombatantID,
        other_combatant_id: CombatantID,
    ) -> u32 {
        self.battlefield.distance_between_spaces(
            self.roster[combatant_id].space(),
            self.roster[other_combatant_id].space(),
        )
    }

    pub fn has_threatening_enemy_within(
        &self,
        combatant_id: CombatantID,
        distance_in_feet: u32,
    ) -> bool {
        let combatant: &Combatant = &self.roster[combatant_id];
        for other_combatant in self.roster.combatants() {
            let is_threatening_enemy: bool = other_combatant.side_id() != combatant.side_id()
                && other_combatant.can_act()
                && other_combatant.can_see(combatant, self.ruleset.as_ref());
            if is_threatening_enemy
                && self.distance_between(combatant_id, other_combatant.id()) <= distance_in_feet
            {
                return true;
            }
        }
        false
    }

    pub fn has_ally_near_target(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
        distance_in_feet: u32,
    ) -> bool {
        let attacker: &Combatant = &self.roster[attacker_id];
        for ally in self.roster.combatants_other_than(attacker_id) {
            if ally.id() != target_id
                && ally.side_id() == attacker.side_id()
                && ally.can_act()
                && self.distance_between(ally.id(), target_id) <= distance_in_feet
            {
                return true;
            }
        }
        false
    }

    pub fn can_fool_an_enemy(&self, combatant_id: CombatantID, stealth_total: i64) -> bool {
        let combatant: &Combatant = &self.roster[combatant_id];
        for other_combatant in self.roster.combatants() {
            if other_combatant.side_id() != combatant.side_id()
                && !other_combatant.is_down()
                && self
                    .ruleset
                    .is_fooled_by_stealth(other_combatant, stealth_total)
            {
                return true;
            }
        }
        false
    }

    pub fn is_field_of_view_hiding_enabled(&self) -> bool {
        self.is_field_of_view_hiding_enabled
    }

    pub fn is_ending_automatic(&self) -> bool {
        self.is_ending_automatic
    }

    pub fn start_free_turn_of(&mut self, combatant_id: CombatantID) {
        self.turn_tracker.start_free_turn(combatant_id);
    }

    pub fn end_free_turn(&mut self) {
        self.turn_tracker.end_free_turn();
    }

    pub fn enemy_with_a_view_of(&self, combatant_id: CombatantID) -> Option<CombatantID> {
        let combatant: &Combatant = &self.roster[combatant_id];
        for other_combatant in self.roster.combatants() {
            if other_combatant.side_id() != combatant.side_id()
                && other_combatant.can_act()
                && other_combatant.has_in_view(combatant)
            {
                return Some(other_combatant.id());
            }
        }
        None
    }

    pub fn check_space_is_free(
        &self,
        space: OccupiedSpace,
        moving_combatant_id: Option<CombatantID>,
    ) -> Result<(), RuleViolation> {
        self.check_space_is_free_apart_from(space, moving_combatant_id.as_slice())
    }

    pub fn check_space_is_free_apart_from(
        &self,
        space: OccupiedSpace,
        moving_combatant_ids: &[CombatantID],
    ) -> Result<(), RuleViolation> {
        self.battlefield.check_space(space)?;

        for combatant in self.roster.combatants() {
            if moving_combatant_ids.contains(&combatant.id()) {
                continue;
            }

            if combatant.occupies_part_of(space, self.battlefield.as_ref()) {
                return Err(RuleViolation::SpaceIsOccupied {
                    position: space.position(),
                    occupant_id: combatant.id(),
                });
            }
        }

        Ok(())
    }

    pub fn require_in_progress(&self) -> Result<(), RuleViolation> {
        match self.phase {
            BattlePhase::Setup => Err(RuleViolation::BattleNotStarted),
            BattlePhase::Ended { .. } => Err(RuleViolation::BattleIsOver),
            BattlePhase::InProgress => Ok(()),
        }
    }

    pub fn require_turn_of(&self, combatant_id: CombatantID) -> Result<&TurnState, RuleViolation> {
        if !self.turn_tracker.is_acting_freely(combatant_id) {
            self.require_in_progress()?;
        }
        self.roster.require(combatant_id)?;

        let active_turn: &TurnState = match self.turn_tracker.find_active_turn(combatant_id) {
            Some(active_turn) => active_turn,
            None => return Err(RuleViolation::NotThisCombatantsTurn { combatant_id }),
        };

        self.require_no_awaited_reaction()?;
        Ok(active_turn)
    }

    pub fn require_no_awaited_reaction(&self) -> Result<(), RuleViolation> {
        match self.awaited_reactor_id() {
            Some(reactor_id) => Err(RuleViolation::WaitingForReaction { reactor_id }),
            None => Ok(()),
        }
    }

    pub fn apply(&mut self, event: &BattleEvent) {
        match event {
            BattleEvent::CombatantJoined {
                combatant_id,
                side_id,
                stat_block,
                position,
            } => {
                self.roster.add(Combatant::new(
                    *combatant_id,
                    *side_id,
                    stat_block.as_ref().clone(),
                    *position,
                ));
            }
            BattleEvent::CombatantPlaced {
                combatant_id,
                position,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_position(*position);
                }
            }
            BattleEvent::CombatantLeft { combatant_id } => {
                let is_away: bool = self.roster.find_away(*combatant_id).is_some();
                if is_away || self.phase == BattlePhase::Setup {
                    self.roster.remove(*combatant_id);
                } else if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.leave();
                }
                self.active_areas.remove_occupant_everywhere(*combatant_id);
            }
            BattleEvent::InitiativeRolled {
                combatant_id,
                initiative_total,
                ..
            } => {
                self.turn_tracker
                    .set_initiative_total(*combatant_id, *initiative_total);
            }
            BattleEvent::TurnOrderSet {
                turn_order,
                current_slot_index,
            } => {
                self.turn_tracker
                    .set_turn_order(turn_order.clone(), *current_slot_index);
            }
            BattleEvent::RoundStarted { round } => {
                self.turn_tracker.start_round(*round);
                self.phase = BattlePhase::InProgress;
            }
            BattleEvent::TurnSlotStarted { slot_index, .. } => {
                self.turn_tracker.start_slot(*slot_index);
            }
            BattleEvent::TurnStarted {
                combatant_id,
                movement_in_feet,
            } => {
                self.turn_tracker
                    .start_turn(*combatant_id, *movement_in_feet);
                self.roster.forget_traits_used_this_turn();
                self.active_areas.start_turn_of(*combatant_id);
            }
            BattleEvent::ActionUsed { combatant_id } | BattleEvent::ActionLost { combatant_id } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_action_used();
                }
            }
            BattleEvent::ActionRegained { combatant_id } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.regain_action();
                }
            }
            BattleEvent::BonusActionUsed { combatant_id }
            | BattleEvent::BonusActionLost { combatant_id } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_bonus_action_used();
                }
            }
            BattleEvent::MultiattackProgressed {
                combatant_id,
                remaining_attacks,
            } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_attacks(remaining_attacks.clone());
                }
            }
            BattleEvent::ActionOptionExpended {
                combatant_id,
                action_option,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.expend(*action_option);
                }
            }
            BattleEvent::RechargeRolled {
                combatant_id,
                action_option,
                is_regained,
                ..
            } => {
                if *is_regained && let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.regain(*action_option);
                }
            }
            BattleEvent::SpellSlotExpended {
                combatant_id,
                slot_level,
                remaining_count,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_spell_slot_count(*slot_level, *remaining_count);
                }
            }
            BattleEvent::SpellCast {
                caster_id,
                spell_cast,
                ..
            } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*caster_id) {
                    active_turn.add_spell_cast(*spell_cast);
                }
            }
            BattleEvent::ActiveEffectStarted {
                target_id,
                active_effect,
            } => {
                if let Some(target) = self.roster.find_mut(*target_id) {
                    target.start_effect(active_effect.clone());
                }
            }
            BattleEvent::SpellRepeated {
                source, target_ids, ..
            } => {
                if let Some(caster) = self.roster.find_mut(source.combatant_id) {
                    caster.remember_spell_targets(*source, target_ids);
                }
            }
            BattleEvent::ActiveEffectEnded { target_id, source } => {
                if let Some(target) = self.roster.find_mut(*target_id) {
                    target.end_effect(*source);
                }
            }
            BattleEvent::AreaAppeared { active_area } => {
                self.active_areas.add(active_area.as_ref().clone());
            }
            BattleEvent::AreaEnded { area_id, .. } => {
                self.active_areas.remove(*area_id);
            }
            BattleEvent::AreaMoved {
                area_id, placement, ..
            } => {
                self.active_areas.place(*area_id, *placement, true);
            }
            BattleEvent::AreaCarried {
                area_id, placement, ..
            } => {
                self.active_areas.place(*area_id, *placement, false);
            }
            BattleEvent::AreaEntered {
                area_id,
                combatant_id,
                ..
            } => {
                self.active_areas.add_occupant(*area_id, *combatant_id);
            }
            BattleEvent::AreaLeft {
                area_id,
                combatant_id,
                ..
            } => {
                self.active_areas.remove_occupant(*area_id, *combatant_id);
            }
            BattleEvent::AreaTookEffect {
                area_id,
                combatant_id,
                ..
            } => {
                self.active_areas.mark_affected(*area_id, *combatant_id);
            }
            BattleEvent::ConcentrationStarted {
                combatant_id,
                concentration,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_concentration(Some(*concentration));
                }
            }
            BattleEvent::ConcentrationEnded { combatant_id, .. } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_concentration(None);
                }
            }
            BattleEvent::ActionInterrupted {
                pending_action,
                offers,
            } => {
                self.interrupted_action = Some(InterruptedAction::new(
                    pending_action.as_ref().clone(),
                    offers.clone(),
                ));
            }
            BattleEvent::AttackResumed { .. } | BattleEvent::SpellResumed { .. } => {
                self.interrupted_action = None;
            }
            BattleEvent::ReactionUsed { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_has_used_reaction(true);
                }
                self.stop_awaiting_reaction_of(*combatant_id);
            }
            BattleEvent::AttackParried {
                armor_class_bonus, ..
            } => {
                if let Some(interrupted_action) = &mut self.interrupted_action {
                    interrupted_action.add_parry_bonus(*armor_class_bonus);
                }
            }
            BattleEvent::ReactionDeclined { combatant_id }
            | BattleEvent::ReactionOfferWithdrawn { combatant_id } => {
                self.stop_awaiting_reaction_of(*combatant_id);
            }
            BattleEvent::ReactionRegained { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_has_used_reaction(false);
                }
            }
            BattleEvent::CombatantMoved {
                combatant_id,
                path,
                destination,
                remaining_movement_in_feet,
                ..
            } => {
                if let Some(combatant) = self.roster.find(*combatant_id)
                    && let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id)
                {
                    active_turn.add_walked_path(combatant.position(), path);
                }
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_position(*destination);
                }
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_movement(*remaining_movement_in_feet);
                }
            }
            BattleEvent::MoveInterrupted {
                combatant_id,
                movement_source,
                remaining_steps,
                offers,
            } => {
                self.interrupted_move = Some(InterruptedMove::new(
                    *combatant_id,
                    *movement_source,
                    remaining_steps.clone(),
                    offers.clone(),
                ));
            }
            BattleEvent::MoveResumed { .. } | BattleEvent::MoveStopped { .. } => {
                self.interrupted_move = None;
            }
            BattleEvent::Disengaged { combatant_id } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.mark_disengaged();
                }
            }
            BattleEvent::Dashed {
                combatant_id,
                remaining_movement_in_feet,
                ..
            } => {
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_movement(*remaining_movement_in_feet);
                }
            }
            BattleEvent::DodgeStarted { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_is_dodging(true);
                }
            }
            BattleEvent::DodgeEnded { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_is_dodging(false);
                }
            }
            BattleEvent::HelpGiven {
                combatant_id,
                target_id,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_help_target_id(Some(*target_id));
                }
            }
            BattleEvent::HelpUsed { combatant_id } | BattleEvent::HelpExpired { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_help_target_id(None);
                }
            }
            BattleEvent::HideAttempted {
                combatant_id,
                stealth_total,
                is_hidden,
                ..
            } => {
                let hiding_stealth_total: Option<i64> = if *is_hidden {
                    Some(*stealth_total)
                } else {
                    None
                };
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_hiding_stealth_total(hiding_stealth_total);
                }
            }
            BattleEvent::FieldOfViewHidingChanged { is_enabled } => {
                self.is_field_of_view_hiding_enabled = *is_enabled;
            }
            BattleEvent::HidingEnded { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_hiding_stealth_total(None);
                }
            }
            BattleEvent::ActionReadied {
                combatant_id,
                readied_action,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_readied_action(Some(readied_action.clone()));
                }
            }
            BattleEvent::ReadiedActionTriggered { combatant_id } => {
                self.triggered_combatant_id = Some(*combatant_id);
            }
            BattleEvent::ReadiedActionTaken { combatant_id }
            | BattleEvent::ReadiedActionExpired { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_readied_action(None);
                }
                self.stop_awaiting_reaction_of(*combatant_id);
            }
            BattleEvent::ConditionApplied {
                combatant_id,
                condition,
                ending,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.add_condition(ActiveCondition::new(*condition, ending.clone()));
                }
            }
            BattleEvent::BindingDamaged {
                bound_combatant_id,
                condition,
                remaining_hit_points,
                ..
            } => {
                if let Some(combatant) = self.roster.find_mut(*bound_combatant_id) {
                    combatant.set_binding_hit_points(*condition, *remaining_hit_points);
                }
            }
            BattleEvent::ConditionPrevented { .. } => {}
            BattleEvent::ConditionRemoved {
                combatant_id,
                condition,
                ..
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.remove_condition(*condition);
                }
            }
            BattleEvent::ExhaustionLevelChanged {
                combatant_id,
                exhaustion_level,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_exhaustion(Exhaustion::new(*exhaustion_level));
                }
            }
            BattleEvent::MaximumHitPointsChanged {
                combatant_id,
                maximum_hit_points,
                remaining_hit_points,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_maximum_hit_points(*maximum_hit_points);
                    combatant.set_current_hit_points(*remaining_hit_points);
                }
            }
            BattleEvent::StoodUp {
                combatant_id,
                remaining_movement_in_feet,
                ..
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.remove_condition(Condition::Prone);
                }
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.set_remaining_movement(*remaining_movement_in_feet);
                }
            }
            BattleEvent::AttackRolled {
                attacker_id,
                action_option,
                ..
            } => {
                if let ActionOption::Attack { .. } = action_option
                    && let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*attacker_id)
                {
                    active_turn.mark_attacked();
                }
            }
            BattleEvent::TraitUsed {
                combatant_id,
                creature_trait,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.mark_trait_used(creature_trait.clone());
                }
            }
            BattleEvent::ResourceSpent {
                combatant_id,
                resource,
                remaining_count,
            }
            | BattleEvent::ResourceRegained {
                combatant_id,
                resource,
                remaining_count,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_resource_count(resource, *remaining_count);
                }
            }
            BattleEvent::ManeuverAttempted { .. } | BattleEvent::ContestRolled { .. } => {}
            BattleEvent::CombatantPushed {
                combatant_id,
                destination,
            }
            | BattleEvent::CombatantDragged {
                combatant_id,
                destination,
            }
            | BattleEvent::CombatantTeleported {
                combatant_id,
                destination,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_position(*destination);
                }
            }
            BattleEvent::TemporaryHitPointsGained {
                combatant_id,
                temporary_hit_points,
                ..
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_temporary_hit_points(*temporary_hit_points);
                }
            }
            BattleEvent::BindingAttackRolled { .. }
            | BattleEvent::BreakFreeAttempted { .. }
            | BattleEvent::SpecialActionUsed { .. }
            | BattleEvent::SpellBlocked { .. }
            | BattleEvent::HitPointPoolRolled { .. }
            | BattleEvent::SavingThrowRolled { .. }
            | BattleEvent::SavingThrowFailedAutomatically { .. } => {}
            BattleEvent::DamageDealt {
                target_id,
                damage_parts,
                remaining_hit_points,
                remaining_temporary_hit_points,
                ..
            } => {
                if let Some(target) = self.roster.find_mut(*target_id) {
                    target.set_current_hit_points(*remaining_hit_points);
                    target.set_temporary_hit_points(*remaining_temporary_hit_points);
                    target.stop_regeneration_after(damage_parts);
                }
            }
            BattleEvent::HitPointsRestored {
                combatant_id,
                remaining_hit_points,
                ..
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_current_hit_points(*remaining_hit_points);
                }
            }
            BattleEvent::DeathSavingThrowRolled { .. } => {}
            BattleEvent::LifeStateChanged {
                combatant_id,
                life_state,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_life_state(*life_state);
                }
                if *life_state == LifeState::Dead {
                    self.active_areas.remove_occupant_everywhere(*combatant_id);
                }
            }
            BattleEvent::AttackBonusChanged {
                combatant_id,
                attack_index,
                attack_bonus,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.set_attack_bonus(*attack_index, *attack_bonus);
                }
            }
            BattleEvent::CombatantAdjusted {
                combatant_id,
                adjustment,
            } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.adjust(adjustment);
                }
                if let Some(active_turn) = self.turn_tracker.find_active_turn_mut(*combatant_id) {
                    active_turn.adjust(adjustment);
                }
            }
            BattleEvent::CombatantRestored { combatant_id } => {
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.restore();
                }
            }
            BattleEvent::CombatantSentAway { combatant_id } => {
                self.roster.send_away(*combatant_id);
                self.active_areas.remove_occupant_everywhere(*combatant_id);
            }
            BattleEvent::CombatantBroughtBack {
                combatant_id,
                position,
            } => {
                self.roster.bring_back(*combatant_id, *position);
            }
            BattleEvent::FreeActionStarted { combatant_id } => {
                self.turn_tracker.start_free_turn(*combatant_id);
            }
            BattleEvent::FreeActionEnded { .. } => {
                self.turn_tracker.end_free_turn();
            }
            BattleEvent::AutomaticEndingChanged { is_enabled } => {
                self.is_ending_automatic = *is_enabled;
            }
            BattleEvent::BattleResumed => {
                self.phase = BattlePhase::InProgress;
            }
            BattleEvent::CheckRolled { .. }
            | BattleEvent::DiceRolled { .. }
            | BattleEvent::EffectImprovised { .. } => {}
            BattleEvent::TurnEnded { combatant_id } => {
                self.turn_tracker.end_turn(*combatant_id);
                if let Some(combatant) = self.roster.find_mut(*combatant_id) {
                    combatant.allow_regeneration();
                }
            }
            BattleEvent::BattleEnded { winning_side_id } => {
                self.phase = BattlePhase::Ended {
                    winning_side_id: *winning_side_id,
                };
                self.interrupted_action = None;
                self.interrupted_move = None;
                self.triggered_combatant_id = None;
            }
        }
    }

    fn stop_awaiting_reaction_of(&mut self, combatant_id: CombatantID) {
        if let Some(interrupted_action) = &mut self.interrupted_action {
            interrupted_action.remove_offer_to(combatant_id);
        }
        if let Some(interrupted_move) = &mut self.interrupted_move {
            interrupted_move.remove_offer_to(combatant_id);
        }
        if self.triggered_combatant_id == Some(combatant_id) {
            self.triggered_combatant_id = None;
        }
    }
}
