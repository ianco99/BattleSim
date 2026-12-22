use content::ContentLibrary;
use rules::combatants::Skill;
use rules::rulesets::Edition;
use serde::Serialize;
use ts_rs::TS;

use crate::compendium::{
    ArmorSummary, BackgroundSummary, ClassSummary, MonsterSummary, SkillSummary, SpeciesSummary,
    SpellSummary, WeaponSummary,
};

#[derive(Serialize, TS)]
#[ts(export)]
pub struct CompendiumView {
    pub edition: Edition,
    pub skills: Vec<SkillSummary>,
    pub classes: Vec<ClassSummary>,
    pub species: Vec<SpeciesSummary>,
    pub backgrounds: Vec<BackgroundSummary>,
    pub weapons: Vec<WeaponSummary>,
    pub armors: Vec<ArmorSummary>,
    pub spells: Vec<SpellSummary>,
    pub monsters: Vec<MonsterSummary>,
}

impl CompendiumView {
    pub fn create(library: &ContentLibrary) -> CompendiumView {
        CompendiumView {
            edition: library.edition(),
            skills: Skill::ALL.into_iter().map(SkillSummary::create).collect(),
            classes: library.classes().map(ClassSummary::create).collect(),
            species: library.species().map(SpeciesSummary::create).collect(),
            backgrounds: library
                .backgrounds()
                .map(BackgroundSummary::create)
                .collect(),
            weapons: library.weapons().map(WeaponSummary::create).collect(),
            armors: library.armors().map(ArmorSummary::create).collect(),
            spells: library.spells().map(SpellSummary::create).collect(),
            monsters: library.monsters().map(MonsterSummary::create).collect(),
        }
    }
}
