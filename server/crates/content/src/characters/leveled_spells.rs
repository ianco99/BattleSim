use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeveledSpells {
    pub level: u32,
    pub spell_ids: Vec<String>,
}
