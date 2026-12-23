use rules::combat::{Battle, BattleEvent};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use tactics::simulation::BattleSource;

use crate::tables::BattlefieldSettings;

#[derive(Clone, Debug)]
pub struct BattleSnapshot {
    pub edition: Edition,
    pub battlefield: BattlefieldSettings,
    pub events: Vec<BattleEvent>,
}

impl BattleSource for BattleSnapshot {
    fn create_battle(&self, dice_roller: DiceRoller) -> Battle {
        let mut battle: Battle = Battle::replay(
            self.edition.create_ruleset(),
            self.battlefield.create_battlefield(),
            dice_roller,
            &self.events,
        );
        battle.leave_the_away_behind();
        battle
    }
}
