use crate::monsters::MonsterDefinition;
use crate::stat_block_text::{
    EntryReader, HeaderReader, PhraseMatch, PhrasePatterns, PhraseReader, StatBlockEntry,
    StatBlockReading, StatBlockSection,
};
use crate::{ContentError, ContentLibrary};

pub struct StatBlockReader {
    patterns: PhrasePatterns,
}

impl StatBlockReader {
    const LINE_ENDS_BEFORE_ENTRY: [char; 4] = ['.', ':', '!', ')'];
    const LONGEST_LOWERCASE_NAME_WORD: usize = 4;
    const CHALLENGE_FIELD_NAMES: [&str; 3] = ["challenge", "challenge rating", "cr"];
    const PROFICIENCY_FIELD_NAME: &str = "proficiency bonus";

    pub fn create() -> Result<StatBlockReader, ContentError> {
        let patterns: PhrasePatterns = PhrasePatterns::create()
            .map_err(|source: regex::Error| ContentError::InvalidPattern { source })?;
        Ok(StatBlockReader { patterns })
    }

    pub fn read(&self, text: &str, library: &ContentLibrary) -> StatBlockReading {
        let lines: Vec<String> = StatBlockReader::tidy_lines(text);
        let header_length: usize = self.header_length(&lines);
        let mut header_reader: HeaderReader<'_> = HeaderReader::new(&self.patterns);
        header_reader.read(&lines[..header_length]);
        let (mut monster, missing_parts): (MonsterDefinition, Vec<String>) = header_reader.finish();

        let (entries, legendary_action_uses): (Vec<StatBlockEntry>, Option<u32>) =
            self.split_entries(&lines[header_length..]);
        EntryReader::new(&self.patterns, library, &mut monster, legendary_action_uses)
            .read_all(&entries);
        StatBlockReading {
            monster,
            missing_parts,
        }
    }

    fn tidy_lines(text: &str) -> Vec<String> {
        let plain_text: String = text
            .replace(['\u{2212}', '\u{2013}', '\u{2010}', '\u{2011}'], "-")
            .replace(['\u{2019}', '\u{2018}'], "'")
            .replace(['\u{a0}', '\t'], " ")
            .replace(['*', '_'], "")
            .replace('\u{bd}', "1/2")
            .replace('\u{bc}', "1/4")
            .replace('\u{215b}', "1/8")
            .replace("ft.", "feet")
            .replace("\u{ad}", "");
        let mut lines: Vec<String> = Vec::new();
        for line in plain_text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if !words.is_empty() {
                lines.push(words.join(" "));
            }
        }
        lines
    }

    fn header_length(&self, lines: &[String]) -> usize {
        let mut header_length: usize = 0;
        for (line_index, line) in lines.iter().enumerate() {
            if StatBlockSection::from_heading(line).is_some() {
                break;
            }
            let Some(captures) = self.patterns.header_field.captures(line) else {
                continue;
            };
            let field_name: String = PhraseMatch::create(&captures).text(1).to_lowercase();
            if StatBlockReader::CHALLENGE_FIELD_NAMES.contains(&field_name.as_str())
                || field_name == StatBlockReader::PROFICIENCY_FIELD_NAME
            {
                header_length = line_index + 1;
            }
        }
        if header_length > 0 {
            return header_length;
        }
        for (line_index, line) in lines.iter().enumerate() {
            if StatBlockSection::from_heading(line).is_some() || self.start_entry(line).is_some() {
                return line_index;
            }
        }
        lines.len()
    }

    fn split_entries(&self, lines: &[String]) -> (Vec<StatBlockEntry>, Option<u32>) {
        let mut entries: Vec<StatBlockEntry> = Vec::new();
        let mut legendary_action_uses: Option<u32> = None;
        let mut section: StatBlockSection = StatBlockSection::Traits;
        let mut is_after_heading: bool = false;
        for line in lines {
            if let Some(next_section) = StatBlockSection::from_heading(line) {
                section = next_section;
                is_after_heading = true;
                continue;
            }
            let reader: PhraseReader<'_> = PhraseReader::new(&self.patterns, line);
            if section == StatBlockSection::LegendaryActions
                && let Some(uses) = reader.find(&self.patterns.legendary_action_uses)
            {
                legendary_action_uses = uses.number(1).or(uses.number(2));
                continue;
            }
            let can_start_entry: bool = is_after_heading
                || self.patterns.attack_line.is_match(line)
                || entries
                    .last()
                    .is_none_or(|entry: &StatBlockEntry| self.can_end_after(entry));
            if can_start_entry && let Some((name, remark, beginning)) = self.start_entry(line) {
                entries.push(StatBlockEntry {
                    section,
                    name,
                    remark,
                    lines: if beginning.is_empty() {
                        Vec::new()
                    } else {
                        vec![beginning]
                    },
                });
                is_after_heading = false;
            } else if !is_after_heading && let Some(entry) = entries.last_mut() {
                entry.lines.push(line.clone());
            }
        }
        (entries, legendary_action_uses)
    }

    fn can_end_after(&self, entry: &StatBlockEntry) -> bool {
        let is_sentence_finished: bool = entry
            .last_line()
            .is_none_or(|line: &String| line.ends_with(StatBlockReader::LINE_ENDS_BEFORE_ENTRY));
        is_sentence_finished || self.patterns.spell_group.is_match(&entry.text())
    }

    fn start_entry(&self, line: &str) -> Option<(String, String, String)> {
        let phrase_match: PhraseMatch =
            PhraseMatch::create(&self.patterns.entry_start.captures(line)?);
        for word in phrase_match.text(1).split_whitespace() {
            let is_capitalized: bool = word.chars().next().is_some_and(char::is_uppercase);
            if !is_capitalized && word.len() > StatBlockReader::LONGEST_LOWERCASE_NAME_WORD {
                return None;
            }
        }
        Some((
            phrase_match.text(1).to_string(),
            phrase_match.text(2).to_string(),
            phrase_match.text(3).to_string(),
        ))
    }
}
