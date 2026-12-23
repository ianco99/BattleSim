use rules::actions::SpecialActionDefinition;
use rules::combat::{Intent, TurnSlot};
use rules::combatants::{Combatant, CombatantID};

use crate::ranked_intent::RankedIntent;
use crate::special_action_advisor::SpecialActionAdvisor;
use crate::surroundings::Surroundings;

pub(crate) struct LegendaryAdvisor<'battle> {
    surroundings: Surroundings<'battle>,
}

impl<'battle> LegendaryAdvisor<'battle> {
    pub fn new(surroundings: Surroundings<'battle>) -> LegendaryAdvisor<'battle> {
        LegendaryAdvisor { surroundings }
    }

    pub fn intents_by_preference(&self) -> Vec<Intent> {
        let special_action_advisor: SpecialActionAdvisor<'_> =
            SpecialActionAdvisor::new(self.surroundings);
        let mut ranked_intents: Vec<RankedIntent> = Vec::new();
        for (special_action_index, special_action) in self
            .surroundings
            .combatant
            .stat_block()
            .special_actions
            .iter()
            .enumerate()
        {
            if !special_action.is_legendary() {
                continue;
            }
            let lost_use_count: i64 = i64::from(self.lost_use_count(special_action));
            for ranked_use in special_action_advisor.ranked_uses(special_action_index) {
                ranked_intents.push(RankedIntent {
                    value: ranked_use.value / (lost_use_count + 1),
                    intent: ranked_use.intent,
                });
            }
        }
        RankedIntent::worthwhile_by_preference(ranked_intents)
    }

    fn lost_use_count(&self, special_action: &SpecialActionDefinition) -> u32 {
        let (amount, remaining_count): (u32, u32) = match &special_action.resource_cost {
            Some(resource_cost) => (
                resource_cost.amount,
                self.surroundings
                    .combatant
                    .resource_count(&resource_cost.resource),
            ),
            None => return 0,
        };
        let spendable_now: u32 = remaining_count
            .saturating_sub(self.later_turn_count())
            .max(1);
        amount.saturating_sub(spendable_now)
    }

    fn later_turn_count(&self) -> u32 {
        let turn_order: &[TurnSlot] = self.surroundings.battle.turn_order();
        let current_slot_index: usize = self.surroundings.battle.current_slot_index();
        let mut later_turn_count: u32 = 0;
        for slot_offset in 1..turn_order.len() {
            let turn_slot: &TurnSlot =
                &turn_order[(current_slot_index + slot_offset) % turn_order.len()];
            if turn_slot
                .combatant_ids()
                .contains(&self.surroundings.combatant.id())
            {
                break;
            }
            if self.is_anyone_alive_in(turn_slot.combatant_ids()) {
                later_turn_count += 1;
            }
        }
        later_turn_count
    }

    fn is_anyone_alive_in(&self, combatant_ids: &[CombatantID]) -> bool {
        for combatant_id in combatant_ids {
            let combatant: Option<&Combatant> = self.surroundings.battle.combatant(*combatant_id);
            if let Some(combatant) = combatant
                && combatant.life_state().is_alive()
            {
                return true;
            }
        }
        false
    }
}
