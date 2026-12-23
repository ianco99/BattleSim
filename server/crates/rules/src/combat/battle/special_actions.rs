use crate::actions::{
    ActionAim, ActionOption, ActionTargeting, Recharge, ResourceCost, SpecialActionCost,
    SpecialActionDefinition,
};
use crate::attacks::Multiattack;
use crate::combat::{
    Battle, BattleEvent, PlannedSpecialAction, RuleViolation, TargetSearch, TurnState,
};
use crate::combatants::{Combatant, CombatantID, ResourcePool};
use crate::effects::{Effect, EffectContext};

impl Battle {
    pub fn plan_special_action(
        &self,
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: &ActionAim,
    ) -> Result<PlannedSpecialAction, RuleViolation> {
        let special_action: SpecialActionDefinition = self
            .state
            .roster()
            .require_special_action(combatant_id, special_action_index)?;
        let action_option: ActionOption = ActionOption::SpecialAction {
            special_action_index,
        };
        self.require_time_for_special_action(combatant_id, &special_action)?;
        self.require_recharged(combatant_id, action_option)?;
        self.require_resource(combatant_id, special_action.resource_cost.as_ref())?;
        if let Some(slot_level) = special_action.spell_slot_level {
            self.require_spell_slot(combatant_id, slot_level)?;
        }

        let maximum_count: u32 = match special_action.targeting {
            ActionTargeting::Creatures { count, .. } => count,
            _ => 1,
        };
        let target_ids: Vec<CombatantID> = self.find_targets(
            TargetSearch {
                combatant_id,
                action_option,
                targeting: special_action.targeting,
                maximum_count,
                range_in_feet: special_action.range_in_feet,
                is_harmful: special_action.is_harmful(),
            },
            aim,
        )?;
        Ok(PlannedSpecialAction {
            special_action,
            target_ids,
        })
    }

    fn require_time_for_special_action(
        &self,
        combatant_id: CombatantID,
        special_action: &SpecialActionDefinition,
    ) -> Result<(), RuleViolation> {
        if self.is_acting_freely(combatant_id) {
            self.require_turn_to_act(combatant_id)?;
            return Ok(());
        }
        match special_action.cost {
            SpecialActionCost::Action => {
                self.require_action_for(combatant_id, &special_action.name)?;
            }
            SpecialActionCost::BonusAction => {
                self.require_unused_bonus_action(combatant_id)?;
            }
            SpecialActionCost::Free => {
                self.require_turn_to_act(combatant_id)?;
            }
            SpecialActionCost::PartOfMultiattack {
                replaced_attack_count,
            } => {
                let available_attacks: Multiattack =
                    self.attacks_available_in_multiattack(combatant_id)?;
                if available_attacks.attack_count() < replaced_attack_count {
                    return Err(RuleViolation::NotEnoughAttacksToReplace { combatant_id });
                }
            }
            SpecialActionCost::Legendary => {
                self.state.require_in_progress()?;
                self.state.require_no_awaited_reaction()?;
                if self
                    .state
                    .turn_tracker()
                    .find_active_turn(combatant_id)
                    .is_some()
                {
                    return Err(RuleViolation::OnlyOutsideOwnTurn { combatant_id });
                }
                if !self.state.roster().require(combatant_id)?.can_act() {
                    return Err(RuleViolation::CannotAct { combatant_id });
                }
            }
        }
        Ok(())
    }

    fn attacks_available_in_multiattack(
        &self,
        combatant_id: CombatantID,
    ) -> Result<Multiattack, RuleViolation> {
        let active_turn: &TurnState = self.require_turn_to_act(combatant_id)?;
        if !active_turn.remaining_attacks().is_empty() {
            return Ok(active_turn.remaining_attacks().clone());
        }
        self.require_action(combatant_id)?;
        Ok(self.state.roster()[combatant_id]
            .stat_block()
            .multiattack
            .clone())
    }

    fn record_part_of_multiattack(
        &mut self,
        combatant_id: CombatantID,
        replaced_attack_count: u32,
    ) {
        let available_attacks: Multiattack =
            match self.attacks_available_in_multiattack(combatant_id) {
                Ok(available_attacks) => available_attacks,
                Err(_) => return,
            };
        let is_starting_the_multiattack: bool =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn.remaining_attacks().is_empty(),
                None => false,
            };
        if is_starting_the_multiattack {
            self.record(BattleEvent::ActionUsed { combatant_id });
        }
        self.record(BattleEvent::MultiattackProgressed {
            combatant_id,
            remaining_attacks: available_attacks.without_attacks(replaced_attack_count),
        });
    }

    pub(super) fn require_resource(
        &self,
        combatant_id: CombatantID,
        resource_cost: Option<&ResourceCost>,
    ) -> Result<(), RuleViolation> {
        let resource_cost: &ResourceCost = match resource_cost {
            Some(resource_cost) => resource_cost,
            None => return Ok(()),
        };
        if self.is_acting_freely(combatant_id) {
            return Ok(());
        }
        let remaining_count: u32 =
            self.state.roster()[combatant_id].resource_count(&resource_cost.resource);
        if remaining_count < resource_cost.amount {
            return Err(RuleViolation::NotEnoughOfResource {
                combatant_id,
                resource: resource_cost.resource.clone(),
                needed_count: resource_cost.amount,
                remaining_count,
            });
        }
        Ok(())
    }

    pub(super) fn spend_resource(
        &mut self,
        combatant_id: CombatantID,
        resource: &str,
        amount: u32,
    ) {
        let remaining_count: u32 = self.state.roster()[combatant_id]
            .resource_count(resource)
            .saturating_sub(amount);
        self.record(BattleEvent::ResourceSpent {
            combatant_id,
            resource: resource.to_string(),
            remaining_count,
        });
    }

    pub(super) fn regain_resources_of_the_turn(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let mut spent_resources: Vec<ResourcePool> = Vec::new();
        for resource in &combatant.stat_block().resources {
            if resource.is_regained_each_turn
                && combatant.resource_count(&resource.name) < resource.maximum
            {
                spent_resources.push(resource.clone());
            }
        }
        for resource in spent_resources {
            self.record(BattleEvent::ResourceRegained {
                combatant_id,
                resource: resource.name,
                remaining_count: resource.maximum,
            });
        }
    }

    pub(super) fn resolve_use_special_action(
        &mut self,
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: ActionAim,
    ) -> Result<(), RuleViolation> {
        let planned_special_action: PlannedSpecialAction =
            self.plan_special_action(combatant_id, special_action_index, &aim)?;
        let special_action: SpecialActionDefinition = planned_special_action.special_action;
        let action_option: ActionOption = ActionOption::SpecialAction {
            special_action_index,
        };

        match special_action.cost {
            SpecialActionCost::Action => {
                self.record_action_with(combatant_id, &special_action.name);
            }
            SpecialActionCost::BonusAction => {
                self.record(BattleEvent::BonusActionUsed { combatant_id });
            }
            SpecialActionCost::PartOfMultiattack {
                replaced_attack_count,
            } => self.record_part_of_multiattack(combatant_id, replaced_attack_count),
            SpecialActionCost::Free | SpecialActionCost::Legendary => {}
        }
        self.record(BattleEvent::SpecialActionUsed {
            combatant_id,
            special_action_index,
            aim: aim.clone(),
            target_ids: planned_special_action.target_ids.clone(),
        });
        self.expend_if_it_recharges(combatant_id, action_option);
        if let Some(resource_cost) = &special_action.resource_cost {
            self.spend_resource(combatant_id, &resource_cost.resource, resource_cost.amount);
        }
        if let Some(slot_level) = special_action.spell_slot_level {
            self.expend_spell_slot(combatant_id, slot_level);
        }

        let mut effects: Vec<Effect> = special_action.all_effects();
        if let ActionTargeting::Area { .. } = special_action.targeting {
            effects = Effect::with_damage_rolled(&effects, &mut self.dice_roller);
        }
        let first_new_event_index: usize = self.event_log.len();
        for target_id in planned_special_action.target_ids {
            self.apply_effects(
                &effects,
                EffectContext::without_attack_roll(combatant_id, action_option, target_id),
            );
        }
        if let ActionAim::Space { position } = aim {
            self.teleport(combatant_id, position);
        }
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
        if combatant.has_expended(action_option) && !self.is_acting_freely(combatant_id) {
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
        if distance_in_feet > range_in_feet && !self.is_acting_freely(combatant_id) {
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
        if !combatant.can_see(target, self.state.ruleset()) && !self.is_acting_freely(combatant_id)
        {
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
