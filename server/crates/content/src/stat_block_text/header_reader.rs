use std::collections::BTreeMap;

use rules::attacks::{DamageAffinities, DamageType};
use rules::combatants::{
    Ability, AbilityScores, CreatureSize, CreatureType, MovementKind, Skill, SkillProficiency,
    SpecialSpeed,
};
use rules::conditions::ConditionKind;
use rules::dice::DiceExpression;

use crate::monsters::{ChallengeRating, HitPointDefinition, MonsterDefinition};
use crate::stat_block_text::{PhraseMatch, PhrasePatterns, PhraseReader};

pub struct HeaderReader<'patterns> {
    patterns: &'patterns PhrasePatterns,
    monster: MonsterDefinition,
    fields_by_name: BTreeMap<String, String>,
    ability_text: String,
}

impl<'patterns> HeaderReader<'patterns> {
    const ARMOR_WORDS: [&'static str; 6] = ["armor", "mail", "leather", "plate", "hide", "shield"];
    const NATURAL_ARMOR: &'static str = "natural armor";
    const EXHAUSTION: &'static str = "exhaustion";
    const NONMAGICAL: &'static str = "nonmagical";
    const EXPERTISE_MULTIPLIER: i64 = 2;

    pub fn new(patterns: &'patterns PhrasePatterns) -> HeaderReader<'patterns> {
        HeaderReader {
            patterns,
            monster: MonsterDefinition::blank(),
            fields_by_name: BTreeMap::new(),
            ability_text: String::new(),
        }
    }

    pub fn read(&mut self, lines: &[String]) {
        let mut last_field_name: Option<String> = None;
        for (line_index, line) in lines.iter().enumerate() {
            if line_index == 0 {
                self.monster.display_name = HeaderReader::tidy_name(line);
                continue;
            }
            if let Some(captures) = self.patterns.header_field.captures(line) {
                let field: PhraseMatch = PhraseMatch::create(&captures);
                let field_name: String = field.text(1).to_lowercase().replace("damage ", "");
                self.fields_by_name
                    .insert(field_name.clone(), field.text(2).to_string());
                last_field_name = Some(field_name);
                continue;
            }
            if last_field_name.is_none()
                && let Some(captures) = self.patterns.creature_line.captures(line)
            {
                self.read_creature_line(&PhraseMatch::create(&captures));
                continue;
            }
            self.ability_text.push(' ');
            self.ability_text.push_str(line);
            if let Some(field_name) = &last_field_name
                && let Some(field_text) = self.fields_by_name.get_mut(field_name)
            {
                field_text.push(' ');
                field_text.push_str(line);
            }
        }
    }

    pub fn finish(mut self) -> (MonsterDefinition, Vec<String>) {
        let mut missing_parts: Vec<String> = Vec::new();
        for (is_found, part_name) in [
            (self.read_challenge_rating(), "challenge rating"),
            (self.read_armor_class(), "armor class"),
            (self.read_hit_points(), "hit points"),
            (self.read_speed(), "speed"),
            (self.read_ability_scores(), "ability scores"),
        ] {
            if !is_found {
                missing_parts.push(part_name.to_string());
            }
        }
        self.read_initiative();
        self.read_saving_throws();
        self.read_skills();
        self.read_affinities();
        (self.monster, missing_parts)
    }

    fn tidy_name(line: &str) -> String {
        if line.chars().any(char::is_lowercase) {
            return line.to_string();
        }
        let mut words: Vec<String> = Vec::new();
        for word in line.split_whitespace() {
            let mut letters = word.chars();
            if let Some(first_letter) = letters.next() {
                words.push(format!("{first_letter}{}", letters.as_str().to_lowercase()));
            }
        }
        words.join(" ")
    }

    fn field(&self, names: &[&str]) -> Option<&str> {
        for name in names {
            if let Some(text) = self.fields_by_name.get(*name) {
                return Some(text);
            }
        }
        None
    }

    fn read_creature_line(&mut self, creature_line: &PhraseMatch) {
        if let Some(size) = PhraseReader::read_name::<CreatureSize>(creature_line.text(1)) {
            self.monster.size = size;
        }
        for word in creature_line
            .text(2)
            .split(|letter: char| !letter.is_alphabetic())
        {
            let singular_word: &str = word.strip_suffix('s').unwrap_or(word);
            if let Some(creature_type) = PhraseReader::read_name::<CreatureType>(singular_word) {
                self.monster.creature_type = creature_type;
                return;
            }
        }
    }

    fn read_challenge_rating(&mut self) -> bool {
        let Some(text) = self.field(&["challenge", "challenge rating", "cr"]) else {
            return false;
        };
        let Some(captures) = self.patterns.challenge_rating.captures(text) else {
            return false;
        };
        match ChallengeRating::try_from(PhraseMatch::create(&captures).text(1).to_string()) {
            Ok(challenge_rating) => {
                self.monster.challenge_rating = challenge_rating;
                true
            }
            Err(_) => false,
        }
    }

    fn read_armor_class(&mut self) -> bool {
        let Some(text) = self.field(&["armor class", "ac"]) else {
            return false;
        };
        let lowercase_text: String = text.to_lowercase();
        let Some(armor_class) = PhraseReader::new(self.patterns, text)
            .find(&self.patterns.first_number)
            .and_then(|phrase_match: PhraseMatch| phrase_match.number(1))
        else {
            return false;
        };
        self.monster.armor_class = armor_class;
        if !lowercase_text.contains(HeaderReader::NATURAL_ARMOR) {
            for armor_word in HeaderReader::ARMOR_WORDS {
                if lowercase_text.contains(armor_word) {
                    self.monster.is_wearing_armor = true;
                }
            }
        }
        true
    }

    fn read_hit_points(&mut self) -> bool {
        let Some(text) = self.field(&["hit points", "hp"]) else {
            return false;
        };
        let reader: PhraseReader<'_> = PhraseReader::new(self.patterns, text);
        let Some(average) = reader
            .find(&self.patterns.first_number)
            .and_then(|phrase_match: PhraseMatch| phrase_match.number(1))
        else {
            return false;
        };
        let mut dice: Option<DiceExpression> = None;
        if let Some(phrase_match) = reader.find(&self.patterns.dice_in_brackets)
            && let Ok(expression) = DiceExpression::parse(phrase_match.text(1))
            && expression.average() == i64::from(average)
        {
            dice = Some(expression);
        }
        self.monster.hit_points = HitPointDefinition { average, dice };
        true
    }

    fn read_speed(&mut self) -> bool {
        let Some(text) = self.field(&["speed"]) else {
            return false;
        };
        let mut special_speeds: Vec<SpecialSpeed> = Vec::new();
        for captures in self.patterns.special_speed.captures_iter(text) {
            let special_speed: PhraseMatch = PhraseMatch::create(&captures);
            let movement_kind: MovementKind = match special_speed.text(1).to_lowercase().as_str() {
                "burrow" => MovementKind::Burrowing,
                "climb" => MovementKind::Climbing,
                "fly" => MovementKind::Flying,
                _ => MovementKind::Swimming,
            };
            if let Some(in_feet) = special_speed.number(2) {
                special_speeds.push(SpecialSpeed {
                    movement_kind,
                    in_feet,
                });
            }
        }
        let walking_speed: Option<u32> = PhraseReader::new(self.patterns, text)
            .find(&self.patterns.walking_speed)
            .and_then(|phrase_match: PhraseMatch| phrase_match.number(1));
        let is_found: bool = walking_speed.is_some() || !special_speeds.is_empty();
        if is_found {
            self.monster.speed_in_feet = walking_speed.unwrap_or(0);
            self.monster.special_speeds = special_speeds;
        }
        is_found
    }

    fn read_ability_scores(&mut self) -> bool {
        let mut found_scores: Vec<(Ability, u32)> = Vec::new();
        for captures in self
            .patterns
            .score_with_save
            .captures_iter(&self.ability_text)
        {
            let score_line: PhraseMatch = PhraseMatch::create(&captures);
            if let Some(ability) = PhraseReader::read_ability(score_line.text(1))
                && let Some(score) = score_line.number(2)
            {
                found_scores.push((ability, score));
                if score_line.bonus(3) != score_line.bonus(4) {
                    self.monster.saving_throw_proficiencies.push(ability);
                }
            }
        }
        if found_scores.is_empty() {
            let mut scores: Vec<u32> = Vec::new();
            for captures in self
                .patterns
                .score_with_modifier
                .captures_iter(&self.ability_text)
            {
                scores.extend(PhraseMatch::create(&captures).number(1));
            }
            for (ability, score) in Ability::ALL.into_iter().zip(scores) {
                found_scores.push((ability, score));
            }
        }

        for (ability, score) in &found_scores {
            let ability_scores: &mut AbilityScores = &mut self.monster.ability_scores;
            match ability {
                Ability::Strength => ability_scores.strength = *score,
                Ability::Dexterity => ability_scores.dexterity = *score,
                Ability::Constitution => ability_scores.constitution = *score,
                Ability::Intelligence => ability_scores.intelligence = *score,
                Ability::Wisdom => ability_scores.wisdom = *score,
                Ability::Charisma => ability_scores.charisma = *score,
            }
        }
        found_scores.len() == Ability::ALL.len()
    }

    fn read_initiative(&mut self) {
        let mut text: String = String::new();
        for (field_name, field_text) in &self.fields_by_name {
            text.push_str(&format!(" {field_name} {field_text}"));
        }
        let initiative_bonus: Option<i64> = PhraseReader::new(self.patterns, &text)
            .find(&self.patterns.initiative)
            .and_then(|phrase_match: PhraseMatch| phrase_match.bonus(1));
        let dexterity_modifier: i64 = self.monster.ability_scores.modifier(Ability::Dexterity);
        if initiative_bonus != Some(dexterity_modifier) {
            self.monster.initiative_bonus = initiative_bonus;
        }
    }

    fn named_bonuses(&self, field_name: &str) -> Vec<(String, i64)> {
        let mut named_bonuses: Vec<(String, i64)> = Vec::new();
        if let Some(text) = self.field(&[field_name]) {
            for captures in self.patterns.named_bonus.captures_iter(text) {
                let named_bonus: PhraseMatch = PhraseMatch::create(&captures);
                if let Some(bonus) = named_bonus.bonus(2) {
                    named_bonuses.push((named_bonus.text(1).to_string(), bonus));
                }
            }
        }
        named_bonuses
    }

    fn read_saving_throws(&mut self) {
        for (name, _) in self.named_bonuses("saving throws") {
            if let Some(ability) = PhraseReader::read_ability(&name)
                && !self.monster.saving_throw_proficiencies.contains(&ability)
            {
                self.monster.saving_throw_proficiencies.push(ability);
            }
        }
    }

    fn read_skills(&mut self) {
        let proficiency_bonus: i64 = i64::from(self.monster.challenge_rating.proficiency_bonus());
        for (name, bonus) in self.named_bonuses("skills") {
            if let Some(skill) = PhraseReader::read_name::<Skill>(&name) {
                let bonus_from_proficiency: i64 =
                    bonus - self.monster.ability_scores.modifier(skill.ability());
                self.monster.skill_proficiencies.push(SkillProficiency {
                    skill,
                    is_expert: bonus_from_proficiency
                        >= HeaderReader::EXPERTISE_MULTIPLIER * proficiency_bonus,
                });
            }
        }
    }

    fn read_affinities(&mut self) {
        let mut affinities: DamageAffinities = DamageAffinities::default();
        let vulnerabilities: (Vec<DamageType>, Vec<DamageType>) =
            self.damage_types(&["vulnerabilities"]);
        affinities.vulnerabilities = vulnerabilities.0;
        let resistances: (Vec<DamageType>, Vec<DamageType>) = self.damage_types(&["resistances"]);
        affinities.resistances = resistances.0;
        affinities.resistances_to_nonmagical_attacks = resistances.1;
        let immunities: (Vec<DamageType>, Vec<DamageType>) = self.damage_types(&["immunities"]);
        affinities.immunities = immunities.0;
        affinities.immunities_to_nonmagical_attacks = immunities.1;
        self.monster.damage_affinities = affinities;

        let mut condition_immunities: Vec<ConditionKind> = Vec::new();
        let mut is_immune_to_exhaustion: bool = false;
        for field_name in ["condition immunities", "immunities"] {
            let text: String = self.field(&[field_name]).unwrap_or("").to_lowercase();
            is_immune_to_exhaustion =
                is_immune_to_exhaustion || text.contains(HeaderReader::EXHAUSTION);
            for word in text.split(|letter: char| !letter.is_alphabetic()) {
                if let Some(condition) = PhraseReader::read_name::<ConditionKind>(word) {
                    condition_immunities.push(condition);
                }
            }
        }
        self.monster.condition_immunities = condition_immunities;
        self.monster.is_immune_to_exhaustion = is_immune_to_exhaustion;
    }

    fn damage_types(&self, field_names: &[&str]) -> (Vec<DamageType>, Vec<DamageType>) {
        let mut always: Vec<DamageType> = Vec::new();
        let mut against_nonmagical_attacks: Vec<DamageType> = Vec::new();
        let text: String = self.field(field_names).unwrap_or("").to_lowercase();
        for part in text.split(';') {
            for word in part.split(|letter: char| !letter.is_alphabetic()) {
                let Some(damage_type) = PhraseReader::read_name::<DamageType>(word) else {
                    continue;
                };
                if part.contains(HeaderReader::NONMAGICAL) {
                    against_nonmagical_attacks.push(damage_type);
                } else {
                    always.push(damage_type);
                }
            }
        }
        (always, against_nonmagical_attacks)
    }
}
