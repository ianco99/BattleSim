use crate::monsters::MonsterDefinition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatBlockReading {
    pub monster: MonsterDefinition,
    pub missing_parts: Vec<String>,
}
