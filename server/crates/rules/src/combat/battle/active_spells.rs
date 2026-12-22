use crate::combat::{Battle, BattleEvent};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::conditions::{Condition, ConditionDuration};
use crate::spells::{
    ActiveSpell, LastingEffect, LastingSpell, SpellEndTrigger, SpellEnding, SpellRollModifier,
    SpellSource, TurnMoment,
};

impl Battle {
    pub(super) fn start_spell_on(
        &mut self,
        target_id: CombatantID,
        caster_id: CombatantID,
        lasting_spell: &LastingSpell,
    ) {
        let round_of_next_turn: u32 = self.state.turn_tracker().round_of_next_turn(caster_id);
        let ending: SpellEnding = match lasting_spell.duration.ending_from(round_of_next_turn) {
            Some(ending) => ending,
            None => return,
        };
        if ending == SpellEnding::WithConcentration
            && !self.is_concentrating_on(caster_id, lasting_spell.spell_index)
        {
            return;
        }
        let effects: Vec<LastingEffect> =
            self.effects_not_prevented(target_id, caster_id, &lasting_spell.effects);
        if effects.is_empty() {
            return;
        }

        self.record(BattleEvent::ActiveSpellStarted {
            target_id,
            active_spell: ActiveSpell::new(caster_id, lasting_spell, effects, ending),
        });
        if self.state.roster()[target_id]
            .conditions()
            .has(Condition::Unconscious)
        {
            self.apply_condition(
                target_id,
                Condition::Prone,
                &ConditionDuration::UntilRemoved,
            );
        }
    }

    fn effects_not_prevented(
        &mut self,
        target_id: CombatantID,
        caster_id: CombatantID,
        effects: &[LastingEffect],
    ) -> Vec<LastingEffect> {
        let mut effects_not_prevented: Vec<LastingEffect> = Vec::new();
        for effect in effects {
            if let LastingEffect::ImposeCondition { condition } = effect {
                let condition: Condition = Condition::from_kind(*condition, caster_id);
                if self.state.roster()[target_id].is_immune_to(condition) {
                    self.record(BattleEvent::ConditionPrevented {
                        combatant_id: target_id,
                        condition,
                    });
                    continue;
                }
            }
            effects_not_prevented.push(effect.clone());
        }
        effects_not_prevented
    }

    pub(super) fn end_spell_on(&mut self, target_id: CombatantID, source: SpellSource) {
        self.record(BattleEvent::ActiveSpellEnded { target_id, source });
    }

    pub(super) fn end_spells_when(&mut self, target_id: CombatantID, end_trigger: SpellEndTrigger) {
        let sources: Vec<SpellSource> = self.state.roster()[target_id]
            .active_spells()
            .sources_ending_when(end_trigger);
        for source in sources {
            self.end_spell_on(target_id, source);
        }
    }

    pub(super) fn end_spells_running_out_at(&mut self, caster_id: CombatantID, moment: TurnMoment) {
        let round: u32 = self.state.turn_tracker().round();
        let mut finished_spells: Vec<(CombatantID, SpellSource)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            for active_spell in combatant.active_spells().all() {
                if active_spell.source().caster_id == caster_id
                    && active_spell.ending().is_over_at(moment, round)
                {
                    finished_spells.push((combatant.id(), active_spell.source()));
                }
            }
        }

        for (target_id, source) in finished_spells {
            self.end_spell_on(target_id, source);
        }
    }

    pub(super) fn end_spells_on_the_dead(&mut self) {
        let mut finished_spells: Vec<(CombatantID, SpellSource)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            if combatant.life_state() == LifeState::Dead {
                for active_spell in combatant.active_spells().all() {
                    finished_spells.push((combatant.id(), active_spell.source()));
                }
            }
        }

        for (target_id, source) in finished_spells {
            self.end_spell_on(target_id, source);
        }
    }

    pub(super) fn repeat_saving_throws_against_spells(&mut self, combatant_id: CombatantID) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.life_state() == LifeState::Dead {
            return;
        }

        let mut repeated_saving_throws: Vec<(SpellSource, SavingThrow)> = Vec::new();
        for active_spell in combatant.active_spells().all() {
            if let Some(saving_throw) = active_spell.repeated_saving_throw() {
                repeated_saving_throws.push((active_spell.source(), saving_throw));
            }
        }

        for (source, saving_throw) in repeated_saving_throws {
            if self.roll_saving_throw(combatant_id, saving_throw) {
                self.end_spell_on(combatant_id, source);
            }
        }
    }

    pub(super) fn roll_spell_modifiers_for(
        &mut self,
        combatant_id: CombatantID,
    ) -> Vec<SpellRollModifier> {
        let mut spell_modifiers: Vec<SpellRollModifier> = Vec::new();
        for (source, effect) in self.state.roster()[combatant_id]
            .active_spells()
            .effects_that_count()
        {
            match effect {
                LastingEffect::RollBonus { dice } => {
                    spell_modifiers.push(SpellRollModifier::bonus(
                        source,
                        self.dice_roller.roll(*dice),
                    ));
                }
                LastingEffect::RollPenalty { dice } => {
                    spell_modifiers.push(SpellRollModifier::penalty(
                        source,
                        self.dice_roller.roll(*dice),
                    ));
                }
                _ => {}
            }
        }
        spell_modifiers
    }
}
