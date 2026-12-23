use crate::actions::{ActionAim, ActionCost, ActionOption};
use crate::combat::{Battle, BattleEvent, PlannedSpell, RuleViolation};
use crate::combatants::{CombatantID, LifeState};
use crate::effects::{EffectSource, LastingEffect, LastingEffectGroup};
use crate::spells::{RepeatTargets, RepeatableSpell, Spell, SpellRepeat, Spellcasting};

impl Battle {
    pub fn plan_spell_repeat(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        aim: &ActionAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        self.require_turn_to_act(caster_id)?;
        let (repeat, repeatable_spell): (SpellRepeat, &RepeatableSpell) =
            self.require_repeatable_spell(caster_id, spell_index)?;
        if self.state.turn_tracker().round() < repeatable_spell.first_round
            && !self.is_acting_freely(caster_id)
        {
            return Err(RuleViolation::SpellRepeatsLater {
                combatant_id: caster_id,
                spell_index,
                round: repeatable_spell.first_round,
            });
        }
        match repeat.cost {
            ActionCost::Action => self.require_action(caster_id)?,
            ActionCost::BonusAction => self.require_unused_bonus_action(caster_id)?,
        };

        let planned_spell: PlannedSpell =
            self.prepare_spell(caster_id, spell_index, repeatable_spell.casting_level, aim)?;
        self.require_repeat_targets(repeat, repeatable_spell, &planned_spell)?;
        Ok(planned_spell)
    }

    pub(super) fn resolve_repeat_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        aim: ActionAim,
    ) -> Result<(), RuleViolation> {
        let planned_spell: PlannedSpell = self.plan_spell_repeat(caster_id, spell_index, &aim)?;
        let (repeat, _): (SpellRepeat, &RepeatableSpell) =
            self.require_repeatable_spell(caster_id, spell_index)?;

        let source: EffectSource = EffectSource::of_spell(caster_id, spell_index);
        self.record(match repeat.cost {
            ActionCost::Action => BattleEvent::ActionUsed {
                combatant_id: caster_id,
            },
            ActionCost::BonusAction => BattleEvent::BonusActionUsed {
                combatant_id: caster_id,
            },
        });
        self.record(BattleEvent::SpellRepeated {
            source,
            aim,
            target_ids: planned_spell.target_ids.clone(),
        });
        if repeat.targets == RepeatTargets::NewOnceFallen {
            self.leave_earlier_targets(source);
        }
        self.resolve_spell(caster_id, spell_index, &planned_spell);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn prepare_idle_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &ActionAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        if *aim != ActionAim::Oneself {
            return Err(RuleViolation::WrongAim {
                combatant_id: caster_id,
                action_option: ActionOption::Spell { spell_index },
            });
        }
        let (spellcasting, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        Ok(self.spell_without_targets(caster_id, spellcasting, spell, casting_level))
    }

    pub(super) fn allow_repeats(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        if planned_spell.spell.repeat.is_none() {
            return;
        }

        let first_round: u32 = if planned_spell.target_ids.is_empty() {
            self.state.turn_tracker().round()
        } else {
            self.state.turn_tracker().round_of_next_turn(caster_id)
        };
        let lasting_effect_group: LastingEffectGroup = LastingEffectGroup {
            effect_id: planned_spell.spell.id.clone(),
            duration: planned_spell.spell.duration,
            effects: vec![LastingEffect::CanRepeatSpell {
                repeatable_spell: RepeatableSpell {
                    casting_level: planned_spell.casting_level,
                    first_round,
                    last_target_ids: planned_spell.target_ids.clone(),
                },
            }],
            repeated_saving_throw: None,
            effects_of_failing_again: Vec::new(),
            escape_check: None,
            end_triggers: Vec::new(),
        };
        self.start_effects_on(
            caster_id,
            EffectSource::of_spell(caster_id, spell_index),
            &lasting_effect_group,
        );
    }

    pub(super) fn end_repeats_without_targets(&mut self) {
        let mut finished_effects: Vec<(CombatantID, EffectSource)> = Vec::new();
        for caster in self.state.roster().combatants() {
            for active_effect in caster.active_effects().all() {
                let source: EffectSource = active_effect.source();
                if let Some(repeatable_spell) = active_effect.repeatable_spell()
                    && self.is_bound_to_its_targets(source)
                    && !self.is_any_alive(&repeatable_spell.last_target_ids)
                {
                    finished_effects.push((caster.id(), source));
                }
            }
        }
        for (caster_id, source) in finished_effects {
            self.end_effect_on(caster_id, source);
        }
    }

    fn is_bound_to_its_targets(&self, source: EffectSource) -> bool {
        let ActionOption::Spell { spell_index } = source.action_option else {
            return false;
        };
        match self
            .state
            .roster()
            .require_spell(source.combatant_id, spell_index)
        {
            Ok((_, spell)) => spell
                .repeat
                .is_some_and(|repeat: SpellRepeat| repeat.targets == RepeatTargets::Same),
            Err(_) => false,
        }
    }

    fn is_any_alive(&self, combatant_ids: &[CombatantID]) -> bool {
        for combatant_id in combatant_ids {
            if let Some(combatant) = self.state.roster().find(*combatant_id)
                && combatant.life_state() != LifeState::Dead
                && !combatant.has_left()
            {
                return true;
            }
        }
        false
    }

    fn require_repeatable_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
    ) -> Result<(SpellRepeat, &RepeatableSpell), RuleViolation> {
        let (_, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        let repeatable_spell: Option<&RepeatableSpell> = self.state.roster()[caster_id]
            .active_effects()
            .repeatable_spell_from(EffectSource::of_spell(caster_id, spell_index));
        spell
            .repeat
            .zip(repeatable_spell)
            .ok_or(RuleViolation::NoSpellToRepeat {
                combatant_id: caster_id,
                spell_index,
            })
    }

    fn require_repeat_targets(
        &self,
        repeat: SpellRepeat,
        repeatable_spell: &RepeatableSpell,
        planned_spell: &PlannedSpell,
    ) -> Result<(), RuleViolation> {
        match repeat.targets {
            RepeatTargets::Any => {}
            RepeatTargets::Same => {
                for target_id in &planned_spell.target_ids {
                    if !repeatable_spell.last_target_ids.contains(target_id) {
                        return Err(RuleViolation::NotAnEarlierTarget {
                            target_id: *target_id,
                        });
                    }
                }
            }
            RepeatTargets::NewOnceFallen => {
                for target_id in &repeatable_spell.last_target_ids {
                    if self.is_standing(*target_id) {
                        return Err(RuleViolation::EarlierTargetStanding {
                            target_id: *target_id,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn is_standing(&self, combatant_id: CombatantID) -> bool {
        match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant.life_state() == LifeState::Alive && !combatant.has_left(),
            None => false,
        }
    }

    fn leave_earlier_targets(&mut self, source: EffectSource) {
        for target_id in self.state.roster().combatant_ids_under(source) {
            if target_id != source.combatant_id {
                self.end_effect_on(target_id, source);
            }
        }
    }
}
