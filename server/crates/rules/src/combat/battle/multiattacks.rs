use crate::attacks::Multiattack;
use crate::combat::{Battle, BattleEvent, RuleViolation};
use crate::combatants::CombatantID;

impl Battle {
    pub(super) fn is_left_in_multiattack(
        &self,
        combatant_id: CombatantID,
        option_name: &str,
    ) -> bool {
        match self.state.turn_tracker().find_active_turn(combatant_id) {
            Some(active_turn) => active_turn.remaining_attacks().includes(option_name),
            None => false,
        }
    }

    pub(super) fn require_action_for(
        &self,
        combatant_id: CombatantID,
        option_name: &str,
    ) -> Result<(), RuleViolation> {
        self.require_turn_to_act(combatant_id)?;
        if !self.is_left_in_multiattack(combatant_id, option_name) {
            self.require_action(combatant_id)?;
        }
        Ok(())
    }

    pub(super) fn record_action_with(&mut self, combatant_id: CombatantID, option_name: &str) {
        let mut available_attacks: Multiattack =
            match self.state.turn_tracker().find_active_turn(combatant_id) {
                Some(active_turn) => active_turn.remaining_attacks().clone(),
                None => Multiattack::default(),
            };
        if !available_attacks.includes(option_name) {
            self.record(BattleEvent::ActionUsed { combatant_id });
            available_attacks = self.state.roster()[combatant_id]
                .stat_block()
                .multiattack
                .clone();
        }
        if available_attacks.includes(option_name) {
            self.record(BattleEvent::MultiattackProgressed {
                combatant_id,
                remaining_attacks: available_attacks.after_use_of(option_name),
            });
        }
    }
}
