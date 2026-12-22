use rules::actions::BasicAction;
use rules::attacks::{AttackDefinition, DamageAffinities};
use rules::combatants::{
    Ability, AbilityScores, CreatureSize, CreatureType, SkillProficiency, StatBlock,
};
use rules::conditions::ConditionKind;
use serde::Deserialize;

use crate::monsters::{ChallengeRating, HitPointDefinition, ManualFeature};
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterDefinition {
    pub id: String,
    pub display_name: String,
    pub size: CreatureSize,
    pub creature_type: CreatureType,
    pub challenge_rating: ChallengeRating,
    pub armor_class: u32,
    pub hit_points: HitPointDefinition,
    pub speed_in_feet: u32,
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
    pub bonus_action_options: Vec<BasicAction>,
    pub attacks: Vec<AttackDefinition>,
    #[serde(default)]
    pub manual_features: Vec<ManualFeature>,
}

impl MonsterDefinition {
    pub fn create_stat_block(&self) -> StatBlock {
        StatBlock {
            name: self.display_name.clone(),
            size: self.size,
            creature_type: self.creature_type,
            ability_scores: self.ability_scores,
            proficiency_bonus: self.challenge_rating.proficiency_bonus(),
            saving_throw_proficiencies: self.saving_throw_proficiencies.clone(),
            skill_proficiencies: self.skill_proficiencies.clone(),
            armor_class: self.armor_class,
            maximum_hit_points: self.hit_points.average,
            speed_in_feet: self.speed_in_feet,
            damage_affinities: self.damage_affinities.clone(),
            condition_immunities: self.condition_immunities.clone(),
            is_immune_to_exhaustion: self.is_immune_to_exhaustion,
            can_make_death_saving_throws: false,
            bonus_action_options: self.bonus_action_options.clone(),
            attacks: self.attacks.clone(),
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
        let dice_average: i64 = self.hit_points.dice.average();
        if dice_average != i64::from(self.hit_points.average) {
            return Err(ContentProblem::HitPointAverageMismatch {
                dice: self.hit_points.dice.to_string(),
                dice_average,
                written_average: self.hit_points.average,
            });
        }
        Ok(())
    }

    fn check_attacks(&self) -> Result<(), ContentProblem> {
        if self.attacks.is_empty() {
            return Err(ContentProblem::NoAttacks);
        }
        for attack in &self.attacks {
            if attack.hit_effects.is_empty() {
                return Err(ContentProblem::AttackWithoutEffects {
                    attack_name: attack.name.clone(),
                });
            }
        }
        Ok(())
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
        self.check_attacks()
    }
}
