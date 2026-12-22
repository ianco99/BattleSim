use crate::conditions::{Condition, ConditionEnding};
use crate::spells::SpellSource;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveCondition {
    condition: Condition,
    ending: ConditionEnding,
}

impl ActiveCondition {
    pub(crate) fn new(condition: Condition, ending: ConditionEnding) -> ActiveCondition {
        ActiveCondition { condition, ending }
    }

    pub fn condition(&self) -> Condition {
        self.condition
    }

    pub fn ending(&self) -> &ConditionEnding {
        &self.ending
    }

    pub fn spell_source(&self) -> Option<SpellSource> {
        self.ending.spell_source()
    }

    pub(crate) fn set_binding_hit_points(&mut self, hit_points: u32) {
        self.ending.set_binding_hit_points(hit_points);
    }
}
