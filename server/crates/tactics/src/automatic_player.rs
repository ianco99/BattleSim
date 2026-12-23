use rules::combat::{Battle, BattleEvent, Intent, RuleViolation};
use rules::combatants::CombatantID;

use crate::automatic_controller::AutomaticController;
use crate::turn_end::TurnEnd;

#[derive(Clone, Debug, Default)]
pub struct AutomaticPlayer {
    current_turn: Option<(u32, CombatantID)>,
    intents_this_turn: u32,
    unfinished_turn_end: Option<TurnEnd>,
}

impl AutomaticPlayer {
    const MOST_INTENTS_IN_A_TURN: u32 = 40;

    pub fn act(
        &mut self,
        battle: &mut Battle,
        combatant_id: CombatantID,
        is_automatic: &dyn Fn(CombatantID) -> bool,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        if self.is_ending_turn_of(battle, combatant_id) {
            return self.end_turn(battle, combatant_id, is_automatic);
        }

        self.count_intent(battle, combatant_id);
        let mut violation: RuleViolation = RuleViolation::UnknownCombatant { combatant_id };
        for intent in self.intents_for(battle, combatant_id) {
            let result: Result<Vec<BattleEvent>, RuleViolation> = match intent {
                Intent::EndTurn { .. } => self.end_turn(battle, combatant_id, is_automatic),
                _ => battle.submit(intent),
            };
            match result {
                Ok(events) => return Ok(events),
                Err(rejection) => violation = rejection,
            }
        }
        Err(violation)
    }

    pub fn end_turn(
        &mut self,
        battle: &mut Battle,
        combatant_id: CombatantID,
        is_automatic: &dyn Fn(CombatantID) -> bool,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        let first_event_index: usize = battle.event_log().len();
        if battle.can_end_turn(combatant_id) {
            self.use_legendary_actions(battle, combatant_id, is_automatic);
        }

        let has_legendary_event: bool = battle.event_log().len() > first_event_index;
        if !has_legendary_event || battle.can_end_turn(combatant_id) {
            battle.submit(Intent::EndTurn { combatant_id })?;
            self.unfinished_turn_end = None;
        }
        Ok(battle.event_log()[first_event_index..].to_vec())
    }

    pub fn is_ending_turn_of(&self, battle: &Battle, combatant_id: CombatantID) -> bool {
        match &self.unfinished_turn_end {
            Some(turn_end) => {
                turn_end.is_of(battle, combatant_id) && battle.can_end_turn(combatant_id)
            }
            None => false,
        }
    }

    pub fn play_until(
        &mut self,
        battle: &mut Battle,
        last_round: u32,
    ) -> Result<(), RuleViolation> {
        while battle.round() <= last_round
            && let Some(combatant_id) = battle.awaited_combatant_ids().first().copied()
        {
            self.act(battle, combatant_id, &|_: CombatantID| true)?;
        }
        Ok(())
    }

    fn use_legendary_actions(
        &mut self,
        battle: &mut Battle,
        ending_combatant_id: CombatantID,
        is_automatic: &dyn Fn(CombatantID) -> bool,
    ) {
        let mut turn_end: TurnEnd = match self.unfinished_turn_end.take() {
            Some(turn_end) if turn_end.is_of(battle, ending_combatant_id) => turn_end,
            _ => TurnEnd::of(battle, ending_combatant_id),
        };
        for legendary_id in AutomaticPlayer::legendary_ids(battle, is_automatic) {
            if !battle.can_end_turn(ending_combatant_id) {
                break;
            }
            if turn_end.ask(legendary_id) {
                AutomaticPlayer::use_legendary_action(battle, legendary_id);
            }
        }
        self.unfinished_turn_end = Some(turn_end);
    }

    fn use_legendary_action(battle: &mut Battle, legendary_id: CombatantID) {
        let intents: Vec<Intent> = match AutomaticController::of(battle, legendary_id) {
            Some(automatic_controller) => automatic_controller.legendary_intents(),
            None => Vec::new(),
        };
        for intent in intents {
            if battle.submit(intent).is_ok() {
                return;
            }
        }
    }

    fn legendary_ids(
        battle: &Battle,
        is_automatic: &dyn Fn(CombatantID) -> bool,
    ) -> Vec<CombatantID> {
        let mut legendary_ids: Vec<CombatantID> = Vec::new();
        for combatant in battle.combatants() {
            if combatant.stat_block().has_legendary_actions() && is_automatic(combatant.id()) {
                legendary_ids.push(combatant.id());
            }
        }
        legendary_ids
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
