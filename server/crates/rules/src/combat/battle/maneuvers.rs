use crate::attacks::Multiattack;
use crate::battlefields::OccupiedSpace;
use crate::combat::{Battle, BattleEvent, Maneuver, RuleViolation, TurnState};
use crate::combatants::{
    Ability, AbilityCheck, Combatant, CombatantID, ContestedCheck, SavingThrow, SavingThrowThreat,
    Skill,
};
use crate::conditions::{Condition, ConditionDuration, ConditionKind};
use crate::dice::{AdvantageState, D20Roll};
use crate::effects::EffectEndTrigger;
use crate::rulesets::Ruleset;

impl Battle {
    const MANEUVER_BASE_DIFFICULTY_CLASS: i64 = 8;
    const SHOVE_DISTANCE_IN_FEET: u32 = 5;
    const LARGEST_SIZE_DIFFERENCE_FOR_MANEUVERS: u32 = 1;

    pub(super) fn resolve_maneuver(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    ) -> Result<(), RuleViolation> {
        self.require_time_for_maneuver(combatant_id)?;
        self.require_target_for_maneuver(combatant_id, target_id, maneuver)?;

        self.record_maneuver_use(combatant_id);
        self.record(BattleEvent::ManeuverAttempted {
            combatant_id,
            target_id,
            maneuver,
        });
        self.end_effects_when(combatant_id, EffectEndTrigger::TargetAttacks);
        if self.overpowers(combatant_id, target_id, maneuver) {
            self.complete_maneuver(combatant_id, target_id, maneuver);
        }
        self.settle_consequences();
        Ok(())
    }

    fn require_time_for_maneuver(&self, combatant_id: CombatantID) -> Result<(), RuleViolation> {
        let active_turn: &TurnState = self.require_turn_to_act(combatant_id)?;
        if !active_turn.remaining_attacks().is_tradable_for_maneuver() {
            self.require_action(combatant_id)?;
        }
        Ok(())
    }

    fn require_target_for_maneuver(
        &self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    ) -> Result<(), RuleViolation> {
        if combatant_id == target_id {
            return Err(RuleViolation::CannotTargetItself { combatant_id });
        }
        self.require_target_open_to_harm(combatant_id, target_id)?;
        self.require_target_within(
            combatant_id,
            target_id,
            OccupiedSpace::SMALLEST_SIDE_IN_FEET,
        )?;

        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let target: &Combatant = &self.state.roster()[target_id];
        if target.stat_block().size > combatant.stat_block().size
            && target
                .stat_block()
                .size
                .steps_apart(combatant.stat_block().size)
                > Battle::LARGEST_SIZE_DIFFERENCE_FOR_MANEUVERS
            && !self.is_acting_freely(combatant_id)
        {
            return Err(RuleViolation::TargetTooLargeForManeuver {
                combatant_id,
                target_id,
            });
        }

        let condition: Condition = match maneuver {
            Maneuver::Grapple => Condition::Grappled {
                grappler_id: combatant_id,
            },
            Maneuver::KnockProne => Condition::Prone,
            Maneuver::PushAway => return Ok(()),
        };
        if target.conditions().has(condition) {
            return Err(RuleViolation::AlreadyHasCondition {
                combatant_id: target_id,
                condition,
            });
        }
        if target.is_immune_to(condition) {
            return Err(RuleViolation::ImmuneToCondition {
                combatant_id: target_id,
                condition,
            });
        }
        Ok(())
    }

    fn record_maneuver_use(&mut self, combatant_id: CombatantID) {
        let mut available_attacks: Multiattack =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn.remaining_attacks().clone(),
                None => Multiattack::default(),
            };
        if !available_attacks.is_tradable_for_maneuver() {
            self.record(BattleEvent::ActionUsed { combatant_id });
            available_attacks = self.state.roster()[combatant_id]
                .stat_block()
                .multiattack
                .clone();
        }
        if available_attacks.is_tradable_for_maneuver() {
            self.record(BattleEvent::MultiattackProgressed {
                combatant_id,
                remaining_attacks: available_attacks.after_maneuver(),
            });
        }
    }

    fn overpowers(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    ) -> bool {
        let target: &Combatant = &self.state.roster()[target_id];
        if self.state.ruleset().is_grappling_contested() {
            let resisting_skill: Skill = target.best_skill_against_maneuvers();
            return !target.can_act()
                || self.wins_contest(combatant_id, Skill::Athletics, target_id, resisting_skill);
        }

        let saving_throw: SavingThrow = SavingThrow {
            ability: target.best_ability_to_resist_grapples(),
            difficulty_class: self.maneuver_difficulty_class(combatant_id),
        };
        let conditions: Vec<ConditionKind> = match maneuver {
            Maneuver::Grapple => vec![ConditionKind::Grappled],
            Maneuver::KnockProne => vec![ConditionKind::Prone],
            Maneuver::PushAway => Vec::new(),
        };
        !self.roll_saving_throw(
            target_id,
            saving_throw,
            &SavingThrowThreat {
                is_magical: false,
                conditions,
            },
        )
    }

    fn maneuver_difficulty_class(&self, combatant_id: CombatantID) -> u32 {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let difficulty_class: i64 = Battle::MANEUVER_BASE_DIFFICULTY_CLASS
            + combatant
                .stat_block()
                .ability_scores
                .modifier(Ability::Strength)
            + i64::from(combatant.stat_block().proficiency_bonus);
        u32::try_from(difficulty_class).unwrap_or(0)
    }

    fn complete_maneuver(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    ) {
        match maneuver {
            Maneuver::Grapple => {
                self.apply_condition(
                    target_id,
                    Condition::Grappled {
                        grappler_id: combatant_id,
                    },
                    &ConditionDuration::UntilEscaped {
                        difficulty_class: None,
                    },
                    combatant_id,
                );
            }
            Maneuver::KnockProne => self.apply_condition(
                target_id,
                Condition::Prone,
                &ConditionDuration::UntilRemoved,
                combatant_id,
            ),
            Maneuver::PushAway => {
                self.push(target_id, combatant_id, Battle::SHOVE_DISTANCE_IN_FEET);
            }
        }
    }

    pub(super) fn escape_difficulty_class(
        &self,
        holder_id: CombatantID,
        condition: Condition,
    ) -> Option<u32> {
        if self.state.ruleset().is_grappling_contested() && condition.caused_by().is_some() {
            return None;
        }
        Some(self.maneuver_difficulty_class(holder_id))
    }

    pub(super) fn escapes_hold(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
        difficulty_class: Option<u32>,
    ) -> bool {
        let escaping_skill: Skill =
            self.state.roster()[combatant_id].best_skill_against_maneuvers();
        if let (None, Some(grappler_id)) = (difficulty_class, condition.caused_by()) {
            self.record(BattleEvent::ActionUsed { combatant_id });
            return self.wins_contest(combatant_id, escaping_skill, grappler_id, Skill::Athletics);
        }

        self.attempt_to_break_free(
            combatant_id,
            condition,
            AbilityCheck {
                ability: escaping_skill.ability(),
                difficulty_class: difficulty_class.unwrap_or(0),
                skill: Some(escaping_skill),
            },
        )
    }

    fn wins_contest(
        &mut self,
        challenger_id: CombatantID,
        challenger_skill: Skill,
        defender_id: CombatantID,
        defender_skill: Skill,
    ) -> bool {
        let challenger_check: ContestedCheck =
            self.roll_contested_check(challenger_id, challenger_skill);
        let defender_check: ContestedCheck = self.roll_contested_check(defender_id, defender_skill);
        let is_challenger_successful: bool =
            challenger_check.check_total > defender_check.check_total;
        self.record(BattleEvent::ContestRolled {
            challenger_check,
            defender_check,
            is_challenger_successful,
        });
        is_challenger_successful
    }

    pub(super) fn is_grappled_by(
        &self,
        combatant_id: CombatantID,
        grappler_id: CombatantID,
    ) -> bool {
        self.state.roster()[combatant_id]
            .conditions()
            .has(Condition::Grappled { grappler_id })
    }

    fn roll_contested_check(&mut self, combatant_id: CombatantID, skill: Skill) -> ContestedCheck {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let check_bonus: i64 =
            combatant.skill_bonus(skill) - i64::from(combatant.d20_penalty(ruleset));
        let advantage_state: AdvantageState = combatant.ability_check_advantage_state(ruleset);
        let check_roll: D20Roll = self.roll_d20_for(combatant_id, advantage_state);
        ContestedCheck {
            combatant_id,
            skill,
            check_roll,
            check_bonus,
            check_total: i64::from(check_roll.kept_die_result()) + check_bonus,
        }
    }

    pub(super) fn resolve_release_grapple(
        &mut self,
        combatant_id: CombatantID,
        target_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        self.state.require_no_awaited_reaction()?;
        self.state.roster().require(combatant_id)?;
        let condition: Condition = Condition::Grappled {
            grappler_id: combatant_id,
        };
        if !self
            .state
            .roster()
            .require(target_id)?
            .conditions()
            .has(condition)
        {
            return Err(RuleViolation::DoesNotHaveCondition {
                combatant_id: target_id,
                condition,
            });
        }

        self.end_condition_and_its_effects(target_id, condition);
        self.settle_consequences();
        Ok(())
    }
}
