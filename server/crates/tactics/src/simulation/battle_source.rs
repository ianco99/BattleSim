use rules::combat::Battle;
use rules::dice::DiceRoller;

pub trait BattleSource: Sync {
    fn create_battle(&self, dice_roller: DiceRoller) -> Battle;
}
