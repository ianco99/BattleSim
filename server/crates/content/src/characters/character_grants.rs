use rules::combatants::Skill;

use crate::characters::{AbilityScoreIncrease, CharacterFeature, Grant, OptionGroup};
use crate::equipment::{ArmorCategory, WeaponDefinition};

#[derive(Clone, Debug, Default)]
pub struct CharacterGrants {
    pub features: Vec<CharacterFeature>,
    pub option_groups: Vec<OptionGroup>,
    pub grants: Vec<Grant>,
}

impl CharacterGrants {
    pub const USUAL_ABILITY_SCORE_MAXIMUM: u32 = 20;

    pub fn ability_score_increases(&self) -> Vec<AbilityScoreIncrease> {
        let mut ability_score_increases: Vec<AbilityScoreIncrease> = Vec::new();
        for grant in &self.grants {
            if let Grant::AbilityScoreIncrease { ability, amount } = grant {
                ability_score_increases.push(AbilityScoreIncrease {
                    ability: *ability,
                    amount: *amount,
                });
            }
        }
        ability_score_increases
    }

    pub fn ability_score_points(&self) -> u32 {
        let mut ability_score_points: u32 = 0;
        for grant in &self.grants {
            if let Grant::AbilityScorePoints { count } = grant {
                ability_score_points += count;
            }
        }
        ability_score_points
    }

    pub fn ability_score_maximum(&self) -> u32 {
        let mut ability_score_maximum: u32 = CharacterGrants::USUAL_ABILITY_SCORE_MAXIMUM;
        for grant in &self.grants {
            if let Grant::AbilityScoreMaximum { maximum } = grant {
                ability_score_maximum = ability_score_maximum.max(*maximum);
            }
        }
        ability_score_maximum
    }

    pub fn proficient_skills(&self) -> Vec<Skill> {
        let mut proficient_skills: Vec<Skill> = Vec::new();
        for grant in &self.grants {
            if let Grant::SkillProficiencies(skills) = grant {
                proficient_skills.extend_from_slice(skills);
            }
        }
        proficient_skills
    }

    pub fn free_skill_choice_count(&self) -> u32 {
        let mut free_skill_choice_count: u32 = 0;
        for grant in &self.grants {
            if let Grant::SkillChoices { count } = grant {
                free_skill_choice_count += count;
            }
        }
        free_skill_choice_count
    }

    pub fn expertise_count(&self) -> u32 {
        let mut expertise_count: u32 = 0;
        for grant in &self.grants {
            if let Grant::Expertise { count } = grant {
                expertise_count += count;
            }
        }
        expertise_count
    }

    pub fn is_trained_with_armor(&self, category: ArmorCategory) -> bool {
        for grant in &self.grants {
            if let Grant::ArmorTraining { categories } = grant
                && categories.contains(&category)
            {
                return true;
            }
        }
        false
    }

    pub fn is_trained_with_weapon(&self, weapon: &WeaponDefinition) -> bool {
        for grant in &self.grants {
            if let Grant::WeaponTraining {
                categories,
                weapon_ids,
            } = grant
                && (categories.contains(&weapon.category) || weapon_ids.contains(&weapon.id))
            {
                return true;
            }
        }
        false
    }

    pub fn granted_spell_ids_at(&self, level: u32) -> Vec<String> {
        let mut granted_spell_ids: Vec<String> = Vec::new();
        for grant in &self.grants {
            match grant {
                Grant::Spells(spell_ids) => granted_spell_ids.extend_from_slice(spell_ids),
                Grant::LeveledSpells(all_leveled_spells) => {
                    for leveled_spells in all_leveled_spells {
                        if leveled_spells.level <= level {
                            granted_spell_ids.extend_from_slice(&leveled_spells.spell_ids);
                        }
                    }
                }
                _ => {}
            }
        }
        granted_spell_ids
    }

    pub fn is_added_to_spell_list(&self, spell_id: &str) -> bool {
        for grant in &self.grants {
            if let Grant::SpellListAdditions(spell_ids) = grant
                && spell_ids
                    .iter()
                    .any(|added_id: &String| added_id == spell_id)
            {
                return true;
            }
        }
        false
    }

    pub fn extra_attack_count(&self) -> u32 {
        let mut extra_attack_count: u32 = 0;
        for grant in &self.grants {
            if let Grant::ExtraAttacks { count } = grant {
                extra_attack_count = extra_attack_count.max(*count);
            }
        }
        extra_attack_count
    }
}
