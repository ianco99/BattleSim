use serde_json::{Value, json};

pub fn fighter_draft() -> Value {
    json!({
        "edition": "srd-5.1",
        "choices": {
            "name": "Ser Aldric",
            "species_id": "human",
            "class_id": "fighter",
            "background_id": "acolyte",
            "level": 1,
            "base_ability_scores": {
                "strength": 15, "dexterity": 13, "constitution": 14,
                "intelligence": 8, "wisdom": 12, "charisma": 10
            },
            "skills": ["athletics", "perception"],
            "option_ids": ["fighting-style-defense"],
            "weapon_ids": ["longsword"],
            "armor_id": "chain-mail",
            "has_shield": true
        }
    })
}
