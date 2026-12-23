use content::monsters::MonsterDefinition;
use rules::rulesets::Edition;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::compendium::MonsterSummary;
use crate::homebrew::HomebrewMonsterID;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct HomebrewMonsterDraft {
    pub edition: Edition,
    pub definition: MonsterDefinition,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct HomebrewMonsterView {
    pub id: HomebrewMonsterID,
    pub edition: Edition,
    pub definition: MonsterDefinition,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct HomebrewMonsterSummary {
    pub id: HomebrewMonsterID,
    pub edition: Edition,
    pub monster: MonsterSummary,
}
