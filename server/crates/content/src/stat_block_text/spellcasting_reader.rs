use rules::combatants::Ability;

use crate::ContentLibrary;
use crate::monsters::{ChallengeRating, InnateCastingDefinition, MonsterSpellcasting};
use crate::spells::SpellDefinition;
use crate::stat_block_text::{PhraseMatch, PhrasePatterns, PhraseReader, StatBlockEntry};

pub struct SpellcastingReader<'reading> {
    patterns: &'reading PhrasePatterns,
    library: &'reading ContentLibrary,
}

impl<'reading> SpellcastingReader<'reading> {
    pub fn new(
        patterns: &'reading PhrasePatterns,
        library: &'reading ContentLibrary,
    ) -> SpellcastingReader<'reading> {
        SpellcastingReader { patterns, library }
    }

    pub fn read(
        &self,
        entry: &StatBlockEntry,
        challenge_rating: ChallengeRating,
    ) -> (Option<MonsterSpellcasting>, Vec<String>) {
        let text: String = entry.text();
        let reader: PhraseReader<'_> = PhraseReader::new(self.patterns, &text);
        let mut unknown_spell_names: Vec<String> = Vec::new();
        let Some(ability) = self.read_ability(&reader) else {
            return (None, unknown_spell_names);
        };
        let mut spellcasting: MonsterSpellcasting = MonsterSpellcasting {
            ability,
            caster_level: match reader.find(&self.patterns.caster_level) {
                Some(caster_level) => caster_level.number(1).unwrap_or(1),
                None => challenge_rating.rounded_down().max(1),
            },
            spell_slots: Vec::new(),
            spell_ids: Vec::new(),
            innate_castings: Vec::new(),
        };

        let mut groups: Vec<(PhraseMatch, usize)> = Vec::new();
        for captures in self.patterns.spell_group.captures_iter(&text) {
            let group: PhraseMatch = PhraseMatch::create(&captures);
            let names_start: usize = group.start + group.text(0).len();
            groups.push((group, names_start));
        }
        for (group_index, (group, names_start)) in groups.iter().enumerate() {
            let names_end: usize = match groups.get(group_index + 1) {
                Some((next_group, _)) => next_group.start,
                None => text.len(),
            };
            spellcasting.spell_slots.extend(group.number(4));
            let is_prepared: bool = !group.text(3).is_empty() || group.number(4).is_some();
            for written_name in text[*names_start..names_end].split(',') {
                let Some(spell) = self.find_spell(written_name) else {
                    if written_name.chars().any(char::is_alphanumeric) {
                        unknown_spell_names.push(written_name.trim().to_string());
                    }
                    continue;
                };
                if is_prepared {
                    spellcasting.spell_ids.push(spell.id.clone());
                    continue;
                }
                spellcasting.innate_castings.push(InnateCastingDefinition {
                    spell_id: spell.id.clone(),
                    casting_level: PhraseReader::new(self.patterns, written_name)
                        .find(&self.patterns.spell_level_remark)
                        .and_then(|remark: PhraseMatch| remark.number(1)),
                    daily_uses: group.number(2),
                });
            }
        }
        if let Some(innately_cast_spell) = reader.find(&self.patterns.innately_cast_spell)
            && let Some(spell) = self.find_spell(innately_cast_spell.text(1))
        {
            spellcasting.innate_castings.push(InnateCastingDefinition {
                spell_id: spell.id.clone(),
                casting_level: None,
                daily_uses: PhraseReader::new(self.patterns, &entry.remark)
                    .find(&self.patterns.daily_uses)
                    .and_then(|daily_uses: PhraseMatch| daily_uses.number(1)),
            });
        }
        if spellcasting.mentioned_spell_ids().is_empty() {
            return (None, unknown_spell_names);
        }
        (Some(spellcasting), unknown_spell_names)
    }

    fn read_ability(&self, reader: &PhraseReader<'_>) -> Option<Ability> {
        let phrase_match: PhraseMatch = reader.find(&self.patterns.spell_ability)?;
        PhraseReader::read_ability(phrase_match.text(1))
            .or(PhraseReader::read_ability(phrase_match.text(2)))
    }

    fn find_spell(&self, written_name: &str) -> Option<&'reading SpellDefinition> {
        let spell_name: &str = written_name
            .split('(')
            .next()
            .unwrap_or(written_name)
            .trim_matches(|letter: char| !letter.is_alphanumeric());
        self.library
            .spells()
            .find(|spell: &&SpellDefinition| spell.display_name.eq_ignore_ascii_case(spell_name))
    }
}
