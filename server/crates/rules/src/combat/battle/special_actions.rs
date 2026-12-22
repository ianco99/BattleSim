use crate::actions::{ActionOption, Recharge, SpecialActionDefinition};
use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Combatant, CombatantID};
use crate::effects::EffectContext;

impl Battle {
    //TODO: Special actions that cover an area
    pub(super) fn resolve_use_special_action(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        special_action_index: usize,
    ) -> Result<(), RuleViolation> {
        self.require_action(combatant_id)?;
        let action_option: ActionOption = ActionOption::SpecialAction {
            special_action_index,
        };
        let special_action: SpecialActionDefinition = self
            .state
            .roster()
            .require_special_action(combatant_id, special_action_index)?;
        self.require_recharged(combatant_id, action_option)?;
        self.require_target_open_to_harm(combatant_id, target_id)?;

        self.require_target_within(combatant_id, target_id, special_action.range_in_feet)?;
        self.require_target_in_sight(combatant_id, target_id)?;

        self.record(BattleEvent::ActionUsed { combatant_id });
        self.record(BattleEvent::SpecialActionUsed {
            combatant_id,
            target_id,
            special_action_index,
        });
        self.expend_if_it_recharges(combatant_id, action_option);
        let first_new_event_index: usize = self.event_log.len();
        self.apply_effects(
            &special_action.effects,
            EffectContext::without_attack_roll(combatant_id, target_id),
        );
        self.test_concentration_after_damage_since(first_new_event_index);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn require_recharged(
        &self,
        combatant_id: CombatantID,
        action_option: ActionOption,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.has_expended(action_option) {
            return Err(RuleViolation::NotRechargedYet {
                combatant_id,
                action_option,
            });
        }
        Ok(())
    }

    pub(super) fn require_target_within(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        range_in_feet: u32,
    ) -> Result<(), RuleViolation> {
        let distance_in_feet: u32 = self.state.distance_between(combatant_id, target_id);
        if distance_in_feet > range_in_feet {
            return Err(RuleViolation::TargetBeyondRange {
                target_id,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    pub(super) fn require_target_in_sight(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        let target: &Combatant = self.state.roster().require(target_id)?;
        if !combatant.can_see(target, self.state.ruleset()) {
            return Err(RuleViolation::CannotSeeTarget {
                combatant_id,
                target_id,
            });
        }
        Ok(())
    }

    pub(super) fn expend_if_it_recharges(
        &mut self,
        combatant_id: CombatantID,
        action_option: ActionOption,
    ) {
        if self.state.roster()[combatant_id]
            .recharge_of(action_option)
            .is_some()
        {
            self.record(BattleEvent::ActionOptionExpended {
                combatant_id,
                action_option,
            });
        }
    }

    pub(super) fn roll_recharges(&mut self, combatant_id: CombatantID) {
        let expended_action_options: Vec<ActionOption> = self.state.roster()[combatant_id]
            .expended_action_options()
            .to_vec();
        for action_option in expended_action_options {
            let recharge: Recharge =
                match self.state.roster()[combatant_id].recharge_of(action_option) {
                    Some(recharge) => recharge,
                    None => continue,
                };
            let die_result: u32 = self.dice_roller.roll_die(Recharge::DIE_SIDES);
            self.record(BattleEvent::RechargeRolled {
                combatant_id,
                action_option,
                recharge,
                die_result,
                is_regained: recharge.is_regained_with(die_result),
            });
        }
    }
}
