use rules::combat::Battle;
use rules::combatants::CombatantID;
use tactics::AutomaticPlayer;

use crate::event_printer::EventPrinter;

pub struct SkirmishDirector {
    battle: Battle,
    event_printer: EventPrinter,
    automatic_player: AutomaticPlayer,
}

impl SkirmishDirector {
    pub fn new(battle: Battle, event_printer: EventPrinter) -> SkirmishDirector {
        SkirmishDirector {
            battle,
            event_printer,
            automatic_player: AutomaticPlayer::default(),
        }
    }

    pub fn run(mut self) {
        while let Some(combatant_id) = self.next_combatant_id() {
            self.automatic_player
                .act(&mut self.battle, combatant_id, &|_: CombatantID| true)
                .expect("the awaited combatant can always end its turn or decline");
            self.event_printer.print_new_events(&self.battle);
        }

        println!();
        for combatant in self.battle.combatants() {
            println!(
                "{} at {}: {}/{} HP, {}",
                combatant.name(),
                combatant.position(),
                combatant.hit_points().current(),
                combatant.hit_points().maximum(),
                combatant.life_state()
            );
        }
    }

    fn next_combatant_id(&self) -> Option<CombatantID> {
        self.battle.awaited_combatant_ids().first().copied()
    }
}
