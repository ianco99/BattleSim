use crate::stat_block_text::StatBlockSection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatBlockEntry {
    pub section: StatBlockSection,
    pub name: String,
    pub remark: String,
    pub lines: Vec<String>,
}

impl StatBlockEntry {
    pub fn last_line(&self) -> Option<&String> {
        self.lines.last()
    }

    pub fn text(&self) -> String {
        self.lines.join(" ")
    }
}
