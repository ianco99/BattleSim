use content::monsters::MonsterDefinition;
use rules::combatants::{CreatureSize, CreatureType};
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct MonsterSummary {
    pub id: String,
    pub display_name: String,
    pub size: CreatureSize,
    pub creature_type: CreatureType,
    pub challenge_rating: String,
    pub armor_class: u32,
    pub hit_points: u32,
}

impl MonsterSummary {
    pub fn create(monster: &MonsterDefinition) -> MonsterSummary {
        MonsterSummary {
            id: monster.id.clone(),
            display_name: monster.display_name.clone(),
            size: monster.size,
            creature_type: monster.creature_type,
            challenge_rating: monster.challenge_rating.to_string(),
            armor_class: monster.armor_class,
            hit_points: monster.hit_points.average,
        }
    }
}
