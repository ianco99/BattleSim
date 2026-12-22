use crate::actions::{ActionCost, BasicAction};
use crate::combat::{Battle, BattleEvent, RuleViolation, TurnState};
use crate::combatants::CombatantID;

impl Battle {
    pub(super) fn resolve_dash(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        let active_turn: TurnState =
            self.require_basic_action(combatant_id, BasicAction::Dash, action_cost)?;
        let extra_movement_in_feet: u32 = self.state.roster()[combatant_id].speed_in_feet();

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::Dashed {
            combatant_id,
            extra_movement_in_feet,
            remaining_movement_in_feet: active_turn
                .remaining_movement_in_feet()
                .saturating_add(extra_movement_in_feet),
        });
        Ok(())
    }

    pub(super) fn resolve_disengage(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Disengage, action_cost)?;

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::Disengaged { combatant_id });
        Ok(())
    }

    fn require_basic_action(
        &self,
        combatant_id: CombatantID,
        basic_action: BasicAction,
        action_cost: ActionCost,
    ) -> Result<TurnState, RuleViolation> {
        let active_turn: TurnState = self.state.require_turn_of(combatant_id)?;

        match action_cost {
            ActionCost::Action => {
                if active_turn.has_used_action() {
                    return Err(RuleViolation::ActionAlreadyUsed { combatant_id });
                }
            }
            ActionCost::BonusAction => {
                if !self.state.roster()[combatant_id].can_take_as_bonus_action(basic_action) {
                    return Err(RuleViolation::NotABonusAction {
                        combatant_id,
                        basic_action,
                    });
                }
                if active_turn.has_used_bonus_action() {
                    return Err(RuleViolation::BonusActionAlreadyUsed { combatant_id });
                }
            }
        }

        Ok(active_turn)
    }

    fn record_action_cost(&mut self, combatant_id: CombatantID, action_cost: ActionCost) {
        match action_cost {
            ActionCost::Action => self.record(BattleEvent::ActionUsed { combatant_id }),
            ActionCost::BonusAction => self.record(BattleEvent::BonusActionUsed { combatant_id }),
        }
    }
}
