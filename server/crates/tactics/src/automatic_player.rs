use rules::combat::{Battle, BattleEvent, Intent, RuleViolation};
use rules::combatants::CombatantID;

use crate::automatic_controller::AutomaticController;

#[derive(Clone, Debug, Default)]
pub struct AutomaticPlayer {
    current_turn: Option<(u32, CombatantID)>,
    intents_this_turn: u32,
}

impl AutomaticPlayer {
    const MOST_INTENTS_IN_A_TURN: u32 = 40;

    pub fn act(
        &mut self,
        battle: &mut Battle,
        combatant_id: CombatantID,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.count_intent(battle, combatant_id);
        let mut violation: RuleViolation = RuleViolation::UnknownCombatant { combatant_id };
        for intent in self.intents_for(battle, combatant_id) {
            match battle.submit(intent) {
                Ok(events) => return Ok(events),
                Err(rejection) => violation = rejection,
            }
        }
        Err(violation)
    }

    pub fn play_until(
        &mut self,
        battle: &mut Battle,
        last_round: u32,
    ) -> Result<(), RuleViolation> {
        while battle.round() <= last_round
            && let Some(combatant_id) = battle.awaited_combatant_ids().first().copied()
        {
            self.act(battle, combatant_id)?;
        }
        Ok(())
    }

    fn count_intent(&mut self, battle: &Battle, combatant_id: CombatantID) {
        let turn: (u32, CombatantID) = (battle.round(), combatant_id);
        if self.current_turn == Some(turn) {
            self.intents_this_turn += 1;
        } else {
            self.current_turn = Some(turn);
            self.intents_this_turn = 1;
        }
    }

    fn intents_for(&self, battle: &Battle, combatant_id: CombatantID) -> Vec<Intent> {
        let mut intents: Vec<Intent> = match AutomaticController::of(battle, combatant_id) {
            Some(automatic_controller) => automatic_controller.intents_by_preference(),
            None => Vec::new(),
        };
        if self.intents_this_turn > AutomaticPlayer::MOST_INTENTS_IN_A_TURN
            && let Some(last_resort) = intents.pop()
        {
            return vec![last_resort];
        }
        intents
    }
}
