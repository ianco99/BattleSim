use rules::actions::{
    ActionTargeting, BasicAction, Recharge, ResourceCost, SpecialActionCost,
    SpecialActionDefinition,
};
use rules::attacks::{
    AttackBonus, AttackCost, AttackDefinition, AttackRange, DamageType, Multiattack,
    MultiattackPart,
};
use rules::combatants::{Ability, CreatureTrait, ResourcePool};
use rules::dice::DiceExpression;
use rules::effects::{Effect, EffectDuration};

use crate::monsters::MonsterDefinition;
use crate::stat_block_text::{
    PhraseMatch, PhrasePatterns, PhraseReader, SpellcastingReader, StatBlockEntry, StatBlockSection,
};
use crate::{ContentLibrary, ManualFeature};

pub struct EntryReader<'reading> {
    patterns: &'reading PhrasePatterns,
    library: &'reading ContentLibrary,
    monster: &'reading mut MonsterDefinition,
    legendary_action_uses: u32,
}

impl<'reading> EntryReader<'reading> {
    const LEGENDARY_ACTIONS: &'static str = "Legendary Actions";
    const USUAL_LEGENDARY_ACTION_USES: u32 = 3;
    const USUAL_REACH_IN_FEET: u32 = 5;
    const THROWN_SUFFIX: &'static str = " (thrown)";
    const TWO_HANDS_SUFFIX: &'static str = " (two hands)";
    const COUNT_WORDS: [(&'static str, u32); 7] = [
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
    ];
    const REPLACEMENT_WORD: &'static str = "replace";
    const ANY_COUNT: &'static str = "any";
    const MULTIATTACK: &'static str = "multiattack";

    pub fn new(
        patterns: &'reading PhrasePatterns,
        library: &'reading ContentLibrary,
        monster: &'reading mut MonsterDefinition,
        legendary_action_uses: Option<u32>,
    ) -> EntryReader<'reading> {
        EntryReader {
            patterns,
            library,
            monster,
            legendary_action_uses: legendary_action_uses
                .unwrap_or(EntryReader::USUAL_LEGENDARY_ACTION_USES),
        }
    }

    pub fn read_all(&mut self, entries: &[StatBlockEntry]) {
        for entry in entries {
            if self.is_attack(entry) {
                self.read_attack(entry);
            }
        }
        for entry in entries {
            if self.is_attack(entry) {
                continue;
            }
            match entry.section {
                _ if entry.name.eq_ignore_ascii_case(EntryReader::MULTIATTACK) => {}
                _ if entry.name.to_lowercase().ends_with("spellcasting") => {
                    self.read_spellcasting(entry);
                }
                StatBlockSection::Traits => self.read_trait(entry),
                StatBlockSection::Reactions => self.read_reaction(entry),
                StatBlockSection::Actions => {
                    self.read_special_action(entry, SpecialActionCost::Action);
                }
                StatBlockSection::BonusActions => self.read_bonus_action(entry),
                StatBlockSection::LegendaryActions => {
                    self.read_special_action(entry, SpecialActionCost::Legendary);
                }
                StatBlockSection::Other => self.add_note(&entry.name, entry.text()),
            }
        }
        for entry in entries {
            if entry.name.eq_ignore_ascii_case(EntryReader::MULTIATTACK) {
                self.read_multiattack(entry);
            }
        }
    }

    fn is_attack(&self, entry: &StatBlockEntry) -> bool {
        entry.section != StatBlockSection::Reactions
            && self.patterns.attack_line.is_match(&entry.text())
            && self.patterns.attack_result.is_match(&entry.text())
    }

    fn add_note(&mut self, name: &str, summary: String) {
        self.monster.manual_features.push(ManualFeature {
            display_name: name.to_string(),
            summary,
        });
    }

    fn read_attack(&mut self, entry: &StatBlockEntry) {
        let text: String = entry.text();
        let mut parts = self.patterns.attack_result.splitn(&text, 2);
        let beginning: PhraseReader<'_> =
            PhraseReader::new(self.patterns, parts.next().unwrap_or(""));
        let result_text: &str = parts.next().unwrap_or("");
        let mut result: PhraseReader<'_> =
            PhraseReader::for_effect(self.patterns, result_text, &entry.name);
        let two_handed_damage: Option<PhraseMatch> = result.take(&self.patterns.two_handed_damage);
        let hit_effects: Vec<Effect> = result.read_effects();
        let Some(bonus) = beginning
            .find(&self.patterns.attack_line)
            .and_then(|attack_line: PhraseMatch| attack_line.bonus(1))
        else {
            return;
        };
        if hit_effects.is_empty() {
            self.add_note(&entry.name, text);
            return;
        }

        let mut variants: Vec<(&str, AttackRange)> = Vec::new();
        if let Some(reach) = beginning.find(&self.patterns.reach) {
            let reach_in_feet: u32 = reach.number(1).unwrap_or(EntryReader::USUAL_REACH_IN_FEET);
            variants.push(("", AttackRange::Melee { reach_in_feet }));
        }
        if let Some(range) = beginning.find(&self.patterns.range)
            && let Some(normal_range_in_feet) = range.number(1)
        {
            let suffix: &str = if variants.is_empty() {
                ""
            } else {
                EntryReader::THROWN_SUFFIX
            };
            variants.push((
                suffix,
                AttackRange::Ranged {
                    normal_range_in_feet,
                    long_range_in_feet: range.number(2).unwrap_or(normal_range_in_feet),
                },
            ));
        }
        if variants.is_empty() {
            variants.push((
                "",
                AttackRange::Melee {
                    reach_in_feet: EntryReader::USUAL_REACH_IN_FEET,
                },
            ));
        }

        for (suffix, range) in &variants {
            self.add_attack(entry, suffix, *range, bonus, hit_effects.clone());
        }
        if let Some(two_handed_damage) = two_handed_damage
            && let Ok(dice) = DiceExpression::parse(two_handed_damage.text(1))
            && let Some(Effect::Damage { damage_type, .. }) = hit_effects.first()
        {
            let mut two_handed_effects: Vec<Effect> = hit_effects.clone();
            two_handed_effects[0] = Effect::Damage {
                dice,
                damage_type: *damage_type,
            };
            self.add_attack(
                entry,
                EntryReader::TWO_HANDS_SUFFIX,
                variants[0].1,
                bonus,
                two_handed_effects,
            );
        }
        if result.has_unread_words() {
            self.add_note(&entry.name, result_text.to_string());
        }
    }

    fn add_attack(
        &mut self,
        entry: &StatBlockEntry,
        suffix: &str,
        range: AttackRange,
        bonus: i64,
        hit_effects: Vec<Effect>,
    ) {
        let name: String = format!("{}{suffix}", entry.name);
        if self.find_attack(&name).is_some() {
            return;
        }
        let ability: Option<Ability> = self.ability_behind(range, bonus, &hit_effects);
        self.monster.attacks.push(AttackDefinition {
            name,
            range,
            attack_bonus: match ability {
                Some(ability) => AttackBonus::Calculated {
                    ability,
                    is_proficient: true,
                    extra_bonus: 0,
                },
                None => AttackBonus::Set { value: bonus },
            },
            recharge: self.recharge_of(entry),
            cost: AttackCost::default(),
            is_finesse: ability == Some(Ability::Dexterity) && !range.is_ranged(),
            hit_effects,
            miss_effects: Vec::new(),
        });
    }

    fn ability_behind(
        &self,
        range: AttackRange,
        bonus: i64,
        hit_effects: &[Effect],
    ) -> Option<Ability> {
        let mut candidates: Vec<Ability> = if range.is_ranged() {
            vec![Ability::Dexterity, Ability::Strength]
        } else {
            vec![Ability::Strength, Ability::Dexterity]
        };
        candidates.extend([Ability::Charisma, Ability::Intelligence, Ability::Wisdom]);
        let proficiency_bonus: i64 = i64::from(self.monster.challenge_rating.proficiency_bonus());
        let damage_modifier: Option<i64> = match hit_effects.first() {
            Some(Effect::Damage { dice, .. }) => Some(dice.flat_modifier()),
            _ => None,
        };

        let mut first_match: Option<Ability> = None;
        for ability in candidates {
            let modifier: i64 = self.monster.ability_scores.modifier(ability);
            if modifier + proficiency_bonus != bonus {
                continue;
            }
            if Some(modifier) == damage_modifier {
                return Some(ability);
            }
            first_match = first_match.or(Some(ability));
        }
        first_match
    }

    fn find_attack(&self, name: &str) -> Option<&AttackDefinition> {
        self.monster
            .attacks
            .iter()
            .find(|attack: &&AttackDefinition| attack.name.eq_ignore_ascii_case(name))
    }

    fn attack_names_like(&self, phrase: &str) -> Vec<String> {
        let mut matching_names: Vec<String> = Vec::new();
        for attack in &self.monster.attacks {
            if phrase.starts_with(&EntryReader::base_name(&attack.name)) {
                matching_names.push(attack.name.clone());
            }
        }
        matching_names
    }

    fn read_multiattack(&mut self, entry: &StatBlockEntry) {
        let text: String = entry.text().to_lowercase();
        let fixed_text: &str = text
            .split(EntryReader::REPLACEMENT_WORD)
            .next()
            .unwrap_or(&text);
        let mut parts: Vec<MultiattackPart> = Vec::new();
        if let Some(used_special_action) =
            PhraseReader::new(self.patterns, fixed_text).find(&self.patterns.used_special_action)
        {
            let special_action_names: Vec<String> =
                self.special_action_names_in(used_special_action.text(1));
            if !special_action_names.is_empty() {
                parts.push(EntryReader::multiattack_part(special_action_names, 1));
            }
        }

        let mut attack_parts: Vec<MultiattackPart> = Vec::new();
        let mut first_count: Option<u32> = None;
        for chunk in fixed_text.replace(" and ", ",").split([',', ':', ';', '.']) {
            let Some(captures) = self.patterns.counted_attacks.captures(chunk) else {
                continue;
            };
            let counted: PhraseMatch = PhraseMatch::create(&captures);
            let count: u32 = EntryReader::count_of(counted.text(1));
            first_count = first_count.or(Some(count));
            let option_names: Vec<String> = self.attack_names_like(counted.text(2).trim());
            if !option_names.is_empty() && !counted.text(2).contains(" or ") {
                attack_parts.push(EntryReader::multiattack_part(option_names, count));
            }
        }
        let mut is_understood: bool = !attack_parts.is_empty();
        if attack_parts.is_empty()
            && let Some(count) = first_count
        {
            let mut option_names: Vec<String> = self.attack_names_in(fixed_text);
            is_understood = !option_names.is_empty();
            if option_names.is_empty() {
                for attack in &self.monster.attacks {
                    option_names.push(attack.name.clone());
                }
            }
            if !option_names.is_empty() {
                attack_parts.push(EntryReader::multiattack_part(option_names, count));
            }
        }
        if let Some(replacement) =
            PhraseReader::new(self.patterns, &text).find(&self.patterns.replaced_attacks)
        {
            is_understood &= self.replace_attacks(&mut attack_parts, &replacement);
        }
        parts.extend(attack_parts);
        self.monster.multiattack = Multiattack::new(parts);
        if !is_understood {
            self.add_note(&entry.name, entry.text());
        }
    }

    fn replace_attacks(
        &self,
        attack_parts: &mut Vec<MultiattackPart>,
        replacement: &PhraseMatch,
    ) -> bool {
        let Some(replaced_part) = attack_parts.last_mut() else {
            return false;
        };
        let mut option_names: Vec<String> = replaced_part.option_names.clone();
        let kept_option_count: usize = option_names.len();
        option_names.extend(self.attack_names_in(replacement.text(2)));
        option_names.extend(self.special_action_names_in(replacement.text(2)));
        option_names.extend(self.innate_spell_names_in(replacement.text(2)));
        if option_names.len() == kept_option_count {
            return false;
        }

        let mut replaced_count: u32 = replaced_part.count;
        if !replacement
            .text(1)
            .eq_ignore_ascii_case(EntryReader::ANY_COUNT)
        {
            replaced_count = replaced_count.min(EntryReader::count_of(replacement.text(1)));
        }
        replaced_part.count -= replaced_count;
        if replaced_part.count == 0 {
            attack_parts.pop();
        }
        attack_parts.push(EntryReader::multiattack_part(option_names, replaced_count));
        true
    }

    fn multiattack_part(option_names: Vec<String>, count: u32) -> MultiattackPart {
        MultiattackPart {
            option_names,
            count,
            is_tradable_for_maneuver: false,
        }
    }

    fn attack_names_in(&self, text: &str) -> Vec<String> {
        let mut attack_names: Vec<String> = Vec::new();
        for attack in &self.monster.attacks {
            if text.contains(&EntryReader::base_name(&attack.name)) {
                attack_names.push(attack.name.clone());
            }
        }
        attack_names
    }

    fn special_action_names_in(&self, text: &str) -> Vec<String> {
        let mut special_action_names: Vec<String> = Vec::new();
        for special_action in &self.monster.special_actions {
            if special_action.cost == SpecialActionCost::Action
                && text.contains(&EntryReader::base_name(&special_action.name))
            {
                special_action_names.push(special_action.name.clone());
            }
        }
        special_action_names
    }

    fn innate_spell_names_in(&self, text: &str) -> Vec<String> {
        let mut spell_names: Vec<String> = Vec::new();
        let Some(spellcasting) = &self.monster.spellcasting else {
            return spell_names;
        };
        for innate_casting in &spellcasting.innate_castings {
            if let Some(spell) = self.library.find_spell(&innate_casting.spell_id)
                && text.contains(&spell.display_name.to_lowercase())
            {
                spell_names.push(spell.display_name.clone());
            }
        }
        spell_names
    }

    fn base_name(name: &str) -> String {
        name.split(" (").next().unwrap_or(name).to_lowercase()
    }

    fn count_of(word: &str) -> u32 {
        for (count_word, count) in EntryReader::COUNT_WORDS {
            if word.eq_ignore_ascii_case(count_word) {
                return count;
            }
        }
        1
    }

    fn read_spellcasting(&mut self, entry: &StatBlockEntry) {
        let (spellcasting, unknown_spell_names) =
            SpellcastingReader::new(self.patterns, self.library)
                .read(entry, self.monster.challenge_rating);
        if spellcasting.is_none() || self.monster.spellcasting.is_some() {
            self.add_note(&entry.name, entry.text());
            return;
        }
        self.monster.spellcasting = spellcasting;
        if !unknown_spell_names.is_empty() {
            self.add_note(
                &entry.name,
                format!(
                    "These spells are not in the library: {}.",
                    unknown_spell_names.join(", ")
                ),
            );
        }
    }

    fn read_trait(&mut self, entry: &StatBlockEntry) {
        let text: String = entry.text();
        if let Some(creature_trait) = PhraseReader::read_name::<CreatureTrait>(&entry.name) {
            if creature_trait == CreatureTrait::LegendaryResistance {
                let uses: u32 = self
                    .daily_uses_of(entry)
                    .unwrap_or(EntryReader::USUAL_LEGENDARY_ACTION_USES);
                self.add_resource(creature_trait.name().to_string(), uses, false);
            }
            self.monster.traits.push(creature_trait);
            return;
        }

        let reader: PhraseReader<'_> = PhraseReader::new(self.patterns, &text);
        match entry.name.to_lowercase().as_str() {
            "nimble escape" => {
                self.monster.bonus_action_options = vec![BasicAction::Disengage, BasicAction::Hide];
                return;
            }
            "cunning action" => {
                self.monster.bonus_action_options =
                    vec![BasicAction::Dash, BasicAction::Disengage, BasicAction::Hide];
                return;
            }
            "sneak attack" => {
                if let Some(dice_match) = reader.find(&self.patterns.dice_in_brackets)
                    && let Ok(dice) = DiceExpression::parse(dice_match.text(1))
                {
                    self.monster
                        .traits
                        .push(CreatureTrait::SneakAttack { dice });
                    return;
                }
            }
            "regeneration" => {
                if let Some(regeneration) = reader.find(&self.patterns.regeneration)
                    && let Some(amount) = regeneration.number(1)
                {
                    let mut stopped_by: Vec<DamageType> = Vec::new();
                    if let Some(stop) = reader.find(&self.patterns.regeneration_stop) {
                        for word in stop.text(1).split(|letter: char| !letter.is_alphabetic()) {
                            stopped_by.extend(PhraseReader::read_name::<DamageType>(word));
                        }
                    }
                    self.monster.traits.push(CreatureTrait::Regeneration {
                        amount,
                        stopped_by,
                        is_only_below_half: false,
                    });
                    return;
                }
            }
            _ => {}
        }
        if let Some(condition_resistance) = reader.find(&self.patterns.condition_resistance) {
            for condition in reader.conditions_in(condition_resistance.text(1)) {
                self.monster
                    .traits
                    .push(CreatureTrait::SavingThrowAdvantageAgainst { condition });
            }
            return;
        }
        self.add_note(&entry.name, text);
    }

    fn read_reaction(&mut self, entry: &StatBlockEntry) {
        let text: String = entry.text();
        if let Some(parry) = PhraseReader::new(self.patterns, &text).find(&self.patterns.parry)
            && let Some(armor_class_bonus) = parry.number(1)
        {
            self.monster
                .traits
                .push(CreatureTrait::Parry { armor_class_bonus });
            return;
        }
        self.add_note(&entry.name, text);
    }

    fn read_bonus_action(&mut self, entry: &StatBlockEntry) {
        let text: String = entry.text().to_lowercase();
        let mut basic_actions: Vec<BasicAction> = Vec::new();
        for (word, basic_action) in [
            ("dash", BasicAction::Dash),
            ("disengage", BasicAction::Disengage),
            ("hide", BasicAction::Hide),
        ] {
            if text.contains(word) {
                basic_actions.push(basic_action);
            }
        }
        if text.contains("takes the") && !basic_actions.is_empty() {
            self.monster.bonus_action_options.extend(basic_actions);
            return;
        }
        self.read_special_action(entry, SpecialActionCost::BonusAction);
    }

    fn read_special_action(&mut self, entry: &StatBlockEntry, cost: SpecialActionCost) {
        let text: String = entry.text();
        let mut reader: PhraseReader<'_> =
            PhraseReader::for_effect(self.patterns, &text, &entry.name);
        let is_sparing_allies: bool = reader.take(&self.patterns.chosen_targets).is_some();
        let mut special_action: SpecialActionDefinition = SpecialActionDefinition {
            name: entry.name.clone(),
            cost,
            targeting: ActionTargeting::default(),
            range_in_feet: EntryReader::USUAL_REACH_IN_FEET,
            recharge: self.recharge_of(entry),
            resource_cost: self.resource_cost_of(entry, cost),
            spell_slot_level: None,
            effects: Vec::new(),
            lasting_effects: Vec::new(),
            duration: EffectDuration::default(),
            end_triggers: Vec::new(),
            manual_effect: None,
        };

        if let Some((attack_name, reach_in_feet)) = self.single_attack_in(&reader) {
            special_action.effects = vec![Effect::MakeAttack { attack_name }];
            special_action.range_in_feet = reach_in_feet;
            special_action.targeting = ActionTargeting::Creatures {
                count: 1,
                can_repeat_targets: false,
                is_sight_required: false,
                creature_type: None,
            };
            self.monster.special_actions.push(special_action);
            return;
        }

        if let Some(teleport) = reader.find(&self.patterns.teleport)
            && let Some(range_in_feet) = teleport.number(1)
        {
            special_action.targeting = ActionTargeting::Space;
            special_action.range_in_feet = range_in_feet;
            self.monster.special_actions.push(special_action);
            return;
        }

        if let Some((shape, range_in_feet)) = reader.read_area() {
            special_action.targeting = ActionTargeting::Area {
                shape,
                is_sparing_allies,
            };
            special_action.range_in_feet = range_in_feet;
        } else if let Some(distance) = reader.find(&self.patterns.distance)
            && let Some(range_in_feet) = distance.number(1)
        {
            special_action.range_in_feet = range_in_feet;
        }
        if reader.has_saving_throw() {
            special_action.effects = reader.read_consequences();
        } else {
            special_action.effects.extend(reader.read_healing());
        }
        if special_action.effects.is_empty() {
            special_action.targeting = ActionTargeting::Oneself;
            special_action.range_in_feet = 0;
        }
        if special_action.effects.is_empty() || reader.has_unread_words() {
            special_action.manual_effect = Some(text);
        }
        self.monster.special_actions.push(special_action);
    }

    fn single_attack_in(&self, reader: &PhraseReader<'_>) -> Option<(String, u32)> {
        let phrase_match: PhraseMatch = reader.find(&self.patterns.single_attack)?;
        let phrase: String = phrase_match.text(1).to_lowercase();
        let attack_name: String = self.attack_names_like(phrase.trim()).into_iter().next()?;
        let attack: &AttackDefinition = self.find_attack(&attack_name)?;
        Some((attack_name, attack.range.longest_distance_in_feet()))
    }

    fn recharge_of(&self, entry: &StatBlockEntry) -> Option<Recharge> {
        let recharge: PhraseMatch =
            PhraseReader::new(self.patterns, &entry.remark).find(&self.patterns.recharge)?;
        Some(Recharge {
            lowest_roll: recharge.number(1)?,
        })
    }

    fn daily_uses_of(&self, entry: &StatBlockEntry) -> Option<u32> {
        PhraseReader::new(self.patterns, &entry.remark)
            .find(&self.patterns.daily_uses)?
            .number(1)
    }

    fn resource_cost_of(
        &mut self,
        entry: &StatBlockEntry,
        cost: SpecialActionCost,
    ) -> Option<ResourceCost> {
        if cost == SpecialActionCost::Legendary {
            self.add_resource(
                EntryReader::LEGENDARY_ACTIONS.to_string(),
                self.legendary_action_uses,
                true,
            );
            let amount: u32 = PhraseReader::new(self.patterns, &entry.remark)
                .find(&self.patterns.legendary_action_cost)
                .and_then(|legendary_action_cost: PhraseMatch| legendary_action_cost.number(1))
                .unwrap_or(1);
            return Some(ResourceCost {
                resource: EntryReader::LEGENDARY_ACTIONS.to_string(),
                amount,
            });
        }
        let maximum: u32 = self.daily_uses_of(entry)?;
        self.add_resource(entry.name.clone(), maximum, false);
        Some(ResourceCost {
            resource: entry.name.clone(),
            amount: 1,
        })
    }

    fn add_resource(&mut self, name: String, maximum: u32, is_regained_each_turn: bool) {
        for resource in &self.monster.resources {
            if resource.name == name {
                return;
            }
        }
        self.monster.resources.push(ResourcePool {
            name,
            maximum,
            is_regained_each_turn,
        });
    }
}
