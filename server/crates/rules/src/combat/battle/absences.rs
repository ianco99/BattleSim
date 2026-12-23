use crate::battlefields::Position;
use crate::combat::{Battle, BattleEvent, BattlePhase, InitiativeEntry, RuleViolation};
use crate::combatants::{Combatant, CombatantID};
use crate::conditions::Condition;
use crate::effects::EffectSource;

impl Battle {
    pub(super) fn resolve_send_away(
        &mut self,
        combatant_id: CombatantID,
    ) -> Result<(), RuleViolation> {
        self.require_present(combatant_id)?;
        self.state.require_no_awaited_reaction()?;

        self.cut_ties_of(combatant_id);
        let has_turn: bool = self
            .state
            .turn_tracker()
            .find_active_turn(combatant_id)
            .is_some();
        if has_turn {
            self.record(BattleEvent::TurnEnded { combatant_id });
        }
        self.record(BattleEvent::CombatantSentAway { combatant_id });
        let next_slot_index: usize = self.slot_index_after_losing(combatant_id);
        if self.state.phase() != BattlePhase::Setup {
            self.leave_turn_order(combatant_id);
        }
        self.settle_consequences();
        if self.state.is_in_progress() && self.state.turn_tracker().active_turns().is_empty() {
            self.advance_to_turn_slot(next_slot_index);
        }
        Ok(())
    }

    fn slot_index_after_losing(&self, combatant_id: CombatantID) -> usize {
        let current_slot_index: usize = self.state.turn_tracker().current_slot_index();
        match self
            .state
            .turn_tracker()
            .turn_order()
            .get(current_slot_index)
        {
            Some(turn_slot) if turn_slot.combatant_ids() == [combatant_id] => current_slot_index,
            _ => current_slot_index + 1,
        }
    }

    pub(super) fn resolve_bring_back(
        &mut self,
        combatant_id: CombatantID,
        position: Position,
    ) -> Result<(), RuleViolation> {
        let combatant: &Combatant = match self.state.roster().find_away(combatant_id) {
            Some(combatant) => combatant,
            None => return Err(RuleViolation::NotAway { combatant_id }),
        };
        let initiative_bonus: i64 = combatant.initiative_bonus();
        self.state
            .battlefield()
            .check_space(combatant.space_at(position))?;

        self.record(BattleEvent::CombatantBroughtBack {
            combatant_id,
            position,
        });
        if self.state.phase() != BattlePhase::Setup {
            let initiative_entry: InitiativeEntry =
                match self.state.turn_tracker().initiative_total(combatant_id) {
                    Some(total) => InitiativeEntry {
                        combatant_id,
                        total,
                        initiative_bonus,
                    },
                    None => self.roll_initiative_for(combatant_id),
                };
            self.join_turn_order(initiative_entry);
        }
        self.update_areas_quietly();
        self.start_turn_if_no_one_acts(combatant_id);
        Ok(())
    }

    pub(super) fn cut_ties_of(&mut self, combatant_id: CombatantID) {
        self.end_concentration(combatant_id);

        let mut own_effects: Vec<(CombatantID, EffectSource)> = Vec::new();
        let mut caused_conditions: Vec<(CombatantID, Condition)> = Vec::new();
        for combatant in self.state.roster().combatants() {
            for active_effect in combatant.active_effects().all() {
                let source: EffectSource = active_effect.source();
                let is_between_two: bool = source.combatant_id != combatant.id()
                    && (source.combatant_id == combatant_id || combatant.id() == combatant_id);
                if is_between_two && !own_effects.contains(&(combatant.id(), source)) {
                    own_effects.push((combatant.id(), source));
                }
            }
            for active_condition in combatant.conditions().all() {
                let condition: Condition = active_condition.condition();
                if let Some(cause_id) = condition.caused_by()
                    && (cause_id == combatant_id || combatant.id() == combatant_id)
                    && !caused_conditions.contains(&(combatant.id(), condition))
                {
                    caused_conditions.push((combatant.id(), condition));
                }
            }
        }

        for (target_id, source) in own_effects {
            self.end_effect_on(target_id, source);
        }
        for (target_id, condition) in caused_conditions {
            if self.state.roster()[target_id]
                .conditions()
                .has_apart_from_effects(condition)
            {
                self.end_condition(target_id, condition);
            }
        }
        for area_id in self.state.active_areas().area_ids_of(combatant_id) {
            self.end_area(area_id);
        }
    }
}
