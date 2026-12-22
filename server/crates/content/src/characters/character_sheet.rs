use rules::combatants::StatBlock;
use serde::{Deserialize, Serialize};

use crate::characters::CharacterFeature;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterSheet {
    pub stat_block: StatBlock,
    pub features: Vec<CharacterFeature>,
}
