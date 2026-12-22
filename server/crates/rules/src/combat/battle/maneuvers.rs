use crate::attacks::Multiattack;
use crate::battlefields::OccupiedSpace;
use crate::combat::{Battle, BattleEvent, Maneuver, RuleViolation, TurnState};
use crate::combatants::{
    Ability, Combatant, CombatantID, ContestedCheck, SavingThrow, SavingThrowThreat, Skill,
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
            return !target.can_act() || self.wins_contest(combatant_id, target_id);
        }

        let ability: Ability = if target.saving_throw_bonus(Ability::Dexterity)
            > target.saving_throw_bonus(Ability::Strength)
        {
            Ability::Dexterity
        } else {
            Ability::Strength
        };
        let saving_throw: SavingThrow = SavingThrow {
            ability,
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
                let difficulty_class: Option<u32> = if self.state.ruleset().is_grappling_contested()
                {
                    None
                } else {
                    Some(self.maneuver_difficulty_class(combatant_id))
                };
                self.apply_condition(
                    target_id,
                    Condition::Grappled {
                        grappler_id: combatant_id,
                    },
                    &ConditionDuration::UntilEscaped { difficulty_class },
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

    pub(super) fn escape_grapple(
        &mut self,
        combatant_id: CombatantID,
        condition: Condition,
        difficulty_class: Option<u32>,
    ) {
        let grappler_id: Option<CombatantID> = condition.caused_by();
        let is_free: bool = match (difficulty_class, grappler_id) {
            (None, Some(grappler_id)) => self.wins_contest(combatant_id, grappler_id),
            _ => {
                let skill: Skill = self.state.roster()[combatant_id].best_skill_to_escape();
                self.breaks_free_with(
                    combatant_id,
                    condition,
                    skill,
                    difficulty_class.unwrap_or(0),
                )
            }
        };
        if is_free {
            self.end_condition(combatant_id, condition);
        }
    }

    fn wins_contest(&mut self, challenger_id: CombatantID, defender_id: CombatantID) -> bool {
        let challenger_skill: Skill = if self.is_grappled_by(challenger_id, defender_id) {
            self.state.roster()[challenger_id].best_skill_to_escape()
        } else {
            Skill::Athletics
        };
        let defender_skill: Skill = if self.is_grappled_by(challenger_id, defender_id) {
            Skill::Athletics
        } else {
            self.state.roster()[defender_id].best_skill_to_escape()
        };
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

    pub(super) fn roll_contested_check(
        &mut self,
        combatant_id: CombatantID,
        skill: Skill,
    ) -> ContestedCheck {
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
