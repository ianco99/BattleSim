use crate::combat::{Battle, BattleEvent, Intent, RuleViolation};
use crate::combatants::CombatantID;

impl Battle {
    pub(super) fn resolve_act_freely(&mut self, intent: Intent) -> Result<(), RuleViolation> {
        let combatant_id: CombatantID = intent.actor_id();
        self.require_present(combatant_id)?;
        if !intent.is_possible_at_any_time() {
            return Err(RuleViolation::OnlyInTurn { combatant_id });
        }

        let event_count: usize = self.event_log.len();
        self.record(BattleEvent::FreeActionStarted { combatant_id });
        if let Err(violation) = self.submit(intent) {
            self.state.end_free_turn();
            self.event_log.truncate(event_count);
            return Err(violation);
        }
        self.record(BattleEvent::FreeActionEnded { combatant_id });
        Ok(())
    }

    pub fn plan_freely<Plan>(
        &mut self,
        combatant_id: CombatantID,
        plan: impl FnOnce(&Battle) -> Plan,
    ) -> Plan {
        self.state.start_free_turn_of(combatant_id);
        let planned: Plan = plan(self);
        self.state.end_free_turn();
        planned
    }

    pub(super) fn is_acting_freely(&self, combatant_id: CombatantID) -> bool {
        self.state.turn_tracker().is_acting_freely(combatant_id)
    }
}
