use std::collections::BTreeMap;

use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::{Ability, Combatant, CombatantID, SavingThrow};
use crate::spells::{Concentration, SpellSource};

impl Battle {
    pub(super) fn resolve_end_concentration(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.state.require_in_progress()?;
        let combatant: &Combatant = self.state.roster().require(combatant_id)?;
        if combatant.concentration().is_none() {
            return Err(RuleViolation::NotConcentrating { combatant_id });
        }
        self.state.require_no_awaited_reaction()?;

        self.end_concentration(combatant_id);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn end_concentration(&mut self, combatant_id: CombatantID) {
        let concentration: Concentration = match self.state.roster()[combatant_id].concentration() {
            Some(concentration) => concentration,
            None => return,
        };

        self.record(BattleEvent::ConcentrationEnded {
            combatant_id,
            spell_index: concentration.spell_index,
        });
        let source: SpellSource = SpellSource {
            caster_id: combatant_id,
            spell_index: concentration.spell_index,
        };
        for target_id in self.state.roster().combatant_ids_under(source) {
            self.end_spell_on(target_id, source);
        }
    }

    pub(super) fn is_concentrating_on(&self, caster_id: CombatantID, spell_index: usize) -> bool {
        match self.state.roster()[caster_id].concentration() {
            Some(concentration) => concentration.spell_index == spell_index,
            None => false,
        }
    }

    pub(super) fn end_concentration_that_ran_out(&mut self, combatant_id: CombatantID) {
        if let Some(concentration) = self.state.roster()[combatant_id].concentration()
            && self.state.turn_tracker().round() >= concentration.last_round
        {
            self.end_concentration(combatant_id);
        }
    }

    pub(super) fn end_lost_concentrations(&mut self) {
        let is_action_unresolved: bool = self.state.interrupted_action().is_some();
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            let concentration: Concentration = match combatant.concentration() {
                Some(concentration) => concentration,
                None => continue,
            };
            let is_affecting_no_one: bool = !is_action_unresolved
                && self
                    .state
                    .roster()
                    .combatant_ids_under(SpellSource {
                        caster_id: combatant.id(),
                        spell_index: concentration.spell_index,
                    })
                    .is_empty();
            if is_affecting_no_one || !combatant.can_act() {
                combatant_ids.push(combatant.id());
            }
        }

        for combatant_id in combatant_ids {
            self.end_concentration(combatant_id);
        }
    }

    pub(super) fn test_concentration_after_damage_since(&mut self, first_event_index: usize) {
        let mut damage_amounts_by_target_id: BTreeMap<CombatantID, u32> = BTreeMap::new();
        for event in &self.event_log[first_event_index..] {
            if let BattleEvent::DamageDealt {
                target_id, amount, ..
            } = event
            {
                *damage_amounts_by_target_id.entry(*target_id).or_insert(0) += amount;
            }
        }

        for (target_id, damage_amount) in damage_amounts_by_target_id {
            let target: &Combatant = &self.state.roster()[target_id];
            if damage_amount == 0 || target.concentration().is_none() || !target.can_act() {
                continue;
            }

            let saving_throw: SavingThrow = SavingThrow {
                ability: Ability::Constitution,
                difficulty_class: self
                    .state
                    .ruleset()
                    .concentration_difficulty_class(damage_amount),
            };
            if !self.roll_saving_throw(target_id, saving_throw) {
                self.end_concentration(target_id);
            }
        }
    }
}
