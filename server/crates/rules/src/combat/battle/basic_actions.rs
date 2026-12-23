use crate::actions::{ActionCost, BasicAction};
use crate::combat::{Battle, BattleEvent, RuleViolation, TurnState};
use crate::combatants::{CheckKind, Combatant, CombatantID, LifeState, Skill};
use crate::dice::{AdvantageState, D20Roll};
use crate::rulesets::Ruleset;

impl Battle {
    const HELP_DISTANCE_IN_FEET: u32 = 5;
    const DIFFICULTY_CLASS_TO_STABILIZE: u32 = 10;

    pub(super) fn resolve_dash(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Dash, action_cost)?;

        self.record_action_cost(combatant_id, action_cost);
        self.dash(combatant_id);
        Ok(())
    }

    fn dash(&mut self, combatant_id: CombatantID) {
        let remaining_movement_in_feet: u32 =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn.remaining_movement_in_feet(),
                None => return,
            };
        let extra_movement_in_feet: u32 =
            self.state.roster()[combatant_id].speed_in_feet(self.state.ruleset());
        self.record(BattleEvent::Dashed {
            combatant_id,
            extra_movement_in_feet,
            remaining_movement_in_feet: remaining_movement_in_feet
                .saturating_add(extra_movement_in_feet),
        });
    }

    pub(super) fn take_basic_action_for_free(
        &mut self,
        combatant_id: CombatantID,
        basic_action: BasicAction,
    ) {
        match basic_action {
            BasicAction::Dash => self.dash(combatant_id),
            BasicAction::Disengage => self.record(BattleEvent::Disengaged { combatant_id }),
            BasicAction::Dodge => {
                self.record(BattleEvent::DodgeStarted { combatant_id });
                self.end_lost_dodges();
            }
            BasicAction::Hide => self.attempt_to_hide(combatant_id),
            BasicAction::Help => {}
        }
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

    pub(super) fn resolve_dodge(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Dodge, action_cost)?;

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::DodgeStarted { combatant_id });
        self.end_lost_dodges();
        Ok(())
    }

    pub(super) fn resolve_help(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Help, action_cost)?;

        self.require_living_enemy(combatant_id, target_id)?;
        let distance_in_feet: u32 = self.state.distance_between(combatant_id, target_id);
        if distance_in_feet > Battle::HELP_DISTANCE_IN_FEET && !self.is_acting_freely(combatant_id)
        {
            return Err(RuleViolation::TargetTooFarToHelpAgainst {
                target_id,
                distance_in_feet,
            });
        }

        self.record_action_cost(combatant_id, action_cost);
        self.record(BattleEvent::HelpGiven {
            combatant_id,
            target_id,
        });
        Ok(())
    }

    pub(super) fn resolve_hide(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) -> Result<(), RuleViolation> {
        self.require_basic_action(combatant_id, BasicAction::Hide, action_cost)?;
        if self.state.is_field_of_view_hiding_enabled()
            && let Some(observer_id) = self.state.enemy_with_a_view_of(combatant_id)
        {
            return Err(RuleViolation::InPlainSight {
                combatant_id,
                observer_id,
            });
        }

        self.record_action_cost(combatant_id, action_cost);
        self.attempt_to_hide(combatant_id);
        Ok(())
    }

    pub(super) fn resolve_stabilize(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.require_action(combatant_id)?;
        let target: &Combatant = self.state.roster().require(target_id)?;
        if !matches!(target.life_state(), LifeState::Dying { .. }) {
            return Err(RuleViolation::TargetIsNotDying { target_id });
        }
        self.require_target_within(combatant_id, target_id, Battle::HELP_DISTANCE_IN_FEET)?;

        self.record_action_cost(combatant_id, ActionCost::Action);
        let check_total: i64 = self.roll_check(
            combatant_id,
            CheckKind::Skill {
                skill: Skill::Medicine,
            },
            Some(Battle::DIFFICULTY_CLASS_TO_STABILIZE),
        );
        if check_total >= i64::from(Battle::DIFFICULTY_CLASS_TO_STABILIZE) {
            self.stabilize(target_id);
        }
        Ok(())
    }

    fn attempt_to_hide(&mut self, combatant_id: CombatantID) {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let stealth_bonus: i64 =
            combatant.skill_bonus(Skill::Stealth) - i64::from(combatant.d20_penalty(ruleset));
        let advantage_state: AdvantageState = combatant.ability_check_advantage_state(ruleset);
        let stealth_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        let stealth_total: i64 = i64::from(stealth_roll.kept_die_result()) + stealth_bonus;
        let is_hidden: bool = self.state.can_fool_an_enemy(combatant_id, stealth_total);
        self.record(BattleEvent::HideAttempted {
            combatant_id,
            stealth_roll,
            stealth_bonus,
            stealth_total,
            is_hidden,
        });
    }

    pub(super) fn require_living_enemy(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        let target: &Combatant = self.state.roster().require(target_id)?;
        if target.side_id() == combatant.side_id() {
            return Err(RuleViolation::TargetIsNotAnEnemy {
                combatant_id,
                target_id,
            });
        }
        if target.life_state() == LifeState::Dead {
            return Err(RuleViolation::TargetIsDead { target_id });
        }
        Ok(())
    }

    pub(super) fn require_turn_to_act(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&TurnState, RuleViolation> {
        let active_turn: &TurnState = self.state.require_turn_of(combatant_id)?;
        if !self.state.roster()[combatant_id].can_act() && !self.is_acting_freely(combatant_id) {
            return Err(RuleViolation::Incapacitated { combatant_id });
        }
        Ok(active_turn)
    }

    pub(super) fn require_action(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&TurnState, RuleViolation> {
        let active_turn: &TurnState = self.require_turn_to_act(combatant_id)?;
        if active_turn.has_used_action() {
            return Err(RuleViolation::ActionAlreadyUsed { combatant_id });
        }
        Ok(active_turn)
    }

    pub(super) fn require_unused_bonus_action(
        &self,
        combatant_id: CombatantID,
    ) -> Result<&TurnState, RuleViolation> {
        let active_turn: &TurnState = self.require_turn_to_act(combatant_id)?;
        if active_turn.has_used_bonus_action() {
            return Err(RuleViolation::BonusActionAlreadyUsed { combatant_id });
        }
        Ok(active_turn)
    }

    fn require_bonus_action(
        &self,
        combatant_id: CombatantID,
        basic_action: BasicAction,
    ) -> Result<&TurnState, RuleViolation> {
        let active_turn: &TurnState = self.require_unused_bonus_action(combatant_id)?;
        if !self.state.roster()[combatant_id].can_take_as_bonus_action(basic_action)
            && !self.is_acting_freely(combatant_id)
        {
            return Err(RuleViolation::NotABonusAction {
                combatant_id,
                basic_action,
            });
        }
        Ok(active_turn)
    }

    fn require_basic_action(
        &self,
        combatant_id: CombatantID,
        basic_action: BasicAction,
        action_cost: ActionCost,
    ) -> Result<&TurnState, RuleViolation> {
        match action_cost {
            ActionCost::Action => self.require_action(combatant_id),
            ActionCost::BonusAction => self.require_bonus_action(combatant_id, basic_action),
        }
    }

    pub(super) fn record_action_cost(
        &mut self,
        combatant_id: CombatantID,
        action_cost: ActionCost,
    ) {
        match action_cost {
            ActionCost::Action => self.record(BattleEvent::ActionUsed { combatant_id }),
            ActionCost::BonusAction => self.record(BattleEvent::BonusActionUsed { combatant_id }),
        }
    }
}
