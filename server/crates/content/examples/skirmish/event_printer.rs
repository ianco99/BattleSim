use rules::combat::{Battle, BattleEvent};

pub struct EventPrinter {
    printed_event_count: usize,
}

impl EventPrinter {
    pub fn new() -> EventPrinter {
        EventPrinter {
            printed_event_count: 0,
        }
    }

    pub fn print_new_events(&mut self, battle: &Battle) {
        let event_log: &[BattleEvent] = battle.event_log();
        for event in &event_log[self.printed_event_count..] {
            match event {
                BattleEvent::ActionUsed { .. }
                | BattleEvent::BonusActionUsed { .. }
                | BattleEvent::MoveResumed { .. }
                | BattleEvent::SpellResumed { .. } => continue,
                BattleEvent::TurnSlotStarted { combatant_ids, .. } if combatant_ids.len() == 1 => {
                    continue;
                }
                BattleEvent::RoundStarted { .. } => println!(),
                _ => {}
            }
            println!("{}", event.describe(battle));
        }
        self.printed_event_count = event_log.len();
    }
}
