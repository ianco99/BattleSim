use regex::Regex;
use serde::de::DeserializeOwned;
use serde_json::Value;

use rules::attacks::DamageType;
use rules::battlefields::AreaShape;
use rules::combatants::{Ability, CreatureSize, SavingThrow};
use rules::conditions::{ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{
    Effect, EffectDuration, EffectRequirement, LastingEffect, LastingEffectGroup,
};

use crate::stat_block_text::{PhraseMatch, PhrasePatterns};

pub struct PhraseReader<'patterns> {
    patterns: &'patterns PhrasePatterns,
    text: String,
    effect_id: String,
}

impl<'patterns> PhraseReader<'patterns> {
    const LETTERS_IN_ABILITY_ABBREVIATION: usize = 3;
    const TURNS_OF_REPEATED_SAVES: u32 = 10;
    const ROUNDS_UNTIL_NEXT_TURN: u32 = 1;

    pub fn new(patterns: &'patterns PhrasePatterns, text: &str) -> PhraseReader<'patterns> {
        PhraseReader {
            patterns,
            text: text.to_string(),
            effect_id: String::new(),
        }
    }

    pub fn for_effect(
        patterns: &'patterns PhrasePatterns,
        text: &str,
        effect_id: &str,
    ) -> PhraseReader<'patterns> {
        PhraseReader {
            patterns,
            text: text.to_string(),
            effect_id: effect_id.to_string(),
        }
    }

    pub fn read_name<TName: DeserializeOwned>(text: &str) -> Option<TName> {
        let identifier: String = text.trim().to_lowercase().replace([' ', '-'], "_");
        serde_json::from_value::<TName>(Value::String(identifier)).ok()
    }

    pub fn read_ability(text: &str) -> Option<Ability> {
        let mut abbreviation: String = text.trim().to_lowercase();
        abbreviation.truncate(PhraseReader::LETTERS_IN_ABILITY_ABBREVIATION);
        if abbreviation.len() < PhraseReader::LETTERS_IN_ABILITY_ABBREVIATION {
            return None;
        }
        Ability::ALL.into_iter().find(|ability: &Ability| {
            ability
                .to_string()
                .to_lowercase()
                .starts_with(&abbreviation)
        })
    }

    pub fn find(&self, pattern: &Regex) -> Option<PhraseMatch> {
        Some(PhraseMatch::create(&pattern.captures(&self.text)?))
    }

    pub fn take(&mut self, pattern: &Regex) -> Option<PhraseMatch> {
        let phrase_match: PhraseMatch = self.find(pattern)?;
        let end: usize = phrase_match.start + phrase_match.text(0).len();
        self.text.replace_range(phrase_match.start..end, " ");
        Some(phrase_match)
    }

    pub fn has_unread_words(&self) -> bool {
        let remaining_text: String = self
            .patterns
            .filler
            .replace_all(&self.text, " ")
            .to_string();
        remaining_text.chars().any(char::is_alphanumeric)
    }

    pub fn read_effects(&mut self) -> Vec<Effect> {
        let mut effects: Vec<Effect> = self.read_leading_damage();
        effects.extend(self.read_consequences());
        effects
    }

    pub fn read_consequences(&mut self) -> Vec<Effect> {
        let Some((saving_throw, outcome_start)) = self.take_saving_throw() else {
            return self.read_sentences(None);
        };
        let mut outcome: PhraseReader<'patterns> =
            PhraseReader::for_effect(self.patterns, &self.text[outcome_start..], &self.effect_id);
        self.text.truncate(outcome_start);
        let mut effects: Vec<Effect> = self.read_sentences(None);

        let is_damage_halved_on_success: bool =
            outcome.take(&self.patterns.half_on_success).is_some();
        let failure_effects: Vec<Effect> = outcome.read_failure(saving_throw);
        self.text.push(' ');
        self.text.push_str(&outcome.text);
        if !failure_effects.is_empty() {
            effects.push(Effect::RequireSavingThrow {
                saving_throw,
                failure_effects,
                is_damage_halved_on_success,
            });
        }
        effects
    }

    pub fn has_saving_throw(&self) -> bool {
        self.find(&self.patterns.required_saving_throw).is_some()
            || self.find(&self.patterns.named_saving_throw).is_some()
    }

    pub fn read_healing(&mut self) -> Option<Effect> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        let healing: PhraseMatch = self.take(&patterns.healing)?;
        Some(Effect::Heal {
            dice: DiceExpression::parse(healing.text(1)).ok()?,
        })
    }

    pub fn read_area(&mut self) -> Option<(AreaShape, u32)> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        if let Some(cone) = self.take(&patterns.cone) {
            let length_in_feet: u32 = cone.number(1)?;
            return Some((AreaShape::Cone { length_in_feet }, 0));
        }
        if let Some(line) = self.take(&patterns.line) {
            let area: AreaShape = AreaShape::Line {
                length_in_feet: line.number(1).or(line.number(2))?,
                width_in_feet: line.number(3)?,
            };
            return Some((area, 0));
        }
        if let Some(line) = self.take(&patterns.long_line) {
            let area: AreaShape = AreaShape::Line {
                length_in_feet: line.number(1)?,
                width_in_feet: line.number(2)?,
            };
            return Some((area, 0));
        }
        if let Some(cube) = self.take(&patterns.cube) {
            let side_in_feet: u32 = cube.number(1)?;
            return Some((AreaShape::Cube { side_in_feet }, 0));
        }
        if let Some(sphere) = self.take(&patterns.sphere) {
            let radius_in_feet: u32 = sphere.number(1)?;
            let range_in_feet: u32 = match self.take(&patterns.distance) {
                Some(distance) => distance.number(1)?,
                None => 0,
            };
            return Some((AreaShape::Sphere { radius_in_feet }, range_in_feet));
        }
        for emanation_pattern in [&patterns.emanation, &patterns.everyone_near] {
            if let Some(emanation) = self.take(emanation_pattern) {
                let radius_in_feet: u32 = emanation.number(1)?;
                return Some((AreaShape::Emanation { radius_in_feet }, 0));
            }
        }
        None
    }

    fn read_leading_damage(&mut self) -> Vec<Effect> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        let mut effects: Vec<Effect> = Vec::new();
        loop {
            self.text = self.text.trim_start().to_string();
            let mut damage: Option<Effect> = None;
            for damage_pattern in [&patterns.damage, &patterns.flat_damage] {
                if damage.is_none()
                    && let Some(phrase_match) = self.find(damage_pattern)
                    && let Some(found_damage) = PhraseReader::damage_of(&phrase_match)
                {
                    self.take(damage_pattern);
                    damage = Some(found_damage);
                }
            }
            let Some(damage) = damage else {
                return effects;
            };
            self.text = self.text.trim_start().to_string();
            if self.take(&patterns.damage_with_advantage).is_some() {
                effects.push(Effect::OnlyIf {
                    requirement: EffectRequirement::AttackHadAdvantage,
                    effects: vec![damage],
                });
            } else {
                effects.push(damage);
            }
        }
    }

    fn damage_of(phrase_match: &PhraseMatch) -> Option<Effect> {
        Some(Effect::Damage {
            dice: DiceExpression::parse(phrase_match.text(1)).ok()?,
            damage_type: PhraseReader::read_name::<DamageType>(phrase_match.text(2))?,
        })
    }

    fn take_saving_throw(&mut self) -> Option<(SavingThrow, usize)> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        let mut found: Option<(PhraseMatch, usize, usize)> = None;
        if let Some(phrase_match) = self.take(&patterns.required_saving_throw) {
            found = Some((phrase_match, 1, 2));
        } else if let Some(phrase_match) = self.take(&patterns.named_saving_throw) {
            found = Some((phrase_match, 2, 1));
        }
        let (phrase_match, difficulty_class_group, ability_group): (PhraseMatch, usize, usize) =
            found?;
        let saving_throw: SavingThrow = SavingThrow {
            ability: PhraseReader::read_ability(phrase_match.text(ability_group))?,
            difficulty_class: phrase_match.number(difficulty_class_group)?,
        };
        Some((saving_throw, phrase_match.start))
    }

    fn read_failure(&mut self, saving_throw: SavingThrow) -> Vec<Effect> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        self.text = self.text.trim_start().to_string();
        if let Some(second_failure) = self.find(&patterns.second_failure) {
            let first_conditions: Vec<ConditionKind> = self.conditions_in(second_failure.text(1));
            let second_conditions: Vec<ConditionKind> = self.conditions_in(second_failure.text(2));
            if !first_conditions.is_empty() && !second_conditions.is_empty() {
                self.take(&patterns.second_failure);
                let is_save_repeated: bool =
                    second_failure.text(2).to_lowercase().contains("repeats");
                return vec![self.worsening_effect(
                    saving_throw,
                    &first_conditions,
                    &second_conditions,
                    is_save_repeated,
                )];
            }
        }

        let mut success_text: String = String::new();
        if let Some(success_part) = self.find(&patterns.success_part) {
            success_text = self.text.split_off(success_part.start);
        }
        let mut repeated_saving_throw: Option<SavingThrow> = None;
        if self.take(&patterns.repeated_saving_throw).is_some() {
            self.take(&patterns.one_minute);
            repeated_saving_throw = Some(saving_throw);
        }
        let failure_effects: Vec<Effect> = self.read_sentences(repeated_saving_throw);
        self.text.push(' ');
        self.text.push_str(&success_text);
        failure_effects
    }

    fn worsening_effect(
        &self,
        saving_throw: SavingThrow,
        first_conditions: &[ConditionKind],
        second_conditions: &[ConditionKind],
        is_save_repeated: bool,
    ) -> Effect {
        let mut lasting_effects: Vec<LastingEffect> = Vec::new();
        for condition in first_conditions {
            lasting_effects.push(LastingEffect::ImposeCondition {
                condition: *condition,
            });
        }
        let duration: ConditionDuration = if is_save_repeated {
            ConditionDuration::UntilSaved {
                saving_throw,
                maximum_turns: PhraseReader::TURNS_OF_REPEATED_SAVES,
            }
        } else {
            ConditionDuration::UntilRemoved
        };
        Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: self.effect_id.clone(),
                duration: EffectDuration::Rounds {
                    count: PhraseReader::TURNS_OF_REPEATED_SAVES,
                },
                effects: lasting_effects,
                repeated_saving_throw: Some(saving_throw),
                effects_of_failing_again: PhraseReader::apply_conditions(
                    second_conditions,
                    &duration,
                ),
                escape_check: None,
                end_triggers: Vec::new(),
            },
        }
    }

    fn read_sentences(&mut self, repeated_saving_throw: Option<SavingThrow>) -> Vec<Effect> {
        let text: String = self.text.clone();
        let mut effects: Vec<Effect> = Vec::new();
        let mut unread_sentences: Vec<String> = Vec::new();
        for sentence_text in self.patterns.sentence_end.split(&text) {
            let mut sentence: PhraseReader<'patterns> =
                PhraseReader::for_effect(self.patterns, sentence_text, &self.effect_id);
            for effect in sentence.read_sentence(repeated_saving_throw) {
                if !effects.contains(&effect) {
                    effects.push(effect);
                }
            }
            unread_sentences.push(sentence.text);
        }
        self.text = unread_sentences.join(". ");
        effects
    }

    fn read_sentence(&mut self, repeated_saving_throw: Option<SavingThrow>) -> Vec<Effect> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        let original_text: String = self.text.clone();
        let mut requirements: Vec<EffectRequirement> = Vec::new();
        self.take(&patterns.creature_requirement);
        if let Some(size_limit) = self.take(&patterns.size_limit)
            && let Some(size) = PhraseReader::read_name::<CreatureSize>(size_limit.text(1))
        {
            requirements.push(EffectRequirement::TargetIsNoLargerThan { size });
        }
        if let Some(distance_in_feet) = self
            .take(&patterns.charge)
            .and_then(|charge: PhraseMatch| charge.number(1))
        {
            requirements.push(EffectRequirement::AttackerMovedStraight { distance_in_feet });
        }
        if self.find(&patterns.unknown_requirement).is_some() {
            self.text = original_text;
            return Vec::new();
        }

        let mut effects: Vec<Effect> = Vec::new();
        while let Some(damage) = self.take(&patterns.damage_on_failure) {
            effects.extend(PhraseReader::damage_of(&damage));
        }
        if let Some(distance_in_feet) = self
            .take(&patterns.push)
            .and_then(|push: PhraseMatch| push.number(1))
        {
            effects.push(Effect::Push { distance_in_feet });
        }
        if let Some(distance_in_feet) = self
            .take(&patterns.pull)
            .and_then(|pull: PhraseMatch| pull.number(1))
        {
            effects.push(Effect::Pull { distance_in_feet });
        }
        effects.extend(self.read_conditions(repeated_saving_throw));
        if effects.is_empty() {
            self.text = original_text;
            return effects;
        }
        for requirement in requirements {
            effects = vec![Effect::OnlyIf {
                requirement,
                effects,
            }];
        }
        effects
    }

    fn read_conditions(&mut self, repeated_saving_throw: Option<SavingThrow>) -> Vec<Effect> {
        let patterns: &'patterns PhrasePatterns = self.patterns;
        let mut effects: Vec<Effect> = Vec::new();
        if let Some(grapple) = self.take(&patterns.grapple) {
            effects.push(Effect::ApplyCondition {
                condition: ConditionKind::Grappled,
                duration: ConditionDuration::UntilEscaped {
                    difficulty_class: grapple.number(1),
                },
            });
        }
        for held_pattern in [&patterns.until_grapple_ends, &patterns.held_by_grapple] {
            if let Some(held) = self.take(held_pattern) {
                effects.extend(PhraseReader::apply_conditions(
                    &self.conditions_in(held.text(1)),
                    &ConditionDuration::UntilGrappleEnds,
                ));
            }
        }

        let mut conditions: Vec<ConditionKind> = Vec::new();
        while let Some(phrase_match) = self.take(&patterns.conditions) {
            conditions.extend(self.conditions_in(phrase_match.text(1)));
        }
        if conditions.is_empty() {
            return effects;
        }
        let mut duration: ConditionDuration = ConditionDuration::UntilRemoved;
        if let Some(saving_throw) = repeated_saving_throw {
            duration = ConditionDuration::UntilSaved {
                saving_throw,
                maximum_turns: PhraseReader::TURNS_OF_REPEATED_SAVES,
            };
        } else if self.take(&patterns.until_target_turn).is_some() {
            duration = ConditionDuration::UntilEndOfNextTurn;
        } else if let Some(source_turn) = self.take(&patterns.until_source_turn) {
            let is_until_turn_ends: bool = source_turn.text(1).eq_ignore_ascii_case("end");
            effects.push(self.effect_until_source_turn(&conditions, is_until_turn_ends));
            return effects;
        }
        effects.extend(PhraseReader::apply_conditions(&conditions, &duration));
        effects
    }

    fn effect_until_source_turn(
        &self,
        conditions: &[ConditionKind],
        is_until_turn_ends: bool,
    ) -> Effect {
        let mut lasting_effects: Vec<LastingEffect> = Vec::new();
        for condition in conditions {
            lasting_effects.push(LastingEffect::ImposeCondition {
                condition: *condition,
            });
        }
        Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: self.effect_id.clone(),
                duration: if is_until_turn_ends {
                    EffectDuration::UntilEndOfNextTurn
                } else {
                    EffectDuration::Rounds {
                        count: PhraseReader::ROUNDS_UNTIL_NEXT_TURN,
                    }
                },
                effects: lasting_effects,
                repeated_saving_throw: None,
                effects_of_failing_again: Vec::new(),
                escape_check: None,
                end_triggers: Vec::new(),
            },
        }
    }

    pub fn conditions_in(&self, text: &str) -> Vec<ConditionKind> {
        let mut conditions: Vec<ConditionKind> = Vec::new();
        for condition_name in self.patterns.condition.find_iter(text) {
            if let Some(condition) =
                PhraseReader::read_name::<ConditionKind>(condition_name.as_str())
                && !conditions.contains(&condition)
            {
                conditions.push(condition);
            }
        }
        conditions
    }

    fn apply_conditions(conditions: &[ConditionKind], duration: &ConditionDuration) -> Vec<Effect> {
        let mut effects: Vec<Effect> = Vec::new();
        for condition in conditions {
            let is_ended_by_standing_up: bool = *condition == ConditionKind::Prone;
            effects.push(Effect::ApplyCondition {
                condition: *condition,
                duration: if is_ended_by_standing_up {
                    ConditionDuration::UntilRemoved
                } else {
                    duration.clone()
                },
            });
        }
        effects
    }
}
