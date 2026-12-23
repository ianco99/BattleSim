use std::collections::{BTreeMap, BTreeSet};

use rules::actions::{BasicAction, Recharge, SpecialActionDefinition};
use rules::attacks::{AttackDefinition, DamageAffinities, Multiattack};
use rules::combatants::{
    Ability, AbilityScores, CreatureSize, CreatureTrait, CreatureType, ResourcePool,
    SkillProficiency, SpecialSpeed, StatBlock,
};
use rules::conditions::ConditionKind;
use rules::effects::Effect;
use rules::spells::Spellcasting;
use serde::{Deserialize, Serialize};

use crate::monsters::{ChallengeRating, HitPointDefinition, MonsterSpellcasting};
use crate::spells::SpellDefinition;
use crate::{ContentEntry, ContentLibrary, ContentProblem, ManualFeature};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct MonsterDefinition {
    pub id: String,
    pub display_name: String,
    pub size: CreatureSize,
    pub creature_type: CreatureType,
    pub challenge_rating: ChallengeRating,
    pub armor_class: u32,
    #[serde(default)]
    pub is_wearing_armor: bool,
    #[serde(default)]
    pub initiative_bonus: Option<i64>,
    pub hit_points: HitPointDefinition,
    pub speed_in_feet: u32,
    #[serde(default)]
    pub special_speeds: Vec<SpecialSpeed>,
    pub ability_scores: AbilityScores,
    #[serde(default)]
    pub saving_throw_proficiencies: Vec<Ability>,
    #[serde(default)]
    pub skill_proficiencies: Vec<SkillProficiency>,
    #[serde(default)]
    pub damage_affinities: DamageAffinities,
    #[serde(default)]
    pub condition_immunities: Vec<ConditionKind>,
    #[serde(default)]
    pub is_immune_to_exhaustion: bool,
    #[serde(default)]
    pub traits: Vec<CreatureTrait>,
    #[serde(default)]
    pub resources: Vec<ResourcePool>,
    #[serde(default)]
    pub bonus_action_options: Vec<BasicAction>,
    #[serde(default)]
    pub attacks: Vec<AttackDefinition>,
    #[serde(default)]
    pub multiattack: Multiattack,
    #[serde(default)]
    pub special_actions: Vec<SpecialActionDefinition>,
    #[serde(default)]
    pub spellcasting: Option<MonsterSpellcasting>,
    #[serde(default)]
    pub manual_features: Vec<ManualFeature>,
}

impl MonsterDefinition {
    const ORDINARY_SCORE: u32 = 10;
    const ORDINARY_SPEED_IN_FEET: u32 = 30;

    pub fn blank() -> MonsterDefinition {
        MonsterDefinition {
            id: String::new(),
            display_name: String::new(),
            size: CreatureSize::Medium,
            creature_type: CreatureType::Humanoid,
            challenge_rating: ChallengeRating::Whole { rating: 1 },
            armor_class: MonsterDefinition::ORDINARY_SCORE,
            is_wearing_armor: false,
            initiative_bonus: None,
            hit_points: HitPointDefinition {
                average: MonsterDefinition::ORDINARY_SCORE,
                dice: None,
            },
            speed_in_feet: MonsterDefinition::ORDINARY_SPEED_IN_FEET,
            special_speeds: Vec::new(),
            ability_scores: AbilityScores {
                strength: MonsterDefinition::ORDINARY_SCORE,
                dexterity: MonsterDefinition::ORDINARY_SCORE,
                constitution: MonsterDefinition::ORDINARY_SCORE,
                intelligence: MonsterDefinition::ORDINARY_SCORE,
                wisdom: MonsterDefinition::ORDINARY_SCORE,
                charisma: MonsterDefinition::ORDINARY_SCORE,
            },
            saving_throw_proficiencies: Vec::new(),
            skill_proficiencies: Vec::new(),
            damage_affinities: DamageAffinities::default(),
            condition_immunities: Vec::new(),
            is_immune_to_exhaustion: false,
            traits: Vec::new(),
            resources: Vec::new(),
            bonus_action_options: Vec::new(),
            attacks: Vec::new(),
            multiattack: Multiattack::default(),
            special_actions: Vec::new(),
            spellcasting: None,
            manual_features: Vec::new(),
        }
    }

    pub fn mentioned_spell_ids(&self) -> Vec<&str> {
        match &self.spellcasting {
            Some(spellcasting) => spellcasting.mentioned_spell_ids(),
            None => Vec::new(),
        }
    }

    pub(crate) fn check_against_spells(
        &self,
        spells_by_id: &BTreeMap<String, SpellDefinition>,
    ) -> Result<(), ContentProblem> {
        for spell_id in self.mentioned_spell_ids() {
            if !spells_by_id.contains_key(spell_id) {
                return Err(ContentProblem::UnknownSpell {
                    spell_id: spell_id.to_string(),
                });
            }
        }
        self.check_multiattack(spells_by_id)
    }

    pub fn create_stat_block(&self, library: &ContentLibrary) -> StatBlock {
        let mut resources: Vec<ResourcePool> = self.resources.clone();
        let mut spellcasting: Option<Spellcasting> = None;
        if let Some(monster_spellcasting) = &self.spellcasting {
            resources.extend(monster_spellcasting.create_resource_pools(library));
            spellcasting = Some(monster_spellcasting.create_spellcasting(library));
        }

        StatBlock {
            name: self.display_name.clone(),
            size: self.size,
            creature_type: self.creature_type,
            ability_scores: self.ability_scores,
            proficiency_bonus: self.challenge_rating.proficiency_bonus(),
            saving_throw_proficiencies: self.saving_throw_proficiencies.clone(),
            skill_proficiencies: self.skill_proficiencies.clone(),
            armor_class: self.armor_class,
            is_wearing_armor: self.is_wearing_armor,
            initiative_bonus: self.initiative_bonus,
            maximum_hit_points: self.hit_points.average,
            speed_in_feet: self.speed_in_feet,
            special_speeds: self.special_speeds.clone(),
            damage_affinities: self.damage_affinities.clone(),
            condition_immunities: self.condition_immunities.clone(),
            is_immune_to_exhaustion: self.is_immune_to_exhaustion,
            can_make_death_saving_throws: false,
            traits: self.traits.clone(),
            resources,
            bonus_action_options: self.bonus_action_options.clone(),
            attacks: self.attacks.clone(),
            multiattack: self.multiattack.clone(),
            special_actions: self.special_actions.clone(),
            spellcasting,
        }
    }

    fn check_ability_scores(&self) -> Result<(), ContentProblem> {
        for ability in Ability::ALL {
            let score: u32 = self.ability_scores.score(ability);
            if !(AbilityScores::LOWEST_SCORE..=AbilityScores::HIGHEST_SCORE).contains(&score) {
                return Err(ContentProblem::AbilityScoreOutOfRange { ability, score });
            }
        }
        Ok(())
    }

    fn check_hit_points(&self) -> Result<(), ContentProblem> {
        if self.hit_points.average == 0 {
            return Err(ContentProblem::NoHitPoints);
        }
        let Some(dice) = self.hit_points.dice else {
            return Ok(());
        };
        let dice_average: i64 = dice.average();
        if dice_average != i64::from(self.hit_points.average) {
            return Err(ContentProblem::HitPointAverageMismatch {
                dice: dice.to_string(),
                dice_average,
                written_average: self.hit_points.average,
            });
        }
        Ok(())
    }

    fn check_attacks(&self) -> Result<(), ContentProblem> {
        let is_unable_to_act: bool = self.attacks.is_empty()
            && self.special_actions.is_empty()
            && self.spellcasting.is_none()
            && self.manual_features.is_empty();
        if is_unable_to_act {
            return Err(ContentProblem::NothingToDo);
        }
        let mut attack_names: BTreeSet<&str> = BTreeSet::new();
        for attack in &self.attacks {
            if attack.hit_effects.is_empty() {
                return Err(ContentProblem::AttackWithoutEffects {
                    attack_name: attack.name.clone(),
                });
            }
            if Effect::is_any_already_rolled(&attack.hit_effects) {
                return Err(ContentProblem::DamageAlreadyRolled);
            }
            if !attack_names.insert(&attack.name) {
                return Err(ContentProblem::RepeatedAttackName {
                    attack_name: attack.name.clone(),
                });
            }
            MonsterDefinition::check_recharge(&attack.name, attack.recharge)?;
        }
        Ok(())
    }

    fn check_multiattack(
        &self,
        spells_by_id: &BTreeMap<String, SpellDefinition>,
    ) -> Result<(), ContentProblem> {
        let known_option_names: BTreeSet<&str> = self.option_names(spells_by_id);
        for part in self.multiattack.parts() {
            if part.option_names.is_empty() || part.count == 0 {
                return Err(ContentProblem::EmptyMultiattackPart);
            }
            let mut used_option_names: BTreeSet<&str> = BTreeSet::new();
            for option_name in &part.option_names {
                if !known_option_names.contains(option_name.as_str()) {
                    return Err(ContentProblem::UnknownOptionInMultiattack {
                        option_name: option_name.clone(),
                    });
                }
                if !used_option_names.insert(option_name) {
                    return Err(ContentProblem::RepeatedOptionInMultiattack {
                        option_name: option_name.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    fn option_names<'content>(
        &'content self,
        spells_by_id: &'content BTreeMap<String, SpellDefinition>,
    ) -> BTreeSet<&'content str> {
        let mut option_names: BTreeSet<&str> = BTreeSet::new();
        for attack in &self.attacks {
            option_names.insert(&attack.name);
        }
        for special_action in &self.special_actions {
            option_names.insert(&special_action.name);
        }
        for spell_id in self.mentioned_spell_ids() {
            if let Some(spell) = spells_by_id.get(spell_id) {
                option_names.insert(&spell.display_name);
            }
        }
        option_names
    }

    fn check_special_actions(&self) -> Result<(), ContentProblem> {
        for special_action in &self.special_actions {
            if special_action.does_nothing() {
                return Err(ContentProblem::SpecialActionWithoutEffects {
                    special_action_name: special_action.name.clone(),
                });
            }
            if Effect::is_any_already_rolled(&special_action.effects) {
                return Err(ContentProblem::DamageAlreadyRolled);
            }
            MonsterDefinition::check_recharge(&special_action.name, special_action.recharge)?;
        }
        Ok(())
    }

    fn check_recharge(name: &str, recharge: Option<Recharge>) -> Result<(), ContentProblem> {
        match recharge {
            Some(recharge) if !recharge.is_possible() => Err(ContentProblem::ImpossibleRecharge {
                name: name.to_string(),
                recharge,
            }),
            _ => Ok(()),
        }
    }
}

impl ContentEntry for MonsterDefinition {
    const FOLDER_NAME: &'static str = "monsters";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        self.check_ability_scores()?;
        self.check_hit_points()?;
        self.check_attacks()?;
        self.check_special_actions()
    }
}
