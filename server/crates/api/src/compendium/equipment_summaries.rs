use content::equipment::{ArmorCategory, ArmorDefinition, WeaponDefinition};
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[ts(export)]
pub struct WeaponSummary {
    pub id: String,
    pub display_name: String,
    pub category: String,
    pub damage: String,
    pub range: String,
    pub properties: Vec<String>,
    pub mastery: Option<String>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ArmorSummary {
    pub id: String,
    pub display_name: String,
    pub category: String,
    pub base_armor_class: u32,
    pub minimum_strength: u32,
    pub is_shield: bool,
}

impl WeaponSummary {
    pub fn create(weapon: &WeaponDefinition) -> WeaponSummary {
        let damage: String = match weapon.damage {
            Some(damage) => format!("{damage} {}", weapon.damage_type),
            None => String::from("no damage"),
        };
        let mut properties: Vec<String> = Vec::new();
        for (has_property, name) in [
            (weapon.is_finesse, "finesse"),
            (weapon.is_light, "light"),
            (weapon.is_heavy, "heavy"),
            (weapon.is_two_handed, "two-handed"),
            (weapon.has_loading, "loading"),
        ] {
            if has_property {
                properties.push(name.to_string());
            }
        }
        if let Some(thrown_range) = weapon.thrown_range {
            properties.push(format!("thrown, {thrown_range}"));
        }
        if let Some(two_handed_damage) = weapon.two_handed_damage {
            properties.push(format!("versatile {two_handed_damage}"));
        }
        WeaponSummary {
            id: weapon.id.clone(),
            display_name: weapon.display_name.clone(),
            category: format!("{:?}", weapon.category),
            damage,
            range: weapon.range.to_string(),
            properties,
            mastery: weapon
                .mastery
                .map(|weapon_mastery| format!("{weapon_mastery:?}")),
        }
    }
}

impl ArmorSummary {
    pub fn create(armor: &ArmorDefinition) -> ArmorSummary {
        ArmorSummary {
            id: armor.id.clone(),
            display_name: armor.display_name.clone(),
            category: format!("{:?}", armor.category),
            base_armor_class: armor.base_armor_class,
            minimum_strength: armor.minimum_strength,
            is_shield: armor.category == ArmorCategory::Shield,
        }
    }
}
