#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatBlockSection {
    Traits,
    Actions,
    BonusActions,
    Reactions,
    LegendaryActions,
    Other,
}

impl StatBlockSection {
    pub fn from_heading(line: &str) -> Option<StatBlockSection> {
        match line.trim_end_matches(':').to_lowercase().as_str() {
            "traits" | "abilities" | "special abilities" => Some(StatBlockSection::Traits),
            "actions" => Some(StatBlockSection::Actions),
            "bonus actions" => Some(StatBlockSection::BonusActions),
            "reactions" => Some(StatBlockSection::Reactions),
            "legendary actions" | "mythic actions" => Some(StatBlockSection::LegendaryActions),
            "lair actions" | "regional effects" | "description" => Some(StatBlockSection::Other),
            _ => None,
        }
    }
}
