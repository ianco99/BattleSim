use rules::combatants::StatBlock;
use rules::rulesets::Edition;

use crate::accounts::UserID;
use crate::characters::CharacterID;
use crate::tables::CombatantFeature;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureReference {
    Character {
        owner_id: UserID,
        character_id: CharacterID,
    },
}

#[derive(Clone, Debug)]
pub struct LoadedCreature {
    pub edition: Edition,
    pub stat_block: StatBlock,
    pub features: Vec<CombatantFeature>,
}
