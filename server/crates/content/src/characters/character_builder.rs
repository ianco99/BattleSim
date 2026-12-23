use std::collections::BTreeSet;

use rules::attacks::{
    AttackBonus, AttackCost, AttackDefinition, AttackRange, DamageAffinities, DamageType,
    Multiattack, MultiattackPart,
};
use rules::combatants::{Ability, AbilityScores, CreatureType, Skill, SkillProficiency, StatBlock};
use rules::conditions::ConditionKind;
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::spells::{Spell, SpellSlots, Spellcasting};

use crate::ContentLibrary;
use crate::characters::{
    BackgroundDefinition, CharacterAllowances, CharacterChoices, CharacterFeature, CharacterGrants,
    CharacterNumbers, CharacterProblem, CharacterSheet, ClassDefinition, ClassSpellcasting,
    FeatureDefinition, FeatureOptions, Formula, Grant, GrantTemplate, OfferedOption, OptionGroup,
    SpeciesDefinition,
};
use crate::equipment::{ArmorCategory, ArmorDefinition, WeaponDefinition, WeaponWielder};
use crate::spells::SpellDefinition;

pub struct CharacterBuilder<'a> {
    library: &'a ContentLibrary,
    choices: &'a CharacterChoices,
    species: &'a SpeciesDefinition,
    class: &'a ClassDefinition,
    background: Option<&'a BackgroundDefinition>,
}

impl<'a> CharacterBuilder<'a> {
    pub const UNARMED_STRIKE_NAME: &'static str = "Unarmed Strike";
    const BONUS_UNARMED_STRIKE_NAME: &'static str = "Unarmed Strike (bonus)";
    const LOWEST_CHOSEN_SCORE: u32 = 3;
    const HIGHEST_CHOSEN_SCORE: u32 = 18;
    const BASE_ARMOR_CLASS: i64 = 10;
    const SHIELD_ARMOR_CLASS: i64 = 2;
    const REACH_IN_FEET: u32 = 5;
    const SPEED_PENALTY_OF_HEAVY_ARMOR_IN_FEET: u32 = 10;
    const LIGHT_WEAPONS_FOR_AN_OFFHAND_ATTACK: usize = 2;

    pub fn new(
        library: &'a ContentLibrary,
        choices: &'a CharacterChoices,
    ) -> Result<CharacterBuilder<'a>, CharacterProblem> {
        let species: &SpeciesDefinition =
            library.find_species(&choices.species_id).ok_or_else(|| {
                CharacterProblem::UnknownSpecies {
                    species_id: choices.species_id.clone(),
                }
            })?;
        let class: &ClassDefinition = library.find_class(&choices.class_id).ok_or_else(|| {
            CharacterProblem::UnknownClass {
                class_id: choices.class_id.clone(),
            }
        })?;
        let background: Option<&BackgroundDefinition> = match &choices.background_id {
            Some(background_id) => {
                Some(library.find_background(background_id).ok_or_else(|| {
                    CharacterProblem::UnknownBackground {
                        background_id: background_id.clone(),
                    }
                })?)
            }
            None => None,
        };
        Ok(CharacterBuilder {
            library,
            choices,
            species,
            class,
            background,
        })
    }

    pub fn build(&self) -> Result<CharacterSheet, CharacterProblem> {
        self.check_basics()?;
        let ability_scores: AbilityScores = self.ability_scores()?;
        let numbers: CharacterNumbers = self.numbers_with(ability_scores);
        let grants: CharacterGrants = self.collect_grants(&numbers)?;
        self.check_options(&grants)?;
        let skill_proficiencies: Vec<SkillProficiency> = self.skill_proficiencies(&grants)?;
        let armor: Option<&ArmorDefinition> = self.worn_armor(&grants)?;
        let attacks: Vec<AttackDefinition> = self.create_attacks(&numbers, &grants)?;
        let spellcasting: Option<Spellcasting> = self.create_spellcasting(&numbers, &grants)?;

        let mut stat_block: StatBlock = StatBlock {
            name: self.choices.name.trim().to_string(),
            size: self.species.size,
            creature_type: CreatureType::Humanoid,
            ability_scores,
            proficiency_bonus: numbers.proficiency_bonus(),
            saving_throw_proficiencies: self.class.saving_throw_proficiencies.clone(),
            skill_proficiencies,
            armor_class: self.armor_class(&numbers, &grants, armor),
            is_wearing_armor: armor.is_some(),
            maximum_hit_points: self.maximum_hit_points(&numbers, &grants),
            initiative_bonus: None,
            speed_in_feet: self.speed_in_feet(&numbers, &grants, armor),
            special_speeds: Vec::new(),
            damage_affinities: DamageAffinities::default(),
            condition_immunities: Vec::new(),
            is_immune_to_exhaustion: false,
            can_make_death_saving_throws: true,
            traits: Vec::new(),
            resources: Vec::new(),
            bonus_action_options: Vec::new(),
            multiattack: CharacterBuilder::create_multiattack(
                &attacks,
                grants.extra_attack_count(),
            ),
            attacks,
            special_actions: Vec::new(),
            spellcasting,
        };
        for grant in &grants.grants {
            CharacterBuilder::add_to_stat_block(&mut stat_block, grant);
        }
        Ok(CharacterSheet {
            stat_block,
            features: grants.features,
        })
    }

    pub fn allowances(&self) -> Result<CharacterAllowances, CharacterProblem> {
        let ability_scores: AbilityScores = self
            .ability_scores()
            .unwrap_or(self.choices.base_ability_scores);
        let numbers: CharacterNumbers = self.numbers_with(ability_scores);
        let grants: CharacterGrants = self.collect_grants(&numbers)?;
        let mut allowances: CharacterAllowances = CharacterAllowances {
            ability_score_points: grants.ability_score_points(),
            ability_score_maximum: grants.ability_score_maximum(),
            granted_skills: grants.proficient_skills(),
            class_skills: self.class.skill_choices.skills.clone(),
            class_skill_count: self.class.skill_choices.count,
            free_skill_count: grants.free_skill_choice_count(),
            expertise_count: grants.expertise_count(),
            option_groups: grants.option_groups.clone(),
            trained_weapon_ids: self.trained_weapon_ids(&grants),
            trained_armor_ids: self.trained_armor_ids(&grants),
            can_use_shield: grants.is_trained_with_armor(ArmorCategory::Shield),
            mastered_weapon_count: self.mastered_weapon_count(&numbers)?,
            cantrip_count: 0,
            prepared_spell_count: 0,
            highest_spell_level: 0,
            offered_spell_ids: Vec::new(),
            always_prepared_spell_ids: Vec::new(),
        };
        if let Some(class_spellcasting) = &self.class.spellcasting {
            allowances.cantrip_count =
                CharacterBuilder::evaluate_count(&class_spellcasting.cantrips_formula, &numbers)?;
            allowances.prepared_spell_count = CharacterBuilder::evaluate_count(
                &class_spellcasting.prepared_spells_formula,
                &numbers,
            )?;
            allowances.highest_spell_level =
                class_spellcasting.highest_spell_level_at(numbers.level);
            allowances.offered_spell_ids =
                self.offered_spell_ids(&grants, allowances.highest_spell_level);
            allowances.always_prepared_spell_ids = grants.granted_spell_ids_at(numbers.level);
        }
        Ok(allowances)
    }

    fn trained_weapon_ids(&self, grants: &CharacterGrants) -> Vec<String> {
        let mut trained_weapon_ids: Vec<String> = Vec::new();
        for weapon in self.library.weapons() {
            if grants.is_trained_with_weapon(weapon) {
                trained_weapon_ids.push(weapon.id.clone());
            }
        }
        trained_weapon_ids
    }

    fn trained_armor_ids(&self, grants: &CharacterGrants) -> Vec<String> {
        let mut trained_armor_ids: Vec<String> = Vec::new();
        for armor in self.library.armors() {
            if armor.category != ArmorCategory::Shield
                && grants.is_trained_with_armor(armor.category)
            {
                trained_armor_ids.push(armor.id.clone());
            }
        }
        trained_armor_ids
    }

    fn offered_spell_ids(&self, grants: &CharacterGrants, highest_level: u32) -> Vec<String> {
        let mut offered_spell_ids: Vec<String> = Vec::new();
        for spell in self.library.spells() {
            if spell.level <= highest_level && self.is_on_spell_list(spell, grants) {
                offered_spell_ids.push(spell.id.clone());
            }
        }
        offered_spell_ids
    }

    fn is_on_spell_list(&self, spell: &SpellDefinition, grants: &CharacterGrants) -> bool {
        spell.class_ids.contains(&self.class.id) || grants.is_added_to_spell_list(&spell.id)
    }

    fn check_basics(&self) -> Result<(), CharacterProblem> {
        if self.choices.name.trim().is_empty() {
            return Err(CharacterProblem::NoName);
        }
        if !(1..=CharacterNumbers::HIGHEST_LEVEL).contains(&self.choices.level) {
            return Err(CharacterProblem::LevelOutOfRange {
                level: self.choices.level,
            });
        }
        for ability in Ability::ALL {
            CharacterBuilder::check_score(
                ability,
                self.choices.base_ability_scores.score(ability),
                CharacterBuilder::LOWEST_CHOSEN_SCORE,
                CharacterBuilder::HIGHEST_CHOSEN_SCORE,
            )?;
        }
        Ok(())
    }

    fn check_score(
        ability: Ability,
        score: u32,
        minimum: u32,
        maximum: u32,
    ) -> Result<(), CharacterProblem> {
        if (minimum..=maximum).contains(&score) {
            return Ok(());
        }
        Err(CharacterProblem::AbilityScoreOutOfRange {
            ability,
            score,
            minimum,
            maximum,
        })
    }

    fn numbers_with(&self, ability_scores: AbilityScores) -> CharacterNumbers {
        CharacterNumbers {
            level: self.choices.level,
            ability_scores,
            spellcasting_ability: self.class.spellcasting_ability(),
        }
    }

    fn ability_scores(&self) -> Result<AbilityScores, CharacterProblem> {
        let mut ability_scores: AbilityScores = self.choices.base_ability_scores;
        let grants: CharacterGrants = self.collect_grants(&self.numbers_with(ability_scores))?;

        let mut spent_points: u32 = 0;
        for increase in &self.choices.ability_score_increases {
            spent_points = spent_points.saturating_add(increase.amount);
        }
        let available_points: u32 = grants.ability_score_points();
        if spent_points > available_points {
            return Err(CharacterProblem::TooManyAbilityScorePoints {
                spent_points,
                available_points,
            });
        }

        for increase in &self.choices.ability_score_increases {
            ability_scores = ability_scores.increased(increase.ability, increase.amount);
        }
        for increase in grants.ability_score_increases() {
            ability_scores = ability_scores.increased(increase.ability, increase.amount);
        }
        for ability in Ability::ALL {
            CharacterBuilder::check_score(
                ability,
                ability_scores.score(ability),
                CharacterBuilder::LOWEST_CHOSEN_SCORE,
                grants.ability_score_maximum(),
            )?;
        }
        Ok(ability_scores)
    }

    fn collect_grants(
        &self,
        numbers: &CharacterNumbers,
    ) -> Result<CharacterGrants, CharacterProblem> {
        let mut character_grants: CharacterGrants = CharacterGrants::default();
        character_grants.grants.push(Grant::ArmorTraining {
            categories: self.class.armor_training.clone(),
        });
        character_grants.grants.push(Grant::WeaponTraining {
            categories: self.class.weapon_training.clone(),
            weapon_ids: self.class.trained_weapon_ids.clone(),
        });

        let mut features: Vec<&FeatureDefinition> = Vec::new();
        features.extend(&self.species.features);
        if let Some(background) = self.background {
            features.extend(&background.features);
        }
        features.extend(&self.class.features);

        for feature in features {
            if feature.level > self.choices.level {
                continue;
            }
            character_grants.features.push(CharacterFeature {
                display_name: feature.display_name.clone(),
                summary: feature.summary.clone(),
                manual_part: feature.manual_part.clone(),
                is_run_by_hand: feature.grants.is_empty() && feature.options.is_none(),
            });
            CharacterBuilder::add_grants(&mut character_grants, &feature.grants, numbers)?;
            if let Some(options) = &feature.options {
                self.add_chosen_options(&mut character_grants, feature, options, numbers)?;
            }
        }

        Ok(character_grants)
    }

    fn add_grants(
        character_grants: &mut CharacterGrants,
        grant_templates: &[GrantTemplate],
        numbers: &CharacterNumbers,
    ) -> Result<(), CharacterProblem> {
        for grant_template in grant_templates {
            character_grants
                .grants
                .push(grant_template.resolve(numbers)?);
        }
        Ok(())
    }

    fn add_chosen_options(
        &self,
        character_grants: &mut CharacterGrants,
        feature: &FeatureDefinition,
        options: &FeatureOptions,
        numbers: &CharacterNumbers,
    ) -> Result<(), CharacterProblem> {
        let mut option_group: OptionGroup = OptionGroup {
            feature_name: feature.display_name.clone(),
            allowed_count: CharacterBuilder::evaluate_count(&options.count_formula, numbers)?,
            chosen_count: 0,
            choices: Vec::new(),
        };
        for choice in &options.choices {
            option_group.choices.push(OfferedOption {
                id: choice.id.clone(),
                display_name: choice.display_name.clone(),
                summary: choice.summary.clone(),
            });
            if !self.choices.option_ids.contains(&choice.id) {
                continue;
            }
            option_group.chosen_count += 1;
            character_grants.features.push(CharacterFeature {
                display_name: choice.display_name.clone(),
                summary: choice.summary.clone(),
                manual_part: choice.manual_part.clone(),
                is_run_by_hand: choice.grants.is_empty(),
            });
            CharacterBuilder::add_grants(character_grants, &choice.grants, numbers)?;
        }
        character_grants.option_groups.push(option_group);
        Ok(())
    }

    fn check_options(&self, grants: &CharacterGrants) -> Result<(), CharacterProblem> {
        let mut offered_option_ids: BTreeSet<&str> = BTreeSet::new();
        for option_group in &grants.option_groups {
            if option_group.chosen_count > option_group.allowed_count {
                return Err(CharacterProblem::TooManyOptions {
                    feature_name: option_group.feature_name.clone(),
                    chosen_count: option_group.chosen_count,
                    allowed_count: option_group.allowed_count,
                });
            }
            for choice in &option_group.choices {
                offered_option_ids.insert(&choice.id);
            }
        }
        for option_id in &self.choices.option_ids {
            if !offered_option_ids.contains(option_id.as_str()) {
                return Err(CharacterProblem::OptionNotOffered {
                    option_id: option_id.clone(),
                });
            }
        }
        Ok(())
    }

    fn evaluate_count(formula: &str, numbers: &CharacterNumbers) -> Result<u32, CharacterProblem> {
        let count: i64 = Formula::evaluate(formula, numbers)?;
        Ok(u32::try_from(count).unwrap_or(0))
    }

    fn skill_proficiencies(
        &self,
        grants: &CharacterGrants,
    ) -> Result<Vec<SkillProficiency>, CharacterProblem> {
        let mut proficient_skills: Vec<Skill> = grants.proficient_skills();
        let free_choice_count: u32 = grants.free_skill_choice_count();
        let mut chosen_count: u32 = 0;
        let mut outside_class_count: u32 = 0;
        for skill in &self.choices.skills {
            if proficient_skills.contains(skill) {
                continue;
            }
            chosen_count += 1;
            if !self.class.skill_choices.skills.contains(skill) {
                outside_class_count += 1;
                if outside_class_count > free_choice_count {
                    return Err(CharacterProblem::SkillNotOffered { skill: *skill });
                }
            }
            proficient_skills.push(*skill);
        }
        let allowed_count: u32 = self.class.skill_choices.count + free_choice_count;
        if chosen_count > allowed_count {
            return Err(CharacterProblem::TooManySkills {
                chosen_count,
                allowed_count,
            });
        }
        self.check_expert_skills(grants, &proficient_skills)?;

        let mut skill_proficiencies: Vec<SkillProficiency> = Vec::new();
        for skill in proficient_skills {
            if !skill_proficiencies
                .iter()
                .any(|known: &SkillProficiency| known.skill == skill)
            {
                skill_proficiencies.push(SkillProficiency {
                    skill,
                    is_expert: self.choices.expert_skills.contains(&skill),
                });
            }
        }
        Ok(skill_proficiencies)
    }

    fn check_expert_skills(
        &self,
        grants: &CharacterGrants,
        proficient_skills: &[Skill],
    ) -> Result<(), CharacterProblem> {
        let allowed_count: u32 = grants.expertise_count();
        let chosen_count: u32 = u32::try_from(self.choices.expert_skills.len()).unwrap_or(u32::MAX);
        if chosen_count > allowed_count {
            return Err(CharacterProblem::TooManyExpertSkills {
                chosen_count,
                allowed_count,
            });
        }
        for skill in &self.choices.expert_skills {
            if !proficient_skills.contains(skill) {
                return Err(CharacterProblem::ExpertiseWithoutProficiency { skill: *skill });
            }
        }
        Ok(())
    }

    fn worn_armor(
        &self,
        grants: &CharacterGrants,
    ) -> Result<Option<&'a ArmorDefinition>, CharacterProblem> {
        if self.choices.has_shield && !grants.is_trained_with_armor(ArmorCategory::Shield) {
            return Err(CharacterProblem::NotTrainedWith {
                equipment_name: String::from("Shield"),
            });
        }
        let armor_id: &str = match &self.choices.armor_id {
            Some(armor_id) => armor_id,
            None => return Ok(None),
        };
        let armor: &ArmorDefinition =
            self.library
                .find_armor(armor_id)
                .ok_or_else(|| CharacterProblem::UnknownArmor {
                    armor_id: armor_id.to_string(),
                })?;
        if !grants.is_trained_with_armor(armor.category) {
            return Err(CharacterProblem::NotTrainedWith {
                equipment_name: armor.display_name.clone(),
            });
        }
        Ok(Some(armor))
    }

    fn armor_class(
        &self,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
        armor: Option<&ArmorDefinition>,
    ) -> u32 {
        let mut armor_class: i64 = match armor {
            Some(armor) => armor.armor_class_for(numbers),
            None => CharacterBuilder::BASE_ARMOR_CLASS + numbers.modifier(Ability::Dexterity),
        };
        if self.choices.has_shield {
            armor_class += CharacterBuilder::SHIELD_ARMOR_CLASS;
        }
        for grant in &grants.grants {
            match grant {
                Grant::ArmorClassWithArmor { amount } if armor.is_some() => {
                    armor_class += i64::from(*amount);
                }
                Grant::UnarmoredDefense {
                    base,
                    abilities,
                    can_use_shield,
                } if armor.is_none() && (*can_use_shield || !self.choices.has_shield) => {
                    let mut unarmored_armor_class: i64 = i64::from(*base);
                    for ability in abilities {
                        unarmored_armor_class += numbers.modifier(*ability);
                    }
                    if self.choices.has_shield {
                        unarmored_armor_class += CharacterBuilder::SHIELD_ARMOR_CLASS;
                    }
                    armor_class = armor_class.max(unarmored_armor_class);
                }
                _ => {}
            }
        }
        u32::try_from(armor_class).unwrap_or(0)
    }

    fn maximum_hit_points(&self, numbers: &CharacterNumbers, grants: &CharacterGrants) -> u32 {
        if let Some(maximum_hit_points) = self.choices.maximum_hit_points {
            return maximum_hit_points.max(1);
        }

        let constitution_modifier: i64 = numbers.modifier(Ability::Constitution);
        let first_level_hit_points: i64 =
            (i64::from(self.class.hit_die) + constitution_modifier).max(1);
        let later_level_hit_points: i64 =
            (i64::from(self.class.average_hit_die()) + constitution_modifier).max(1);
        let mut maximum_hit_points: i64 = first_level_hit_points
            + later_level_hit_points * i64::from(numbers.level.saturating_sub(1));
        for grant in &grants.grants {
            if let Grant::HitPoints { amount } = grant {
                maximum_hit_points += i64::from(*amount);
            }
        }
        u32::try_from(maximum_hit_points).unwrap_or(1)
    }

    fn speed_in_feet(
        &self,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
        armor: Option<&ArmorDefinition>,
    ) -> u32 {
        let mut speed_in_feet: u32 = self.species.speed_in_feet;
        let is_in_heavy_armor: bool = match armor {
            Some(armor) => armor.category == ArmorCategory::Heavy,
            None => false,
        };
        let is_in_armor: bool = armor.is_some() || self.choices.has_shield;
        for grant in &grants.grants {
            if let Grant::Speed {
                in_feet,
                is_lost_in_armor,
                is_lost_in_heavy_armor,
            } = grant
                && !(*is_lost_in_armor && is_in_armor)
                && !(*is_lost_in_heavy_armor && is_in_heavy_armor)
            {
                speed_in_feet += in_feet;
            }
        }
        if let Some(armor) = armor
            && armor.is_too_heavy_for(numbers)
        {
            speed_in_feet = speed_in_feet
                .saturating_sub(CharacterBuilder::SPEED_PENALTY_OF_HEAVY_ARMOR_IN_FEET);
        }
        speed_in_feet
    }

    fn chosen_weapons(&self) -> Result<Vec<&'a WeaponDefinition>, CharacterProblem> {
        let mut weapons: Vec<&WeaponDefinition> = Vec::new();
        for weapon_id in &self.choices.weapon_ids {
            weapons.push(self.library.find_weapon(weapon_id).ok_or_else(|| {
                CharacterProblem::UnknownWeapon {
                    weapon_id: weapon_id.clone(),
                }
            })?);
        }
        Ok(weapons)
    }

    fn mastered_weapon_count(&self, numbers: &CharacterNumbers) -> Result<u32, CharacterProblem> {
        match &self.class.weapon_mastery_formula {
            Some(formula) => CharacterBuilder::evaluate_count(formula, numbers),
            None => Ok(0),
        }
    }

    fn check_mastered_weapons(&self, numbers: &CharacterNumbers) -> Result<(), CharacterProblem> {
        let allowed_count: u32 = self.mastered_weapon_count(numbers)?;
        let chosen_count: u32 =
            u32::try_from(self.choices.mastered_weapon_ids.len()).unwrap_or(u32::MAX);
        if chosen_count > allowed_count {
            return Err(CharacterProblem::TooManyMasteredWeapons {
                chosen_count,
                allowed_count,
            });
        }
        Ok(())
    }

    fn create_attacks(
        &self,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
    ) -> Result<Vec<AttackDefinition>, CharacterProblem> {
        self.check_mastered_weapons(numbers)?;
        let weapons: Vec<&WeaponDefinition> = self.chosen_weapons()?;
        let mut light_weapon_count: usize = 0;
        for weapon in &weapons {
            if weapon.is_light && !weapon.is_ranged() {
                light_weapon_count += 1;
            }
        }
        let wielder: WeaponWielder = self.create_wielder(
            numbers,
            grants,
            light_weapon_count >= CharacterBuilder::LIGHT_WEAPONS_FOR_AN_OFFHAND_ATTACK
                && !self.choices.has_shield,
        );

        let mut attacks: Vec<AttackDefinition> = Vec::new();
        for weapon in weapons {
            let is_mastered: bool = self.choices.mastered_weapon_ids.contains(&weapon.id);
            for attack in
                weapon.create_attacks(&wielder, grants.is_trained_with_weapon(weapon), is_mastered)
            {
                if !attacks
                    .iter()
                    .any(|known: &AttackDefinition| known.name == attack.name)
                {
                    attacks.push(attack);
                }
            }
        }
        attacks.extend(CharacterBuilder::create_unarmed_strikes(&wielder, grants));
        Ok(attacks)
    }

    fn create_wielder(
        &self,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
        can_attack_offhand: bool,
    ) -> WeaponWielder {
        let mut wielder: WeaponWielder = WeaponWielder {
            numbers: *numbers,
            has_shield: self.choices.has_shield,
            can_attack_offhand,
            can_use_dexterity_for_simple_weapons: false,
            is_modifier_on_offhand_damage: false,
            damage_with_one_melee_weapon: 0,
            attack_roll_bonuses: Vec::new(),
            hit_effects: Vec::new(),
        };
        for grant in &grants.grants {
            match grant {
                Grant::DexterityWeapons => wielder.can_use_dexterity_for_simple_weapons = true,
                Grant::ModifierOnOffhandDamage => wielder.is_modifier_on_offhand_damage = true,
                Grant::DamageWithOneMeleeWeapon { amount } if !can_attack_offhand => {
                    wielder.damage_with_one_melee_weapon += amount;
                }
                Grant::AttackRollBonus { amount, filter } => {
                    wielder.attack_roll_bonuses.push((*amount, *filter));
                }
                Grant::HitEffects { effects, filter } => {
                    wielder.hit_effects.push((effects.clone(), *filter));
                }
                _ => {}
            }
        }
        wielder
    }

    fn create_unarmed_strikes(
        wielder: &WeaponWielder,
        grants: &CharacterGrants,
    ) -> Vec<AttackDefinition> {
        let numbers: &CharacterNumbers = &wielder.numbers;
        let strength_modifier: i64 = numbers.modifier(Ability::Strength);
        for grant in &grants.grants {
            if let Grant::UnarmedStrike {
                die_sides,
                bonus_attack_cost,
            } = grant
            {
                let ability: Ability = if numbers.modifier(Ability::Dexterity) > strength_modifier {
                    Ability::Dexterity
                } else {
                    Ability::Strength
                };
                let dice: DiceExpression =
                    DiceExpression::of(1, *die_sides).strengthened(0, numbers.modifier(ability));
                return vec![
                    CharacterBuilder::create_unarmed_strike(
                        wielder,
                        CharacterBuilder::UNARMED_STRIKE_NAME,
                        ability,
                        dice,
                        AttackCost::Action,
                    ),
                    CharacterBuilder::create_unarmed_strike(
                        wielder,
                        CharacterBuilder::BONUS_UNARMED_STRIKE_NAME,
                        ability,
                        dice,
                        *bonus_attack_cost,
                    ),
                ];
            }
        }
        vec![CharacterBuilder::create_unarmed_strike(
            wielder,
            CharacterBuilder::UNARMED_STRIKE_NAME,
            Ability::Strength,
            DiceExpression::flat((1 + strength_modifier).max(0)),
            AttackCost::Action,
        )]
    }

    fn create_unarmed_strike(
        wielder: &WeaponWielder,
        name: &str,
        ability: Ability,
        dice: DiceExpression,
        cost: AttackCost,
    ) -> AttackDefinition {
        let mut unarmed_strike: AttackDefinition = AttackDefinition {
            name: name.to_string(),
            range: AttackRange::Melee {
                reach_in_feet: CharacterBuilder::REACH_IN_FEET,
            },
            attack_bonus: AttackBonus::Calculated {
                ability,
                is_proficient: true,
                extra_bonus: 0,
            },
            recharge: None,
            cost,
            is_finesse: false,
            hit_effects: vec![Effect::Damage {
                dice,
                damage_type: DamageType::Bludgeoning,
            }],
            miss_effects: Vec::new(),
        };
        wielder.strengthen(&mut unarmed_strike);
        unarmed_strike
    }

    fn create_multiattack(attacks: &[AttackDefinition], extra_attack_count: u32) -> Multiattack {
        if extra_attack_count == 0 {
            return Multiattack::default();
        }
        let mut attack_names: Vec<String> = Vec::new();
        for attack in attacks {
            if attack.cost == AttackCost::Action {
                attack_names.push(attack.name.clone());
            }
        }
        Multiattack::new(vec![MultiattackPart {
            option_names: attack_names,
            count: extra_attack_count + 1,
            is_tradable_for_maneuver: true,
        }])
    }

    fn create_spellcasting(
        &self,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
    ) -> Result<Option<Spellcasting>, CharacterProblem> {
        let class_spellcasting: &ClassSpellcasting = match &self.class.spellcasting {
            Some(class_spellcasting) => class_spellcasting,
            None => {
                return match self.choices.spell_ids.first() {
                    Some(spell_id) => Err(CharacterProblem::SpellNotOnClassList {
                        spell_name: spell_id.clone(),
                    }),
                    None => Ok(None),
                };
            }
        };

        let granted_spell_ids: Vec<String> = grants.granted_spell_ids_at(numbers.level);
        self.check_chosen_spells(class_spellcasting, numbers, grants, &granted_spell_ids)?;
        let mut spells: Vec<Spell> = Vec::new();
        let mut known_spell_ids: BTreeSet<&str> = BTreeSet::new();
        for spell_id in granted_spell_ids.iter().chain(&self.choices.spell_ids) {
            if known_spell_ids.insert(spell_id) {
                let mut spell: Spell = self.require_spell(spell_id)?.create_spell();
                spell.is_spellcasting_modifier_added |=
                    CharacterBuilder::adds_modifier_to(&spell, grants);
                spells.push(spell);
            }
        }
        Ok(Some(Spellcasting {
            ability: class_spellcasting.ability,
            caster_level: numbers.level,
            spell_slots: SpellSlots::from_first_level(
                class_spellcasting.spell_slots_at(numbers.level),
            ),
            spells,
            innate_castings: Vec::new(),
        }))
    }

    fn adds_modifier_to(spell: &Spell, grants: &CharacterGrants) -> bool {
        for grant in &grants.grants {
            let is_modifier_added: bool = match grant {
                Grant::ModifierOnCantrips => spell.is_cantrip(),
                Grant::ModifierOnSpell { spell_id } => *spell_id == spell.id,
                _ => false,
            };
            if is_modifier_added {
                return true;
            }
        }
        false
    }

    fn require_spell(&self, spell_id: &str) -> Result<&'a SpellDefinition, CharacterProblem> {
        self.library
            .find_spell(spell_id)
            .ok_or_else(|| CharacterProblem::UnknownSpell {
                spell_id: spell_id.to_string(),
            })
    }

    fn check_chosen_spells(
        &self,
        class_spellcasting: &ClassSpellcasting,
        numbers: &CharacterNumbers,
        grants: &CharacterGrants,
        granted_spell_ids: &[String],
    ) -> Result<(), CharacterProblem> {
        let highest_level: u32 = class_spellcasting.highest_spell_level_at(numbers.level);
        let mut cantrip_count: u32 = 0;
        let mut prepared_count: u32 = 0;
        for spell_id in &self.choices.spell_ids {
            if granted_spell_ids.contains(spell_id) {
                continue;
            }
            let spell: &SpellDefinition = self.require_spell(spell_id)?;
            if !self.is_on_spell_list(spell, grants) {
                return Err(CharacterProblem::SpellNotOnClassList {
                    spell_name: spell.display_name.clone(),
                });
            }
            if spell.level > highest_level {
                return Err(CharacterProblem::SpellLevelTooHigh {
                    spell_name: spell.display_name.clone(),
                    spell_level: spell.level,
                    highest_level,
                });
            }
            if spell.level == 0 {
                cantrip_count += 1;
            } else {
                prepared_count += 1;
            }
        }

        let allowed_cantrip_count: u32 =
            CharacterBuilder::evaluate_count(&class_spellcasting.cantrips_formula, numbers)?;
        if cantrip_count > allowed_cantrip_count {
            return Err(CharacterProblem::TooManyCantrips {
                chosen_count: cantrip_count,
                allowed_count: allowed_cantrip_count,
            });
        }
        let allowed_prepared_count: u32 =
            CharacterBuilder::evaluate_count(&class_spellcasting.prepared_spells_formula, numbers)?;
        if prepared_count > allowed_prepared_count {
            return Err(CharacterProblem::TooManySpells {
                chosen_count: prepared_count,
                allowed_count: allowed_prepared_count,
            });
        }
        Ok(())
    }

    fn add_to_stat_block(stat_block: &mut StatBlock, grant: &Grant) {
        match grant {
            Grant::BonusActionOption(basic_action) => {
                stat_block.bonus_action_options.push(*basic_action);
            }
            Grant::ConditionImmunities(condition_kinds) => {
                let condition_immunities: &mut Vec<ConditionKind> =
                    &mut stat_block.condition_immunities;
                condition_immunities.extend_from_slice(condition_kinds);
            }
            Grant::DamageImmunities(damage_types) => stat_block
                .damage_affinities
                .immunities
                .extend_from_slice(damage_types),
            Grant::DamageResistances(damage_types) => stat_block
                .damage_affinities
                .resistances
                .extend_from_slice(damage_types),
            Grant::Resource(resource) => stat_block.resources.push(resource.clone()),
            Grant::SavingThrowProficiencies(abilities) => {
                for ability in abilities {
                    if !stat_block.saving_throw_proficiencies.contains(ability) {
                        stat_block.saving_throw_proficiencies.push(*ability);
                    }
                }
            }
            Grant::SpecialAction(special_action) => {
                stat_block.special_actions.push(special_action.clone());
            }
            Grant::Trait(creature_trait) => stat_block.traits.push(creature_trait.clone()),
            _ => {}
        }
    }
}
