use crate::actions::{ReadiedAction, ReadiedResponse};
use crate::attacks::AttackDefinition;
use crate::battlefields::Position;
use crate::combat::{Battle, BattleEvent, MovementSource, PlannedMove, RuleViolation};
use crate::combatants::{Combatant, CombatantID};

impl Battle {
    pub(super) fn resolve_ready(
        &mut self,
        combatant_id: CombatantID,
        readied_action: ReadiedAction,
    ) -> Result<(), RuleViolation> {
        self.require_action(combatant_id)?;
        if let ReadiedResponse::Attack { attack_index } = readied_action.response {
            self.require_ready_attack(combatant_id, attack_index)?;
        }

        self.record(BattleEvent::ActionUsed { combatant_id });
        self.record(BattleEvent::ActionReadied {
            combatant_id,
            readied_action,
        });
        Ok(())
    }

    pub(super) fn resolve_trigger_readied_action(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.state.require_no_awaited_reaction()?;

        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.readied_action().is_none() {
            return Err(RuleViolation::NothingReadied { combatant_id });
        }
        if self
            .state
            .turn_tracker()
            .find_active_turn(combatant_id)
            .is_some()
        {
            return Err(RuleViolation::StillTakingItsTurn { combatant_id });
        }
        if !combatant.can_take_reaction() {
            return Err(RuleViolation::ReactionUnavailable { combatant_id });
        }

        self.record(BattleEvent::ReadiedActionTriggered { combatant_id });
        Ok(())
    }

    pub(super) fn resolve_take_readied_attack(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let attack_index: usize = match self.require_triggered_response(combatant_id)? {
            ReadiedResponse::Attack { attack_index } => attack_index,
            ReadiedResponse::Move => {
                return Err(RuleViolation::DifferentActionReadied { combatant_id });
            }
        };
        let attack: AttackDefinition = self.require_ready_attack(combatant_id, attack_index)?;
        self.require_target_open_to_harm(combatant_id, target_id)?;
        self.require_target_in_reach(combatant_id, target_id, &attack)?;

        self.record(BattleEvent::ReactionUsed { combatant_id });
        self.record(BattleEvent::ReadiedActionTaken { combatant_id });
        self.make_attack(combatant_id, target_id, attack_index, &attack);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn resolve_take_readied_move(
        &mut self,
        combatant_id: CombatantID,
        waypoints: &[Position],
    ) -> Result<(), RuleViolation> {
        if self.require_triggered_response(combatant_id)? != ReadiedResponse::Move {
            return Err(RuleViolation::DifferentActionReadied { combatant_id });
        }
        let speed_in_feet: u32 =
            self.state.roster()[combatant_id].speed_in_feet(self.state.ruleset());
        let planned_move: PlannedMove = self.plan_walk(combatant_id, waypoints, speed_in_feet)?;

        self.record(BattleEvent::ReactionUsed { combatant_id });
        self.record(BattleEvent::ReadiedActionTaken { combatant_id });
        self.walk(
            combatant_id,
            planned_move.steps(),
            0,
            MovementSource::SpecialMove,
        );
        Ok(())
    }

    pub(super) fn withdraw_lost_trigger(&mut self) {
        if let Some(combatant_id) = self.state.triggered_combatant_id()
            && !self.state.roster()[combatant_id].can_take_reaction()
        {
            self.record(BattleEvent::ReactionOfferWithdrawn { combatant_id });
        }
    }

    fn require_triggered_response(
        &self,
        combatant_id: CombatantID,
    ) -> Result<ReadiedResponse, RuleViolation> {
        self.state.require_in_progress()?;
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        match combatant.readied_action() {
            Some(readied_action) if self.state.triggered_combatant_id() == Some(combatant_id) => {
                Ok(readied_action.response)
            }
            _ => Err(RuleViolation::NoReactionOffered { combatant_id }),
        }
    }
}
